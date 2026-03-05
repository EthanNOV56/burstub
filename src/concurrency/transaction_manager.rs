use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use crate::common::config::TxnId;
use crate::concurrency::{
    lock_manager::ManageLock,
    transaction::{IsolationLevel, Transaction, TransactionImpl, TransactionState},
};
use crate::recovery::simple_log_manager::SimpleLogManager;

//TODO: consider refactoring
// TransactionManager
// TransactionManagerWithLock
pub trait ManageTransaction: Send + Sync {
    fn current_txn(&self) -> Option<&Box<dyn TransactionImpl>>;
    fn begin(&self, iso: Option<IsolationLevel>) -> Arc<dyn TransactionImpl>;
    fn commit(&self, txn: Arc<dyn TransactionImpl>) -> Result<(), String>;
    fn abort(&self, txn: Arc<dyn TransactionImpl>) -> Result<(), String>;
}

pub struct TransactionManager {
    /// Next transaction ID
    next_txn_id: Mutex<TxnId>,
    /// Active transactions (txn_id -> Transaction)
    active_txns: RwLock<HashMap<TxnId, Arc<dyn TransactionImpl>>>,
    /// Lock manager (optional)
    lock_manager: Option<Arc<dyn ManageLock>>,
    /// Log manager for WAL (optional)
    log_manager: Option<Arc<SimpleLogManager>>,
}

impl ManageTransaction for TransactionManager {
    fn current_txn(&self) -> Option<&Box<dyn TransactionImpl>> {
        // For simplicity, we'll just return None for now
        // In a real implementation, this would use thread-local storage
        None
    }

    fn begin(&self, iso: Option<IsolationLevel>) -> Arc<dyn TransactionImpl> {
        let isolation_level = iso.unwrap_or(IsolationLevel::SnapshotIsolation);
        
        // Generate new transaction ID
        let txn_id = {
            let mut next_id = self.next_txn_id.lock().unwrap();
            let id = *next_id;
            *next_id = TxnId(next_id.0 + 1);
            id
        };
        
        println!("[TransactionManager] Beginning transaction {} with isolation level: {:?}", 
                 txn_id.0, isolation_level);
        
        // Create snapshot of currently active transactions (for MVCC)
        let snapshot: Vec<i64> = {
            let active_txns = self.active_txns.read().unwrap();
            active_txns.keys().map(|id| id.0).collect()
        };
        
        println!("[TransactionManager] Transaction {} snapshot: {:?}", txn_id.0, snapshot);
        
        // Create new transaction
        let mut transaction = Transaction::new(txn_id);
        transaction = transaction.with_isolation(isolation_level);
        transaction.set_read_timestamp(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros() as u64);
        transaction.set_snapshot(snapshot);
        
        let transaction_arc: Arc<dyn TransactionImpl> = Arc::new(transaction);
        
        // Log begin to WAL if log manager is available
        if let Some(log_manager) = &self.log_manager {
            log_manager.log_begin(txn_id);
            println!("[TransactionManager] Logged BEGIN to WAL for transaction {}", txn_id.0);
        }
        
        // Store in active transactions map
        {
            let mut active_txns = self.active_txns.write().unwrap();
            active_txns.insert(txn_id, transaction_arc.clone());
        }
        
        transaction_arc
    }

    fn commit(&self, txn: Arc<dyn TransactionImpl>) -> Result<(), String> {
        let txn_id = txn.get_transaction_id();
        
        println!("[TransactionManager] Committing transaction {}", txn_id.0);
        
        // Log commit to WAL if log manager is available
        if let Some(log_manager) = &self.log_manager {
            log_manager.log_commit(txn_id);
            println!("[TransactionManager] Logged COMMIT to WAL for transaction {}", txn_id.0);
        }
        
        // Release locks if lock manager is available
        if let Some(lock_manager) = &self.lock_manager {
            lock_manager.unlock_all(txn_id);
            println!("[TransactionManager] Released all locks for transaction {}", txn_id.0);
        }
        
        // Remove from active transactions
        {
            let mut active_txns = self.active_txns.write().unwrap();
            active_txns.remove(&txn_id);
        }
        
        Ok(())
    }

    fn abort(&self, txn: Arc<dyn TransactionImpl>) -> Result<(), String> {
        let txn_id = txn.get_transaction_id();
        
        println!("[TransactionManager] Aborting transaction {}", txn_id.0);
        
        // Log abort to WAL if log manager is available
        if let Some(log_manager) = &self.log_manager {
            log_manager.log_abort(txn_id);
            println!("[TransactionManager] Logged ABORT to WAL for transaction {}", txn_id.0);
        }
        
        // Release locks if lock manager is available
        if let Some(lock_manager) = &self.lock_manager {
            lock_manager.unlock_all(txn_id);
            println!("[TransactionManager] Released all locks for aborted transaction {}", txn_id.0);
        }
        
        // Remove from active transactions
        {
            let mut active_txns = self.active_txns.write().unwrap();
            active_txns.remove(&txn_id);
        }
        
        Ok(())
    }
}

impl TransactionManager {
    pub fn new(lock_manager: Option<Arc<dyn ManageLock>>) -> Self {
        Self {
            next_txn_id: Mutex::new(TxnId(1000)), // Start from 1000 for readability
            active_txns: RwLock::new(HashMap::new()),
            lock_manager,
            log_manager: None,
        }
    }
    
    pub fn new_with_log_manager(
        lock_manager: Option<Arc<dyn ManageLock>>,
        log_manager: Option<Arc<SimpleLogManager>>,
    ) -> Self {
        Self {
            next_txn_id: Mutex::new(TxnId(1000)),
            active_txns: RwLock::new(HashMap::new()),
            lock_manager,
            log_manager,
        }
    }
    
    /// Get the number of active transactions
    pub fn active_count(&self) -> usize {
        let active_txns = self.active_txns.read().unwrap();
        active_txns.len()
    }
    
    /// Get all active transaction IDs
    pub fn active_txn_ids(&self) -> Vec<TxnId> {
        let active_txns = self.active_txns.read().unwrap();
        active_txns.keys().cloned().collect()
    }
}


