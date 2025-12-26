use crate::{
    buffer::buffer_pool_manager::ManageBufferPool, catalog::catalog::CatalogImpl,
    concurrency::transaction_manager::ManageTransaction,
};

use std::sync::Arc;

pub trait Executor {}
pub struct ExecutionEngine;

impl Executor for ExecutionEngine {}

impl ExecutionEngine {
    pub fn new(
        bpm: Arc<dyn ManageBufferPool>,
        txnm: Arc<dyn ManageTransaction>,
        ctl: Arc<dyn CatalogImpl>,
    ) -> Self {
        Self
    }
}
