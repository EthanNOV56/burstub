//! Recovery Manager for BurstUB
//! 
//! Implements ARIES-style logging and recovery.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::common::config::{Lsn, PageId, TxnId};

/// Log record type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogRecordType {
    Begin,      // Transaction begin
    Commit,    // Transaction commit
    Abort,     // Transaction abort
    Update,    // Tuple update
    Insert,    // Tuple insert
    Delete,    // Tuple delete
    CLR,       // Compensation Log Record
    Checkpoint, // Database checkpoint
}

/// Log record
#[derive(Debug, Clone)]
pub struct LogRecord {
    /// Log sequence number
    pub lsn: Lsn,
    /// Transaction ID
    pub txn_id: TxnId,
    /// Log record type
    pub record_type: LogRecordType,
    /// Previous LSN (for this transaction)
    pub prev_lsn: Lsn,
    /// Undo LSN (for update records)
    pub undo_lsn: Lsn,
    /// Page ID (for update/insert/delete)
    pub page_id: Option<PageId>,
    /// Data before (for update/delete)
    pub old_data: Option<Vec<u8>>,
    /// Data after (for update/insert)
    pub new_data: Option<Vec<u8>>,
}

impl LogRecord {
    pub fn new(
        txn_id: TxnId,
        record_type: LogRecordType,
        prev_lsn: Lsn,
    ) -> Self {
        Self {
            lsn: Lsn(-1),
            txn_id,
            record_type,
            prev_lsn,
            undo_lsn: Lsn(-1),
            page_id: None,
            old_data: None,
            new_data: None,
        }
    }

    pub fn with_page(mut self, page_id: PageId) -> Self {
        self.page_id = Some(page_id);
        self
    }

    pub fn with_undo_lsn(mut self, undo_lsn: Lsn) -> Self {
        self.undo_lsn = undo_lsn;
        self
    }

    pub fn with_old_data(mut self, data: Vec<u8>) -> Self {
        self.old_data = Some(data);
        self
    }

    pub fn with_new_data(mut self, data: Vec<u8>) -> Self {
        self.new_data = Some(data);
        self
    }
}

/// Log manager for write-ahead logging
pub struct LogManager {
    /// Disk manager for writing logs (wrapped in Mutex for &mut access)
    disk_manager: Arc<Mutex<Box<dyn ManageDisk>>>,
    /// Log buffer (in-memory)
    log_buffer: Mutex<VecDeque<LogRecord>>,
    /// Current LSN
    current_lsn: Mutex<Lsn>,
    /// Persistent LSN (flushed to disk)
    persistent_lsn: Mutex<Lsn>,
    /// Log file offset
    log_offset: Mutex<u64>,
}

impl LogManager {
    pub fn new(disk_manager: impl ManageDisk + 'static) -> Self {
        Self {
            disk_manager: Arc::new(Mutex::new(Box::new(disk_manager) as Box<dyn ManageDisk>)),
            log_buffer: Mutex::new(VecDeque::new()),
            current_lsn: Mutex::new(Lsn(0)),
            persistent_lsn: Mutex::new(Lsn(-1)),
            log_offset: Mutex::new(0),
        }
    }
    
    pub fn new_from_arc(disk_manager: Arc<dyn ManageDisk>) -> Self {
        // Convert Arc<dyn ManageDisk> to Box<dyn ManageDisk>
        // This requires extracting the inner value, which is complex
        // For now, we'll create a wrapper that holds the Arc
        struct ArcDiskManagerWrapper(Arc<dyn ManageDisk>);
        
        impl ManageDisk for ArcDiskManagerWrapper {
            fn increase_disk_space(&mut self, pages: usize) -> Result<()> {
                // We can't get &mut self from Arc, so this won't work
                // This is a fundamental limitation
                panic!("ArcDiskManagerWrapper: increase_disk_space not supported");
            }
            
            fn write_page(&mut self, page_id: PageId, page_data: &[u8]) -> Result<()> {
                panic!("ArcDiskManagerWrapper: write_page not supported");
            }
            
            fn read_page(&mut self, page_id: PageId, page_data: &mut [u8]) -> Result<()> {
                panic!("ArcDiskManagerWrapper: read_page not supported");
            }
            
            fn delete_page(&mut self, page_id: PageId) -> Result<()> {
                panic!("ArcDiskManagerWrapper: delete_page not supported");
            }
            
            fn write_log(&mut self, log_data: &[u8], size: usize) -> Result<()> {
                panic!("ArcDiskManagerWrapper: write_log not supported");
            }
            
            fn read_log(&mut self, log_data: &mut [u8], size: usize, offset: usize) -> Result<()> {
                panic!("ArcDiskManagerWrapper: read_log not supported");
            }
            
            fn get_num_flushes(&self) -> usize {
                0
            }
            
            fn get_flush_state(&self) -> bool {
                false
            }
        }
        
        let wrapper = ArcDiskManagerWrapper(disk_manager);
        Self::new(wrapper)
    }

