//! Simple in-memory log manager for WAL testing
//! 
//! This is a simplified implementation that stores logs in memory,
//! allowing us to test the recovery algorithm without dealing with
//! disk manager interface complexities.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use crate::buffer::buffer_pool_manager::ManageBufferPool;
use crate::common::config::{Lsn, PageId, TxnId};

/// Simple log manager trait (stub for compilation)
pub trait ManageLog: Send + Sync {}

impl ManageLog for SimpleLogManager {}

/// Log record type (same as in log_manager.rs)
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

/// Simple log record (memory-only)
#[derive(Debug, Clone)]
pub struct SimpleLogRecord {
    /// Log sequence number
    pub lsn: Lsn,
    /// Transaction ID
    pub txn_id: TxnId,
    /// Log record type
    pub record_type: LogRecordType,
    /// Previous LSN (for this transaction)
    pub prev_lsn: Lsn,
    /// Page ID (for update/insert/delete)
    pub page_id: Option<PageId>,
    /// Data before (for update/delete)
    pub old_data: Option<Vec<u8>>,
    /// Data after (for update/insert)
    pub new_data: Option<Vec<u8>>,
}

/// Simple in-memory log manager
pub struct SimpleLogManager {
    /// Log buffer (in-memory)
    log_buffer: Mutex<VecDeque<SimpleLogRecord>>,
    /// Current LSN
    current_lsn: Mutex<Lsn>,
    /// Transaction last LSN mapping
    txn_last_lsn: Mutex<HashMap<TxnId, Lsn>>,
}

impl SimpleLogManager {
    /// Create a new simple log manager
    pub fn new() -> Self {
        Self {
            log_buffer: Mutex::new(VecDeque::new()),
            current_lsn: Mutex::new(Lsn(0)),
            txn_last_lsn: Mutex::new(HashMap::new()),
        }
    }
    
    /// Log a transaction begin
    pub fn log_begin(&self, txn_id: TxnId) -> Lsn {
        let mut current_lsn = self.current_lsn.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut log_buffer = self.log_buffer.lock().unwrap();
        
        // Increment LSN
        *current_lsn = Lsn(current_lsn.0 + 1);
        
        let record = SimpleLogRecord {
            lsn: *current_lsn,
            txn_id,
            record_type: LogRecordType::Begin,
            prev_lsn: txn_last_lsn.get(&txn_id).copied().unwrap_or(Lsn(-1)),
            page_id: None,
            old_data: None,
            new_data: None,
        };
        
        // Update transaction's last LSN
        txn_last_lsn.insert(txn_id, *current_lsn);
        
        // Add to buffer
        log_buffer.push_back(record);
        
        *current_lsn
    }
    
    /// Log a transaction commit
    pub fn log_commit(&self, txn_id: TxnId) -> Lsn {
        let mut current_lsn = self.current_lsn.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut log_buffer = self.log_buffer.lock().unwrap();
        
        // Increment LSN
        *current_lsn = Lsn(current_lsn.0 + 1);
        
        let record = SimpleLogRecord {
            lsn: *current_lsn,
            txn_id,
            record_type: LogRecordType::Commit,
            prev_lsn: txn_last_lsn.get(&txn_id).copied().unwrap_or(Lsn(-1)),
            page_id: None,
            old_data: None,
            new_data: None,
        };
        
        // Update transaction's last LSN
        txn_last_lsn.insert(txn_id, *current_lsn);
        
        // Add to buffer
        log_buffer.push_back(record);
        
        *current_lsn
    }
    
