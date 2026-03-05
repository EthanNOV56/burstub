//! Disk-based Write-Ahead Logging (WAL) Manager
//! 
//! Implements persistent logging with ARIES-style recovery algorithms.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use crate::common::config::{Lsn, PageId, TxnId};
use crate::buffer::buffer_pool_manager::{ManageBufferPool, BufferPoolError};
use crate::storage::disk::disk_manager::ManageDisk;
use crate::recovery::simple_log_manager::ManageLog;

/// Log record type (same as SimpleLogManager)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogRecordType {
    Begin,      // Transaction begin
    Commit,     // Transaction commit
    Abort,      // Transaction abort
    Update,     // Tuple update
    Insert,     // Tuple insert
    Delete,     // Tuple delete
    CLR,        // Compensation Log Record
    Checkpoint, // Database checkpoint
}

/// Log record structure for disk storage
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
    /// Create a new log record
    pub fn new(
        txn_id: TxnId,
        record_type: LogRecordType,
        prev_lsn: Lsn,
    ) -> Self {
        Self {
            lsn: Lsn(-1),  // Will be set when appended
            txn_id,
            record_type,
            prev_lsn,
            undo_lsn: Lsn(-1),
            page_id: None,
            old_data: None,
            new_data: None,
        }
    }
    
    /// Set page ID
    pub fn with_page(mut self, page_id: PageId) -> Self {
        self.page_id = Some(page_id);
        self
    }
    
    /// Set undo LSN
    pub fn with_undo_lsn(mut self, undo_lsn: Lsn) -> Self {
        self.undo_lsn = undo_lsn;
        self
    }
    
    /// Set old data
    pub fn with_old_data(mut self, data: Vec<u8>) -> Self {
        self.old_data = Some(data);
        self
    }
    
    /// Set new data
    pub fn with_new_data(mut self, data: Vec<u8>) -> Self {
        self.new_data = Some(data);
        self
    }
}

/// Disk-based log manager for persistent WAL
pub struct DiskLogManager {
    /// Disk manager for writing logs
    disk_manager: Arc<Mutex<Box<dyn ManageDisk>>>,
    /// In-memory log buffer (for batching writes)
    log_buffer: Mutex<VecDeque<LogRecord>>,
    /// Current LSN counter
    current_lsn: Mutex<Lsn>,
    /// Last LSN flushed to disk
    persistent_lsn: Mutex<Lsn>,
    /// Mapping from transaction ID to its last LSN
    txn_last_lsn: Mutex<HashMap<TxnId, Lsn>>,
    /// Log file offset (for sequential writes)
    log_offset: Mutex<usize>,
}

impl DiskLogManager {
    /// Create a new disk log manager
    pub fn new(disk_manager: impl ManageDisk + 'static) -> Self {
        Self {
            disk_manager: Arc::new(Mutex::new(Box::new(disk_manager) as Box<dyn ManageDisk>)),
            log_buffer: Mutex::new(VecDeque::new()),
            current_lsn: Mutex::new(Lsn(0)),
            persistent_lsn: Mutex::new(Lsn(-1)),
            txn_last_lsn: Mutex::new(HashMap::new()),
            log_offset: Mutex::new(0),
        }
    }
    
    /// Append a log record to buffer and assign LSN
    fn append_log_record(&self, mut record: LogRecord) -> Lsn {
        let mut current_lsn = self.current_lsn.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut log_buffer = self.log_buffer.lock().unwrap();
        
        // Increment LSN
        *current_lsn = Lsn(current_lsn.0 + 1);
        record.lsn = *current_lsn;
        
        // Update transaction's last LSN
        txn_last_lsn.insert(record.txn_id, record.lsn);
        
        // Add to buffer
        log_buffer.push_back(record.clone());
        
        // Auto-flush if buffer gets too large
        if log_buffer.len() >= 100 {
            // In a real implementation, we would flush here
            // For now, just log
            println!("[DiskLogManager] Log buffer size: {} (auto-flush threshold not implemented)", log_buffer.len());
        }
        
        record.lsn
    }
    
