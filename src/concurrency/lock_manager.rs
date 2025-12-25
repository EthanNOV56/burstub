use crate::concurrency::transaction_manager::ManageTransaction;

use std::sync::Arc;

pub trait ManageLock {}
pub struct LockManager {
    pub txn_manager: Option<Arc<dyn ManageTransaction>>,
}

impl ManageLock for LockManager {}

impl LockManager {
    pub fn new() -> Self {
        unimplemented!()
    }
}