    /// Log a transaction abort
    pub fn log_abort(&self, txn_id: TxnId) -> Lsn {
        let mut current_lsn = self.current_lsn.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut log_buffer = self.log_buffer.lock().unwrap();
        
        // Increment LSN
        *current_lsn = Lsn(current_lsn.0 + 1);
        
        let record = SimpleLogRecord {
            lsn: *current_lsn,
            txn_id,
            record_type: LogRecordType::Abort,
            prev_lsn: txn_last_lsn.get(&txn_id).copied().unwrap_or(Lsn(-1)),
            page_id: None,
            old_data: None,
            new_data: None,
        };
        
        // Update transaction's last LSN
        txn_last_lsn.insert(txn_id, *current_lsn);
        
        // Add to buffer
        log_buffer.push_back(record);
        
        *current_lsn
    }
    
    /// Log an insert operation
    pub fn log_insert(&self, txn_id: TxnId, page_id: PageId, new_data: Vec<u8>) -> Lsn {
        let mut current_lsn = self.current_lsn.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut log_buffer = self.log_buffer.lock().unwrap();
        
        // Increment LSN
        *current_lsn = Lsn(current_lsn.0 + 1);
        
        let record = SimpleLogRecord {
            lsn: *current_lsn,
            txn_id,
            record_type: LogRecordType::Insert,
            prev_lsn: txn_last_lsn.get(&txn_id).copied().unwrap_or(Lsn(-1)),
            page_id: Some(page_id),
            old_data: None,
            new_data: Some(new_data),
        };
        
        // Update transaction's last LSN
        txn_last_lsn.insert(txn_id, *current_lsn);
        
        // Add to buffer
        log_buffer.push_back(record);
        
        *current_lsn
    }
    
    /// Log a delete operation
    pub fn log_delete(&self, txn_id: TxnId, page_id: PageId, old_data: Vec<u8>) -> Lsn {
        let mut current_lsn = self.current_lsn.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut log_buffer = self.log_buffer.lock().unwrap();
        
        // Increment LSN
        *current_lsn = Lsn(current_lsn.0 + 1);
        
        let record = SimpleLogRecord {
            lsn: *current_lsn,
            txn_id,
            record_type: LogRecordType::Delete,
            prev_lsn: txn_last_lsn.get(&txn_id).copied().unwrap_or(Lsn(-1)),
            page_id: Some(page_id),
            old_data: Some(old_data),
            new_data: None,
        };
        
        // Update transaction's last LSN
        txn_last_lsn.insert(txn_id, *current_lsn);
        
        // Add to buffer
        log_buffer.push_back(record);
        
        *current_lsn
    }
    
    /// Log an update operation
    pub fn log_update(&self, txn_id: TxnId, page_id: PageId, old_data: Vec<u8>, new_data: Vec<u8>) -> Lsn {
        let mut current_lsn = self.current_lsn.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut log_buffer = self.log_buffer.lock().unwrap();
        
        // Increment LSN
        *current_lsn = Lsn(current_lsn.0 + 1);
        
        let record = SimpleLogRecord {
            lsn: *current_lsn,
            txn_id,
            record_type: LogRecordType::Update,
            prev_lsn: txn_last_lsn.get(&txn_id).copied().unwrap_or(Lsn(-1)),
            page_id: Some(page_id),
            old_data: Some(old_data),
            new_data: Some(new_data),
        };
        
        // Update transaction's last LSN
        txn_last_lsn.insert(txn_id, *current_lsn);
        
        // Add to buffer
        log_buffer.push_back(record);
        
        *current_lsn
    }
    
    /// Get all logs for recovery
    pub fn get_logs(&self) -> Vec<SimpleLogRecord> {
        let log_buffer = self.log_buffer.lock().unwrap();
        log_buffer.iter().cloned().collect()
    }
    
    /// Clear all logs (for testing)
    pub fn clear(&self) {
        let mut log_buffer = self.log_buffer.lock().unwrap();
        let mut txn_last_lsn = self.txn_last_lsn.lock().unwrap();
        let mut current_lsn = self.current_lsn.lock().unwrap();
        
        log_buffer.clear();
        txn_last_lsn.clear();
        *current_lsn = Lsn(0);
    }
    
