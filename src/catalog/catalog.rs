use crate::{
    buffer::buffer_pool_manager::ManageBufferPool, concurrency::lock_manager::ManageLock,
    recovery::log_manager::ManageLog,
};

use std::sync::Arc;

pub trait CatalogImpl: Send + Sync {}

pub struct Catalog;

impl CatalogImpl for Catalog {}

impl Catalog {
    pub fn new(
        bpm: Arc<dyn ManageBufferPool>,
        lkm: Option<Arc<dyn ManageLock>>,
        lgm: Option<Arc<dyn ManageLog>>,
    ) -> Self {
        Self
    }
}
