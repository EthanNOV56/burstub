use std::collections::HashSet;
use std::fmt::Display;

use crate::common::config::TxnId;

/// Transaction implementation trait
pub trait TransactionImpl: std::any::Any + Send + Sync {
    fn get_transaction_state(&self) -> TransactionState;
    fn get_transaction_id_human_readable(&self) -> String;
    fn get_transaction_id(&self) -> TxnId;
    
    /// Get transaction snapshot for MVCC (default empty slice)
    fn get_snapshot(&self) -> &[i64] {
        &[]
    }
    
    /// Get transaction ID as i64 for MVCC compatibility
    fn get_txn_id_as_i64(&self) -> i64 {
        self.get_transaction_id().0
    }
}

/// Transaction state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionState {
    Running = 0,
    Tainted,
    Committed = 100,
    Aborted,
}

/// Isolation level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationLevel {
    ReadUncommitted,
    ReadCommitted,
    RepeatableRead,
    SnapshotIsolation,
    Serializable,
}

impl Default for IsolationLevel {
    fn default() -> Self {
        IsolationLevel::SnapshotIsolation
    }
}

impl Display for TransactionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionState::Running => write!(f, "RUNNING"),
            TransactionState::Tainted => write!(f, "TAINTED"),
            TransactionState::Committed => write!(f, "COMMITTED"),
            TransactionState::Aborted => write!(f, "ABORTED"),
        }
    }
}

/// Transaction
pub struct Transaction {
    txn_id: TxnId,
    state: TransactionState,
    isolation_level: IsolationLevel,
    read_timestamp: u64,
    /// Set of table/row locks held by this transaction
    locks_held: HashSet<(i32, Option<i32>)>,  // (table_id, rid)
    /// Tables modified by this transaction
    modified_tables: HashSet<i32>,
    /// WSet for SI (write skew detection)
    write_set: HashSet<(i32, i32)>,  // (table_id, rid)
    /// Read set for SI
    read_set: HashSet<(i32, i32)>,   // (table_id, rid)
    /// Snapshot of active transaction IDs at transaction start (for MVCC)
    snapshot: Vec<i64>,
}

impl Transaction {
    pub fn new(txn_id: TxnId) -> Self {
        Self {
            txn_id,
            state: TransactionState::Running,
            isolation_level: IsolationLevel::default(),
            read_timestamp: 0,
            locks_held: HashSet::new(),
            modified_tables: HashSet::new(),
            write_set: HashSet::new(),
            read_set: HashSet::new(),
            snapshot: Vec::new(),
        }
    }

    pub fn with_isolation(mut self, level: IsolationLevel) -> Self {
        self.isolation_level = level;
        self
    }

    pub fn txn_id(&self) -> TxnId {
        self.txn_id
    }

    pub fn state(&self) -> TransactionState {
        self.state
    }

    pub fn set_state(&mut self, state: TransactionState) {
        self.state = state;
    }

    pub fn isolation_level(&self) -> IsolationLevel {
        self.isolation_level
    }

    pub fn read_timestamp(&self) -> u64 {
        self.read_timestamp
    }

    pub fn set_read_timestamp(&mut self, ts: u64) {
        self.read_timestamp = ts;
    }

    /// Add a lock to the transaction's lock set
    pub fn add_lock(&mut self, table_id: i32, rid: Option<i32>) {
        self.locks_held.insert((table_id, rid));
    }

    /// Remove a lock from the transaction's lock set
    pub fn remove_lock(&mut self, table_id: i32, rid: Option<i32>) {
        self.locks_held.remove(&(table_id, rid));
    }

    /// Check if transaction holds a lock
    pub fn holds_lock(&self, table_id: i32, rid: Option<i32>) -> bool {
        self.locks_held.contains(&(table_id, rid))
    }

    /// Get all locks held by this transaction
    pub fn get_locks(&self) -> &HashSet<(i32, Option<i32>)> {
        &self.locks_held
    }

    /// Add a table to the modified set
    pub fn add_modified_table(&mut self, table_id: i32) {
        self.modified_tables.insert(table_id);
    }

    /// Get modified tables
    pub fn get_modified_tables(&self) -> &HashSet<i32> {
        &self.modified_tables
    }

    /// Add to write set
    pub fn add_write(&mut self, table_id: i32, rid: i32) {
        self.write_set.insert((table_id, rid));
    }

    /// Add to read set
    pub fn add_read(&mut self, table_id: i32, rid: i32) {
        self.read_set.insert((table_id, rid));
    }

    /// Get write set
    pub fn get_write_set(&self) -> &HashSet<(i32, i32)> {
        &self.write_set
    }

    /// Get read set
    pub fn get_read_set(&self) -> &HashSet<(i32, i32)> {
        &self.read_set
    }

    /// Set transaction snapshot (list of active transaction IDs at start)
    pub fn set_snapshot(&mut self, snapshot: Vec<i64>) {
        self.snapshot = snapshot;
    }

    /// Get transaction snapshot
    pub fn get_snapshot(&self) -> &[i64] {
        &self.snapshot
    }

    /// Get transaction ID as i64 (for MVCC compatibility)
    pub fn get_txn_id_as_i64(&self) -> i64 {
        self.txn_id.0
    }
}

impl TransactionImpl for Transaction {
    fn get_transaction_state(&self) -> TransactionState {
        self.state
    }

    fn get_transaction_id_human_readable(&self) -> String {
        format!("Txn({})", self.txn_id.0)
    }
    
    fn get_transaction_id(&self) -> TxnId {
        self.txn_id
    }
    
    fn get_snapshot(&self) -> &[i64] {
        &self.snapshot
    }
    
    fn get_txn_id_as_i64(&self) -> i64 {
        self.txn_id.0
    }
}