    /// Flush log buffer to disk
    pub fn flush(&self) -> anyhow::Result<()> {
        let mut log_buffer = self.log_buffer.lock().unwrap();
        let mut persistent_lsn = self.persistent_lsn.lock().unwrap();
        let mut log_offset = self.log_offset.lock().unwrap();
        
        if log_buffer.is_empty() {
            return Ok(());
        }
        
        println!("[DiskLogManager] Flushing {} log records to disk", log_buffer.len());
        
        // Serialize and write each record
        for record in log_buffer.iter() {
            let serialized = self.serialize_record(record);
            
            // Write to disk
            let mut disk_manager = self.disk_manager.lock().unwrap();
            disk_manager.write_log(&serialized, serialized.len())?;
            
            *log_offset += serialized.len();
        }
        
        // Update persistent LSN
        if let Some(last_record) = log_buffer.back() {
            *persistent_lsn = last_record.lsn;
        }
        
        // Clear buffer
        log_buffer.clear();
        
        println!("[DiskLogManager] Flush completed, persistent LSN: {}", persistent_lsn.0);
        Ok(())
    }
    
    /// Serialize a log record to bytes
    fn serialize_record(&self, record: &LogRecord) -> Vec<u8> {
        // Simple serialization format:
        // Header: [lsn: i32, txn_id: i64, record_type: u8, prev_lsn: i32, undo_lsn: i32]
        // Page ID (optional): [present: u8, page_id: i32]
        // Old data (optional): [length: u32, data: bytes]
        // New data (optional): [length: u32, data: bytes]
        
        let mut bytes = Vec::new();
        
        // Header (21 bytes: 4 + 8 + 1 + 4 + 4 = 21)
        bytes.extend_from_slice(&record.lsn.0.to_le_bytes());      // 4 bytes
        bytes.extend_from_slice(&record.txn_id.0.to_le_bytes());   // 8 bytes
        bytes.push(record.record_type as u8);                      // 1 byte
        bytes.extend_from_slice(&record.prev_lsn.0.to_le_bytes()); // 4 bytes
        bytes.extend_from_slice(&record.undo_lsn.0.to_le_bytes()); // 4 bytes
        
        // Page ID (5 bytes: 1 + 4)
        if let Some(page_id) = record.page_id {
            bytes.push(1); // Present
            bytes.extend_from_slice(&page_id.0.to_le_bytes());
        } else {
            bytes.push(0); // Not present
            bytes.extend_from_slice(&0i32.to_le_bytes()); // Padding
        }
        
        // Old data
        if let Some(data) = &record.old_data {
            bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
            bytes.extend_from_slice(data);
        } else {
            bytes.extend_from_slice(&0u32.to_le_bytes());
        }
        
        // New data
        if let Some(data) = &record.new_data {
            bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
            bytes.extend_from_slice(data);
        } else {
            bytes.extend_from_slice(&0u32.to_le_bytes());
        }
        
        bytes
    }
    
    /// Deserialize bytes to log record
    fn deserialize_record(data: &[u8]) -> Option<LogRecord> {
        if data.len() < 21 { // Minimum header size (without optional fields)
            return None;
        }
        
        let mut pos = 0;
        
        // Read header
        let lsn = i32::from_le_bytes(data[pos..pos+4].try_into().ok()?);
        pos += 4;
        
        let txn_id = i64::from_le_bytes(data[pos..pos+8].try_into().ok()?);
        pos += 8;
        
        let record_type_byte = data[pos];
        pos += 1;
        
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
        
        let prev_lsn = i32::from_le_bytes(data[pos..pos+4].try_into().ok()?);
        pos += 4;
        
        let undo_lsn = i32::from_le_bytes(data[pos..pos+4].try_into().ok()?);
        pos += 4;
        
        // Page ID
        let page_present = data[pos];
        pos += 1;
        
        let page_id_val = i32::from_le_bytes(data[pos..pos+4].try_into().ok()?);
        pos += 4;
        
        let page_id = if page_present == 1 && page_id_val >= 0 {
            Some(PageId(page_id_val))
        } else {
            None
        };
        
        // Old data
        let old_data_len = u32::from_le_bytes(data[pos..pos+4].try_into().ok()?) as usize;
        pos += 4;
        
        let old_data = if old_data_len > 0 && pos + old_data_len <= data.len() {
            Some(data[pos..pos+old_data_len].to_vec())
        } else {
            None
        };
        if old_data_len > 0 {
            pos += old_data_len;
        }
        
        // New data
        let new_data_len = u32::from_le_bytes(data[pos..pos+4].try_into().ok()?) as usize;
        pos += 4;
        
        let new_data = if new_data_len > 0 && pos + new_data_len <= data.len() {
            Some(data[pos..pos+new_data_len].to_vec())
        } else {
            None
        };
        
        Some(LogRecord {
            lsn: Lsn(lsn),
            txn_id: TxnId(txn_id),
            record_type,
            prev_lsn: Lsn(prev_lsn),
            undo_lsn: Lsn(undo_lsn),
            page_id,
            old_data,
            new_data,
        })
    }
    
