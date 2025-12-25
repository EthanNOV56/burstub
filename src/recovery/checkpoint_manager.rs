use crate::{
    buffer::buffer_pool_manager::ManageBufferPool,
    concurrency::transaction_manager::ManageTransaction, recovery::log_manager::ManageLog,
};

use std::sync::Arc;

pub trait ManageCheckPoint {}
pub struct CheckPointManager;

impl ManageCheckPoint for CheckPointManager {}

impl CheckPointManager {
    pub fn new(
        txn_manager: Arc<dyn ManageTransaction>,
        log_manager: Arc<dyn ManageLog>,
        buffer_pool_manager: Arc<dyn ManageBufferPool>,
    ) -> Self {
        Self
    }
}
