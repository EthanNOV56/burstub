//! Simple in-memory log manager for testing

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::common::config::{Lsn, PageId, TxnId};
use crate::buffer::buffer_pool_manager::ManageBufferPool;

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

/// Simple in-memory log manager
pub struct SimpleLogManager {
    /// Log buffer (in-memory)
    log_buffer: Mutex<VecDeque<LogRecord>>,
    /// Current LSN
    current_lsn: Mutex<Lsn>,
    /// Persistent LSN (flushed to disk)
    persistent_lsn: Mutex<Lsn>,
}

impl SimpleLogManager {
    pub fn new() -> Self {
        Self {
            log_buffer: Mutex::new(VecDeque::new()),
            current_lsn: Mutex::new(Lsn(0)),
            persistent_lsn: Mutex::new(Lsn(-1)),
        }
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
    
    /// Flush log records (no-op for in-memory manager)
    pub fn flush(&self) -> Result<Lsn, String> {
        let mut buffer = self.log_buffer.lock().unwrap();
        let mut persistent_lsn = self.persistent_lsn.lock().unwrap();
        
        if buffer.is_empty() {
            return Ok(Lsn(-1));
        }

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
    
    /// Get all log records (for testing/recovery)
    pub fn get_all_records(&self) -> Vec<LogRecord> {
        let buffer = self.log_buffer.lock().unwrap();
        buffer.iter().cloned().collect()
    }
    
    /// Simple recovery - just returns Ok for testing
    pub fn recover(&self, _buffer_pool: Arc<dyn ManageBufferPool>) -> Result<(), String> {
        println!("[SimpleLogManager] Recovery simulation - would replay {} log records", 
                 self.log_buffer.lock().unwrap().len());
        Ok(())
    }
}

pub trait ManageLog: Send + Sync {}

impl ManageLog for SimpleLogManager {}