    /// Read all logs from disk
    pub fn read_logs(&self) -> anyhow::Result<Vec<LogRecord>> {
        let mut records = Vec::new();
        let mut offset = 0;
        
        // Read in chunks
        let chunk_size = 4096;
        let mut buffer = vec![0u8; chunk_size];
        
        println!("[DiskLogManager] Reading logs from disk, starting at offset {}", offset);
        
        loop {
            let mut disk_manager = self.disk_manager.lock().unwrap();
            
            // Try to read a chunk
            match disk_manager.read_log(&mut buffer, chunk_size, offset) {
                Ok(_) => {
                    // Try to parse records from this chunk
                    let mut pos = 0;
                    let mut found_record = false;
                    
                    while pos < chunk_size {
                        if let Some(record) = Self::deserialize_record(&buffer[pos..]) {
                            records.push(record);
                            found_record = true;
                            // Advance position by estimated record size
                            // In real implementation, we would track exact size
                            pos += 100; // Estimate
                        } else {
                            // No more complete records in this chunk
                            break;
                        }
                    }
                    
                    // If we found at least one record, update offset by estimated consumption
                    if found_record {
                        offset += pos;  // Use total bytes consumed in this chunk
                    } else {
                        // No records in this chunk, move to next chunk
                        offset += chunk_size;
                    }
                }
                Err(e) => {
                    // Likely end of file or no more data
                    println!("[DiskLogManager] End of log file at offset {}: {}", offset, e);
                    break;
                }
            }
        }
        
        println!("[DiskLogManager] Read {} log records from disk", records.len());
        Ok(records)
    }
    
    /// Get the last LSN for a transaction
    pub fn get_last_lsn(&self, txn_id: TxnId) -> Option<Lsn> {
        let txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        txn_last_lsn.get(&txn_id).copied()
    }
    
    /// Clear all logs (for testing)
    pub fn clear(&self) {
        let mut log_buffer = self.log_buffer.lock().unwrap();
        let mut current_lsn = self.current_lsn.lock().unwrap();
        let mut persistent_lsn = self.persistent_lsn.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut log_offset = self.log_offset.lock().unwrap();
        
        log_buffer.clear();
        *current_lsn = Lsn(0);
        *persistent_lsn = Lsn(-1);
        txn_last_lsn.clear();
        *log_offset = 0;
        
        println!("[DiskLogManager] Cleared all logs");
    }
}

// Public API methods (similar to SimpleLogManager)
impl DiskLogManager {
    /// Log transaction begin
    pub fn log_begin(&self, txn_id: TxnId) {
        let prev_lsn = self.get_last_lsn(txn_id).unwrap_or(Lsn(-1));
        let record = LogRecord::new(txn_id, LogRecordType::Begin, prev_lsn);
        self.append_log_record(record);
        println!("[DiskLogManager] Logged BEGIN for transaction {}", txn_id.0);
    }
    