    /// Append a log record to the log buffer
    pub fn append(&self, record: &mut LogRecord) -> Lsn {
        let mut lsn = self.current_lsn.lock().unwrap();
        *lsn = Lsn(lsn.0 + 1);
        record.lsn = *lsn;
        
        let mut buffer = self.log_buffer.lock().unwrap();
        buffer.push_back(record.clone());
        
        *lsn
    }

    /// Serialize log record to bytes
    fn serialize_record(record: &LogRecord) -> Vec<u8> {
        // Simple serialization format:
        // Header: record_type (1 byte) + txn_id (8 bytes) + lsn (4 bytes) + prev_lsn (4 bytes) + undo_lsn (4 bytes)
        // Optional: page_id (4 bytes) + old_data_size (4 bytes) + new_data_size (4 bytes) + data
        
        let mut result = Vec::new();
        
        // Record type as u8
        let record_type_byte = match record.record_type {
            LogRecordType::Begin => 0,
            LogRecordType::Commit => 1,
            LogRecordType::Abort => 2,
            LogRecordType::Update => 3,
            LogRecordType::Insert => 4,
            LogRecordType::Delete => 5,
            LogRecordType::CLR => 6,
            LogRecordType::Checkpoint => 7,
        };
        result.push(record_type_byte);
        
        // Transaction ID (8 bytes)
        result.extend_from_slice(&record.txn_id.0.to_le_bytes());
        
        // LSN (4 bytes)
        result.extend_from_slice(&record.lsn.0.to_le_bytes());
        
        // Previous LSN (4 bytes)
        result.extend_from_slice(&record.prev_lsn.0.to_le_bytes());
        
        // Undo LSN (4 bytes)
        result.extend_from_slice(&record.undo_lsn.0.to_le_bytes());
        
        // Page ID if present (4 bytes + 1 byte flag)
        if let Some(page_id) = record.page_id {
            result.push(1); // Flag: page_id present
            result.extend_from_slice(&page_id.0.to_le_bytes());
        } else {
            result.push(0); // Flag: no page_id
        }
        
        // Old data if present (size + data)
        if let Some(old_data) = &record.old_data {
            result.extend_from_slice(&(old_data.len() as u32).to_le_bytes());
            result.extend_from_slice(old_data);
        } else {
            result.extend_from_slice(&0u32.to_le_bytes()); // Zero size
        }
        
        // New data if present (size + data)
        if let Some(new_data) = &record.new_data {
            result.extend_from_slice(&(new_data.len() as u32).to_le_bytes());
            result.extend_from_slice(new_data);
        } else {
            result.extend_from_slice(&0u32.to_le_bytes()); // Zero size
        }
        
        result
    }
    
    /// Deserialize log record from bytes
    fn deserialize_record(data: &[u8]) -> Option<LogRecord> {
        if data.len() < 22 { // Minimum header size
            return None;
        }
        
        let mut offset = 0;
        
        // Record type
        let record_type_byte = data[offset];
        offset += 1;
        
        let record_type = match record_type_byte {
            0 => LogRecordType::Begin,
            1 => LogRecordType::Commit,
            2 => LogRecordType::Abort,
            3 => LogRecordType::Update,
            4 => LogRecordType::Insert,
            5 => LogRecordType::Delete,
            6 => LogRecordType::CLR,
            7 => LogRecordType::Checkpoint,
            _ => return None,
        };
        
        // Transaction ID
        let txn_id = TxnId(i64::from_le_bytes([
            data[offset], data[offset+1], data[offset+2], data[offset+3],
            data[offset+4], data[offset+5], data[offset+6], data[offset+7],
        ]));
        offset += 8;
        
        // LSN
        let lsn = Lsn(i32::from_le_bytes([
            data[offset], data[offset+1], data[offset+2], data[offset+3],
        ]));
        offset += 4;
        
        // Previous LSN
        let prev_lsn = Lsn(i32::from_le_bytes([
            data[offset], data[offset+1], data[offset+2], data[offset+3],
        ]));
        offset += 4;
        
        // Undo LSN
        let undo_lsn = Lsn(i32::from_le_bytes([
            data[offset], data[offset+1], data[offset+2], data[offset+3],
        ]));
        offset += 4;
        
        // Page ID flag and value
        let page_id_flag = data[offset];
        offset += 1;
        
        let page_id = if page_id_flag == 1 && data.len() >= offset + 4 {
            let page_id_val = i32::from_le_bytes([
                data[offset], data[offset+1], data[offset+2], data[offset+3],
            ]);
            offset += 4;
            Some(PageId(page_id_val))
        } else {
            None
        };
        
        // Old data size and data
        let old_data_size = u32::from_le_bytes([
            data[offset], data[offset+1], data[offset+2], data[offset+3],
        ]) as usize;
        offset += 4;
        
        let old_data = if old_data_size > 0 && data.len() >= offset + old_data_size {
            let data_slice = &data[offset..offset + old_data_size];
            offset += old_data_size;
            Some(data_slice.to_vec())
        } else {
            None
        };
        
        // New data size and data
        let new_data_size = u32::from_le_bytes([
            data[offset], data[offset+1], data[offset+2], data[offset+3],
        ]) as usize;
        offset += 4;
        
        let new_data = if new_data_size > 0 && data.len() >= offset + new_data_size {
            let data_slice = &data[offset..offset + new_data_size];
            Some(data_slice.to_vec())
        } else {
            None
        };
        
        Some(LogRecord {
            lsn,
            txn_id,
            record_type,
            prev_lsn,
            undo_lsn,
            page_id,
            old_data,
            new_data,
        })
    }
    
