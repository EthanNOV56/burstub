use crate::concurrency::{
    lock_manager::ManageLock,
    transaction::{IsolationLevel, TransactionImpl},
};

use std::sync::Arc;

//TODO: consider refactoring
// TransactionManager
// TransactionManagerWithLock
pub trait ManageTransaction: Send + Sync {
    fn current_txn(&self) -> Option<&Box<dyn TransactionImpl>>;
    fn begin(&self, iso: Option<IsolationLevel>) -> Box<dyn TransactionImpl>;
}

pub struct TransactionManager;

impl ManageTransaction for TransactionManager {
    fn current_txn(&self) -> Option<&Box<dyn TransactionImpl>> {
        None
    }

    fn begin(&self, iso: Option<IsolationLevel>) -> Box<dyn TransactionImpl> {
        unimplemented!();
        let iso = iso.unwrap_or(IsolationLevel::SnapshotIsolation);
        // std::unique_lock<std::shared_mutex> l(txn_map_mutex_);
        // auto txn_id = next_txn_id_++;
        // auto txn = std::make_unique<Transaction>(txn_id, isolation_level);
        // auto *txn_ref = txn.get();
        // txn_map_.insert(std::make_pair(txn_id, std::move(txn)));

        // // TODO(fall2023): set the timestamps here. Watermark updated below.

        // running_txns_.AddTxn(txn_ref->read_ts_);
        // return txn_ref;
    }
}

impl TransactionManager {
    pub fn new(lock_manager: Option<Arc<dyn ManageLock>>) -> Self {
        Self
    }
}