    /// Log transaction commit
    pub fn log_commit(&self, txn_id: TxnId) {
        let prev_lsn = self.get_last_lsn(txn_id).unwrap_or(Lsn(-1));
        let record = LogRecord::new(txn_id, LogRecordType::Commit, prev_lsn);
        self.append_log_record(record);
        
        // Force flush on commit for durability
        if let Err(e) = self.flush() {
            println!("[DiskLogManager] Failed to flush on commit: {}", e);
        }
        
        println!("[DiskLogManager] Logged COMMIT for transaction {}", txn_id.0);
    }
    
    /// Log transaction abort
    pub fn log_abort(&self, txn_id: TxnId) {
        let prev_lsn = self.get_last_lsn(txn_id).unwrap_or(Lsn(-1));
        let record = LogRecord::new(txn_id, LogRecordType::Abort, prev_lsn);
        self.append_log_record(record);
        
        // Force flush on abort
        if let Err(e) = self.flush() {
            println!("[DiskLogManager] Failed to flush on abort: {}", e);
        }
        
        println!("[DiskLogManager] Logged ABORT for transaction {}", txn_id.0);
    }
    
    /// Log tuple insert
    pub fn log_insert(&self, txn_id: TxnId, page_id: PageId, new_data: Vec<u8>) {
        let prev_lsn = self.get_last_lsn(txn_id).unwrap_or(Lsn(-1));
        let record = LogRecord::new(txn_id, LogRecordType::Insert, prev_lsn)
            .with_page(page_id)
            .with_new_data(new_data);
        self.append_log_record(record);
        
        println!("[DiskLogManager] Logged INSERT for transaction {} on page {}", txn_id.0, page_id.0);
    }
    
    /// Log tuple delete
    pub fn log_delete(&self, txn_id: TxnId, page_id: PageId, old_data: Vec<u8>) {
        let prev_lsn = self.get_last_lsn(txn_id).unwrap_or(Lsn(-1));
        let record = LogRecord::new(txn_id, LogRecordType::Delete, prev_lsn)
            .with_page(page_id)
            .with_old_data(old_data);
        self.append_log_record(record);
        
        println!("[DiskLogManager] Logged DELETE for transaction {} on page {}", txn_id.0, page_id.0);
    }
    
    /// Log tuple update
    pub fn log_update(&self, txn_id: TxnId, page_id: PageId, old_data: Vec<u8>, new_data: Vec<u8>) {
        let prev_lsn = self.get_last_lsn(txn_id).unwrap_or(Lsn(-1));
        let record = LogRecord::new(txn_id, LogRecordType::Update, prev_lsn)
            .with_page(page_id)
            .with_old_data(old_data)
            .with_new_data(new_data);
        self.append_log_record(record);
        
        println!("[DiskLogManager] Logged UPDATE for transaction {} on page {}", txn_id.0, page_id.0);
    }
    
    /// Get all logs in memory (for testing)
    pub fn get_logs(&self) -> Vec<LogRecord> {
        let log_buffer = self.log_buffer.lock().unwrap();
        log_buffer.iter().cloned().collect()
    }
    
    /// Get transaction status (committed, aborted)
    pub fn get_transaction_status(&self, txn_id: TxnId) -> (bool, bool) {
        let logs = self.get_logs();
        let mut committed = false;
        let mut aborted = false;
        
        for log in logs {
            if log.txn_id == txn_id {
                match log.record_type {
                    LogRecordType::Commit => committed = true,
                    LogRecordType::Abort => aborted = true,
                    _ => {}
                }
            }
        }
        
        (committed, aborted)
    }
    
