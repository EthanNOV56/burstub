use crate::concurrency::{lock_manager::ManageLock, transaction::Transaction};

use std::sync::Arc;

pub trait ManageTransaction {
    fn current_txn(&self) -> Option<&Box<dyn Transaction>>;
}

pub struct TransactionManager;

impl ManageTransaction for TransactionManager {
    fn current_txn(&self) -> Option<&Box<dyn Transaction>> {
        unimplemented!()
    }
}

impl TransactionManager {
    pub fn new(lock_manager: Arc<dyn ManageLock>) -> Self {
        Self
    }
}