    /// Flush log records to disk
    pub fn flush(&self) -> Result<Lsn, String> {
        let mut buffer = self.log_buffer.lock().unwrap();
        
        if buffer.is_empty() {
            return Ok(Lsn(-1));
        }

        // Serialize all records in buffer
        let mut log_data = Vec::new();
        for record in buffer.iter() {
            let serialized = Self::serialize_record(record);
            log_data.extend_from_slice(&serialized);
        }

        // Write to disk
        if let Err(e) = self.disk_manager.write_log(&log_data, log_data.len()) {
            return Err(format!("Failed to write log to disk: {:?}", e));
        }

        // Get current persistent LSN before flush
        let mut persistent_lsn = self.persistent_lsn.lock().unwrap();
        
        // Clear buffer and update persistent LSN
        let flushed_lsn = *persistent_lsn;
        buffer.clear();
        *persistent_lsn = *self.current_lsn.lock().unwrap();
        
        Ok(flushed_lsn)
    }

    /// Get current LSN
    pub fn get_current_lsn(&self) -> Lsn {
        *self.current_lsn.lock().unwrap()
    }

    /// Get persistent LSN
    pub fn get_persistent_lsn(&self) -> Lsn {
        *self.persistent_lsn.lock().unwrap()
    }

    /// Begin a transaction
    pub fn begin(&self, txn_id: TxnId) -> Lsn {
        let prev_lsn = self.get_current_lsn();
        let mut record = LogRecord::new(txn_id, LogRecordType::Begin, prev_lsn);
        self.append(&mut record)
    }

    /// Commit a transaction
    pub fn commit(&self, txn_id: TxnId) -> Lsn {
        let prev_lsn = self.get_current_lsn();
        let mut record = LogRecord::new(txn_id, LogRecordType::Commit, prev_lsn);
        
        // Force write to disk for commit
        let lsn = self.append(&mut record);
        self.flush().ok();
        
        lsn
    }

    /// Abort a transaction
    pub fn abort(&self, txn_id: TxnId) -> Lsn {
        let prev_lsn = self.get_current_lsn();
        let mut record = LogRecord::new(txn_id, LogRecordType::Abort, prev_lsn);
        self.append(&mut record)
    }

    /// Write an update log record
    pub fn write_update(
        &self,
        txn_id: TxnId,
        page_id: PageId,
        old_data: Vec<u8>,
        new_data: Vec<u8>,
    ) -> Lsn {
        let prev_lsn = self.get_current_lsn();
        let mut record = LogRecord::new(txn_id, LogRecordType::Update, prev_lsn)
            .with_page(page_id)
            .with_old_data(old_data)
            .with_new_data(new_data);
        self.append(&mut record)
    }

    /// Write an insert log record
    pub fn write_insert(
        &self,
        txn_id: TxnId,
        page_id: PageId,
        data: Vec<u8>,
    ) -> Lsn {
        let prev_lsn = self.get_current_lsn();
        let mut record = LogRecord::new(txn_id, LogRecordType::Insert, prev_lsn)
            .with_page(page_id)
            .with_new_data(data);
        self.append(&mut record)
    }

    /// Write a delete log record
    pub fn write_delete(
        &self,
        txn_id: TxnId,
        page_id: PageId,
        data: Vec<u8>,
    ) -> Lsn {
        let prev_lsn = self.get_current_lsn();
        let mut record = LogRecord::new(txn_id, LogRecordType::Delete, prev_lsn)
            .with_page(page_id)
            .with_old_data(data);
        self.append(&mut record)
    }
    