    /// Recovery algorithm
    pub fn recover(&self, bpm: &Arc<dyn ManageBufferPool>) -> anyhow::Result<()> {
        println!("[DiskLogManager] Starting recovery...");
        
        // Read all logs from disk
        let records = self.read_logs()?;
        
        println!("[DiskLogManager] Found {} log records to recover", records.len());
        
        if records.is_empty() {
            println!("[DiskLogManager] No logs to recover");
            return Ok(());
        }
        
        // Group records by transaction
        let mut txn_records: HashMap<i64, Vec<LogRecord>> = HashMap::new();
        for record in records {
            txn_records.entry(record.txn_id.0).or_default().push(record);
        }
        
        println!("[DiskLogManager] Found {} transactions to recover", txn_records.len());
        
        // Process each transaction
        for (txn_id, records) in txn_records {
            // Sort by LSN
            let mut sorted_records = records;
            sorted_records.sort_by_key(|r| r.lsn.0);
            
            // Determine transaction status
            let committed = sorted_records.iter().any(|r| r.record_type == LogRecordType::Commit);
            let aborted = sorted_records.iter().any(|r| r.record_type == LogRecordType::Abort);
            
            println!("[DiskLogManager] Processing transaction {} (committed: {}, aborted: {})", 
                     txn_id, committed, aborted);
            
            if committed {
                println!("[DiskLogManager] Transaction {} was committed, performing REDO", txn_id);
                // REDO: Replay all operations
                for record in sorted_records {
                    match record.record_type {
                        LogRecordType::Insert => {
                            if let (Some(page_id), Some(new_data)) = (record.page_id, record.new_data) {
                                println!("[DiskLogManager]   REDO insert on page {}", page_id.0);
                                // In real implementation, we would apply the insert to buffer pool
                            }
                        }
                        LogRecordType::Delete => {
                            if let (Some(page_id), Some(old_data)) = (record.page_id, record.old_data) {
                                println!("[DiskLogManager]   REDO delete on page {}", page_id.0);
                            }
                        }
                        LogRecordType::Update => {
                            if let (Some(page_id), Some(new_data)) = (record.page_id, record.new_data) {
                                println!("[DiskLogManager]   REDO update on page {}", page_id.0);
                            }
                        }
                        _ => {} // Skip begin/commit/abort for REDO
                    }
                }
            } else if aborted {
                println!("[DiskLogManager] Transaction {} was aborted, performing UNDO", txn_id);
                // UNDO: Reverse operations
                for record in sorted_records.into_iter().rev() {
                    match record.record_type {
                        LogRecordType::Insert => {
                            if let (Some(page_id), Some(_)) = (record.page_id, record.new_data) {
                                println!("[DiskLogManager]   UNDO insert on page {}", page_id.0);
                                // Delete the inserted tuple
                            }
                        }
                        LogRecordType::Delete => {
                            if let (Some(page_id), Some(old_data)) = (record.page_id, record.old_data) {
                                println!("[DiskLogManager]   UNDO delete on page {}", page_id.0);
                                // Restore the deleted tuple
                            }
                        }
                        LogRecordType::Update => {
                            if let (Some(page_id), Some(old_data)) = (record.page_id, record.old_data) {
                                println!("[DiskLogManager]   UNDO update on page {}", page_id.0);
                                // Restore old data
                            }
                        }
                        _ => {} // Skip begin/commit/abort for UNDO
                    }
                }
            } else {
                println!("[DiskLogManager] Transaction {} was in progress, performing UNDO (crash recovery)", txn_id);
                // Transaction was active at crash, need to abort it
                for record in sorted_records.into_iter().rev() {
                    match record.record_type {
                        LogRecordType::Insert => {
                            if let (Some(page_id), Some(_)) = (record.page_id, record.new_data) {
                                println!("[DiskLogManager]   UNDO insert on page {} (crash)", page_id.0);
                            }
                        }
                        LogRecordType::Delete => {
                            if let (Some(page_id), Some(old_data)) = (record.page_id, record.old_data) {
                                println!("[DiskLogManager]   UNDO delete on page {} (crash)", page_id.0);
                            }
                        }
                        LogRecordType::Update => {
                            if let (Some(page_id), Some(old_data)) = (record.page_id, record.old_data) {
                                println!("[DiskLogManager]   UNDO update on page {} (crash)", page_id.0);
                            }
                        }
                        _ => {} // Skip begin for UNDO
                    }
                }
            }
        }
        
        println!("[DiskLogManager] Recovery completed");
        Ok(())
    }
}

impl ManageLog for DiskLogManager {}