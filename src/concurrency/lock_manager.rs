//! Lock Manager for BurstUB
//! 
//! Handles transactions requesting locks on database records (rows) and tables.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::common::config::{PageId, TxnId};

/// Lock mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockMode {
    Shared,
    Exclusive,
    IntentionShared,
    IntentionExclusive,
    SharedIntentionExclusive,
}

/// Lock request
#[derive(Debug)]
pub struct LockRequest {
    pub txn_id: TxnId,
    pub lock_mode: LockMode,
    pub table_id: i32,
    pub rid: Option<PageId>,  // Row ID (None for table lock)
    pub granted: bool,
}

impl LockRequest {
    pub fn new_shared(txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> Self {
        Self {
            txn_id,
            lock_mode: LockMode::Shared,
            table_id,
            rid,
            granted: false,
        }
    }

    pub fn new_exclusive(txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> Self {
        Self {
            txn_id,
            lock_mode: LockMode::Exclusive,
            table_id,
            rid,
            granted: false,
        }
    }
}

/// Lock request queue for a single resource
#[derive(Debug)]
pub struct LockRequestQueue {
    pub request_queue: Vec<Arc<Mutex<LockRequest>>>,
    pub upgrading_txn: Option<TxnId>,
}

impl LockRequestQueue {
    pub fn new() -> Self {
        Self {
            request_queue: Vec::new(),
            upgrading_txn: None,
        }
    }
}

/// Lock manager
pub struct LockManager {
    txn_manager: Option<Arc<dyn ManageTransaction>>,
    /// Lock tables: (table_id, rid) -> LockRequestQueue
    lock_tables: Mutex<HashMap<(i32, Option<PageId>), Arc<Mutex<LockRequestQueue>>>>,
    /// Enable deadlock detection
    enable_deadlock_detection: bool,
}

impl LockManager {
    pub fn new() -> Self {
        Self {
            txn_manager: None,
            lock_tables: Mutex::new(HashMap::new()),
            enable_deadlock_detection: true,
        }
    }

    /// Set transaction manager for deadlock detection
    pub fn set_transaction_manager(&mut self, txnm: Arc<dyn ManageTransaction>) {
        self.txn_manager = Some(txnm);
    }

    /// Acquire a shared lock
    pub fn lock_shared(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool {
        let key = (table_id, rid);
        
        // Get or create lock queue
        let queue = {
            let mut tables = self.lock_tables.lock().unwrap();
            tables.entry(key).or_insert_with(|| Arc::new(Mutex::new(LockRequestQueue::new()))).clone()
        };
        
        let mut queue_guard = queue.lock().unwrap();
        
        // Check if we can acquire the lock
        // For now, simplified: if no exclusive locks, can acquire
        let can_acquire = queue_guard.request_queue.iter().all(|req| {
            let r = req.lock().unwrap();
            r.lock_mode == LockMode::Shared || r.txn_id == txn_id
        });
        
        if can_acquire {
            let request = Arc::new(Mutex::new(LockRequest {
                txn_id,
                lock_mode: LockMode::Shared,
                table_id,
                rid,
                granted: true,
            }));
            queue_guard.request_queue.push(request);
            true
        } else {
            // Add to queue and wait
            let request = Arc::new(Mutex::new(LockRequest {
                txn_id,
                lock_mode: LockMode::Shared,
                table_id,
                rid,
                granted: false,
            }));
            queue_guard.request_queue.push(request.clone());
            
            // Wait for lock to be granted (simplified - just loop)
            while !request.lock().unwrap().granted {
                // In a real implementation, use cv.wait()
                // For now, just return false to indicate failure
                return false;
            }
            
            true
        }
    }

    /// Acquire an exclusive lock
    pub fn lock_exclusive(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool {
        let key = (table_id, rid);
        
        // Get or create lock queue
        let queue = {
            let mut tables = self.lock_tables.lock().unwrap();
            tables.entry(key).or_insert_with(|| Arc::new(Mutex::new(LockRequestQueue::new()))).clone()
        };
        
        let mut queue_guard = queue.lock().unwrap();
        
        // Check if we can acquire - must be no other locks
        let can_acquire = queue_guard.request_queue.is_empty() || 
            queue_guard.request_queue.iter().all(|req| {
                let r = req.lock().unwrap();
                r.txn_id == txn_id
            });
        
        if can_acquire {
            let request = Arc::new(Mutex::new(LockRequest {
                txn_id,
                lock_mode: LockMode::Exclusive,
                table_id,
                rid,
                granted: true,
            }));
            queue_guard.request_queue.push(request);
            true
        } else {
            // Add to queue and wait
            let request = Arc::new(Mutex::new(LockRequest {
                txn_id,
                lock_mode: LockMode::Exclusive,
                table_id,
                rid,
                granted: false,
            }));
            queue_guard.request_queue.push(request.clone());
            
            // Wait for lock to be granted (simplified - just loop)
            while !request.lock().unwrap().granted {
                return false;
            }
            
            true
        }
    }

    /// Upgrade lock (from shared to exclusive)
    pub fn lock_upgrade(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool {
        let key = (table_id, rid);
        
        let tables = self.lock_tables.lock().unwrap();
        
        if let Some(queue) = tables.get(&key) {
            let mut queue_guard = queue.lock().unwrap();
            
            // Find our request and upgrade it
            for req in &queue_guard.request_queue {
                let mut r = req.lock().unwrap();
                if r.txn_id == txn_id && r.lock_mode == LockMode::Shared {
                    r.lock_mode = LockMode::Exclusive;
                    return true;
                }
            }
        }
        
        false
    }

    /// Release a lock
    pub fn unlock(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool {
        let key = (table_id, rid);
        
        let mut tables = self.lock_tables.lock().unwrap();
        
        if let Some(queue) = tables.get(&key) {
            let mut queue_guard = queue.lock().unwrap();
            let before_len = queue_guard.request_queue.len();
            
            // Remove the request from queue
            queue_guard.request_queue.retain(|req| {
                let r = req.lock().unwrap();
                r.txn_id != txn_id
            });
            
            let after_len = queue_guard.request_queue.len();
            
            // If queue became empty, remove it
            if after_len == 0 && before_len > 0 {
                drop(queue_guard); // Release lock before removing from HashMap
                tables.remove(&key);
            } else {
                // Notify waiting transactions (simplified)
                // queue_guard.cv.notify_all();
            }
            
            true
        } else {
            false
        }
    }

    /// Unlock all locks for a transaction
    pub fn unlock_all(&self, txn_id: TxnId) {
        let mut tables = self.lock_tables.lock().unwrap();
        let mut empty_keys = Vec::new();
        
        for (key, queue) in tables.iter() {
            let mut queue_guard = queue.lock().unwrap();
            let before_len = queue_guard.request_queue.len();
            queue_guard.request_queue.retain(|req| {
                let r = req.lock().unwrap();
                r.txn_id != txn_id
            });
            let after_len = queue_guard.request_queue.len();
            
            // If queue became empty, mark for removal
            if after_len == 0 && before_len > 0 {
                empty_keys.push(key.clone());
            }
            // queue_guard.cv.notify_all();
        }
        
        // Remove empty queues
        for key in empty_keys {
            tables.remove(&key);
        }
    }

    /// Get lock manager table size
    pub fn get_size(&self) -> usize {
        let tables = self.lock_tables.lock().unwrap();
        tables.len()
    }
}

use crate::concurrency::transaction_manager::ManageTransaction;

pub trait ManageLock: Send + Sync {
    fn set_transaction_manager(&mut self, txnm: std::sync::Weak<dyn ManageTransaction>);
    
    /// Acquire a shared lock
    fn lock_shared(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool;
    
    /// Acquire an exclusive lock
    fn lock_exclusive(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool;
    
    /// Release a specific lock
    fn unlock(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool;
    
    /// Release all locks for a transaction
    fn unlock_all(&self, txn_id: TxnId);
}

impl ManageLock for LockManager {
    fn set_transaction_manager(&mut self, txnm: std::sync::Weak<dyn ManageTransaction>) {
        // This is a simplified version - full implementation would use the Weak reference
        self.txn_manager = None;
    }
    
    fn lock_shared(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool {
        self.lock_shared(txn_id, table_id, rid)
    }
    
    fn lock_exclusive(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool {
        self.lock_exclusive(txn_id, table_id, rid)
    }
    
    fn unlock(&self, txn_id: TxnId, table_id: i32, rid: Option<PageId>) -> bool {
        self.unlock(txn_id, table_id, rid)
    }
    
    fn unlock_all(&self, txn_id: TxnId) {
        self.unlock_all(txn_id)
    }
}

impl Default for LockManager {
    fn default() -> Self {
        Self::new()
    }
}