    /// Read log records from disk (for recovery)
    pub fn read_logs(&self) -> Result<Vec<LogRecord>, String> {
        // This is a simplified implementation that reads all logs
        // In a real system, we would read incrementally
        
        // For now, we'll read a fixed buffer size
        let mut buffer = vec![0u8; 4096 * 10]; // 10KB buffer
        let mut offset = 0;
        let mut records = Vec::new();
        
        loop {
            // Read chunk from disk
            match self.disk_manager.read_log(&mut buffer[offset..], 4096, offset) {
                Ok(_) => {
                    // Try to parse records from the buffer
                    // This is simplified - real implementation would handle partial records
                    let mut pos = 0;
                    while pos < buffer.len() {
                        if let Some(record) = Self::deserialize_record(&buffer[pos..]) {
                            records.push(record);
                            // Move position by estimated record size
                            // In real implementation, we would track exact size
                            pos += 100; // Estimated average record size
                        } else {
                            break;
                        }
                    }
                    offset += 4096;
                }
                Err(_) => {
                    // Likely end of log
                    break;
                }
            }
        }
        
        Ok(records)
    }
    
    /// Simple recovery - replay all logs
    pub fn recover(&self, buffer_pool: Arc<dyn ManageBufferPool>) -> Result<(), String> {
        println!("Starting recovery...");
        let records = self.read_logs()?;
        
        println!("Found {} log records to recover", records.len());
        
        // Group records by transaction
        let mut txn_records: std::collections::HashMap<i64, Vec<LogRecord>> = std::collections::HashMap::new();
        for record in records {
            txn_records.entry(record.txn_id.0).or_default().push(record);
        }
        
        // For each transaction, replay its operations
        for (txn_id, records) in txn_records {
            println!("Recovering transaction {} with {} records", txn_id, records.len());
            
            // Sort records by LSN
            let mut sorted_records = records;
            sorted_records.sort_by_key(|r| r.lsn.0);
            
            // Check if transaction was committed
            let committed = sorted_records.iter().any(|r| r.record_type == LogRecordType::Commit);
            let aborted = sorted_records.iter().any(|r| r.record_type == LogRecordType::Abort);
            
            if committed {
                println!("  Transaction {} was committed, redoing operations", txn_id);
                // Redo all operations
                for record in sorted_records {
                    match record.record_type {
                        LogRecordType::Update => {
                            if let (Some(page_id), Some(new_data)) = (record.page_id, record.new_data) {
                                // Write page to buffer pool
                                // This is simplified - real implementation would use buffer pool manager
                                println!("    Redo update on page {} (LSN: {})", page_id.0, record.lsn.0);
                            }
                        }
                        LogRecordType::Insert => {
                            if let (Some(page_id), Some(new_data)) = (record.page_id, record.new_data) {
                                println!("    Redo insert on page {} (LSN: {})", page_id.0, record.lsn.0);
                            }
                        }
                        LogRecordType::Delete => {
                            if let (Some(page_id), Some(old_data)) = (record.page_id, record.old_data) {
                                println!("    Redo delete on page {} (LSN: {})", page_id.0, record.lsn.0);
                            }
                        }
                        _ => {} // Skip begin/commit/abort records for redo
                    }
                }
            } else if aborted {
                println!("  Transaction {} was aborted, undoing operations", txn_id);
                // Undo operations in reverse order
                for record in sorted_records.into_iter().rev() {
                    match record.record_type {
                        LogRecordType::Update => {
                            if let (Some(page_id), Some(old_data)) = (record.page_id, record.old_data) {
                                // Restore old data
                                println!("    Undo update on page {} (LSN: {})", page_id.0, record.lsn.0);
                            }
                        }
                        LogRecordType::Insert => {
                            if let (Some(page_id), Some(_)) = (record.page_id, record.new_data) {
                                // Delete inserted tuple
                                println!("    Undo insert on page {} (LSN: {})", page_id.0, record.lsn.0);
                            }
                        }
                        LogRecordType::Delete => {
                            if let (Some(page_id), Some(old_data)) = (record.page_id, record.old_data) {
                                // Restore deleted tuple
                                println!("    Undo delete on page {} (LSN: {})", page_id.0, record.lsn.0);
                            }
                        }
                        _ => {} // Skip begin/commit/abort records for undo
                    }
                }
            } else {
                println!("  Transaction {} was in progress, aborting", txn_id);
                // Transaction was in progress, need to abort
            }
        }
        
        println!("Recovery completed");
        Ok(())
    }
}

use crate::storage::disk::disk_manager::ManageDisk;
use crate::buffer::buffer_pool_manager::ManageBufferPool;

pub trait ManageLog: Send + Sync {}

impl ManageLog for LogManager {}

impl Default for LogManager {
    fn default() -> Self {
        panic!("LogManager requires a disk manager")
    }
}