    /// Get transaction status from logs
    pub fn get_transaction_status(&self, txn_id: TxnId) -> (bool, bool) {
        // Returns (has_committed, has_aborted)
        let log_buffer = self.log_buffer.lock().unwrap();
        
        let mut has_commit = false;
        let mut has_abort = false;
        
        for record in log_buffer.iter() {
            if record.txn_id == txn_id {
                match record.record_type {
                    LogRecordType::Commit => has_commit = true,
                    LogRecordType::Abort => has_abort = true,
                    _ => {}
                }
            }
        }
        
        (has_commit, has_abort)
    }
    
    /// Simple recovery algorithm (redo committed, undo aborted)
    pub fn recover(&self, bpm: &Arc<dyn ManageBufferPool>) -> anyhow::Result<()> {
        println!("[SimpleLogManager] Starting recovery...");
        
        // Group logs by transaction
        let logs = self.get_logs();
        let mut txns: HashMap<TxnId, Vec<SimpleLogRecord>> = HashMap::new();
        
        for log in &logs {
            txns.entry(log.txn_id)
                .or_insert_with(Vec::new)
                .push(log.clone());
        }
        
        println!("[SimpleLogManager] Found {} transactions", txns.len());
        
        // Process each transaction
        for (txn_id, txn_logs) in &txns {
            println!("[SimpleLogManager] Processing transaction {}", txn_id.0);
            
            // Check if transaction committed
            let (has_commit, has_abort) = self.get_transaction_status(txn_id.clone());
            
            if has_commit {
                println!("[SimpleLogManager] Transaction {} committed, performing REDO", txn_id.0);
                // REDO: reapply all operations
                for log in txn_logs {
                    match log.record_type {
                        LogRecordType::Insert => {
                            println!("[SimpleLogManager]   REDO insert on page {:?}", log.page_id);
                            // In a real implementation, we would re-insert the tuple
                        }
                        LogRecordType::Delete => {
                            println!("[SimpleLogManager]   REDO delete on page {:?}", log.page_id);
                            // In a real implementation, we would re-delete the tuple
                        }
                        LogRecordType::Update => {
                            println!("[SimpleLogManager]   REDO update on page {:?}", log.page_id);
                            // In a real implementation, we would re-apply the update
                        }
                        _ => {}
                    }
                }
            } else if has_abort {
                println!("[SimpleLogManager] Transaction {} aborted, performing UNDO", txn_id.0);
                // UNDO: reverse operations in reverse order
                for log in txn_logs.iter().rev() {
                    match log.record_type {
                        LogRecordType::Insert => {
                            println!("[SimpleLogManager]   UNDO insert on page {:?}", log.page_id);
                            // Insert needs to be undone by deleting
                        }
                        LogRecordType::Delete => {
                            println!("[SimpleLogManager]   UNDO delete on page {:?}", log.page_id);
                            // Delete needs to be undone by re-inserting old data
                        }
                        LogRecordType::Update => {
                            println!("[SimpleLogManager]   UNDO update on page {:?}", log.page_id);
                            // Update needs to be undone by restoring old data
                        }
                        _ => {}
                    }
                }
            } else {
                // Transaction in progress (no commit or abort)
                println!("[SimpleLogManager] Transaction {} was in progress, performing UNDO", txn_id.0);
                // Treat as aborted and undo
                for log in txn_logs.iter().rev() {
                    match log.record_type {
                        LogRecordType::Insert => {
                            println!("[SimpleLogManager]   UNDO insert on page {:?}", log.page_id);
                        }
                        LogRecordType::Delete => {
                            println!("[SimpleLogManager]   UNDO delete on page {:?}", log.page_id);
                        }
                        LogRecordType::Update => {
                            println!("[SimpleLogManager]   UNDO update on page {:?}", log.page_id);
                        }
                        _ => {}
                    }
                }
            }
        }
        
        println!("[SimpleLogManager] Recovery completed");
        Ok(())
    }
}
