use crate::{
    common::config::LRUK_REPLACER_K, recovery::log_manager::ManageLog,
    storage::disk::disk_manager::ManageDisk,
};

use std::sync::Arc;

pub trait ManageBufferPool {}
pub struct BufferPoolManager;

impl ManageBufferPool for BufferPoolManager {}

impl BufferPoolManager {
    pub fn new(
        num_frames: usize,
        k_dist: Option<usize>,
        disk_manager: Arc<dyn ManageDisk>,
        log_manager: Option<Arc<dyn ManageLog>>,
    ) -> Self {
        let k_dist = k_dist.unwrap_or(LRUK_REPLACER_K);
        // let log_manager = log_manager.unwrap_or(Arc::new(NoopLogManager));
        Self
    }
}
