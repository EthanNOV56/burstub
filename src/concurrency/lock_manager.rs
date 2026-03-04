use crate::concurrency::transaction_manager::ManageTransaction;

use std::sync::Weak;

pub trait ManageLock: Send + Sync {
    fn set_transaction_manager(&mut self, txnm: Weak<dyn ManageTransaction>);
}

pub struct LockManager {
    pub txn_manager: Option<Weak<dyn ManageTransaction>>,
}

impl ManageLock for LockManager {
    fn set_transaction_manager(&mut self, txnm: Weak<dyn ManageTransaction>) {
        self.txn_manager = Some(txnm);
    }
}

impl LockManager {
    pub fn new() -> Self {
        Self { txn_manager: None }
    }
}
