use crate::storage::disk::disk_manager::ManageDisk;

use std::sync::Arc;

pub trait ManageLog: Send + Sync {}

pub struct LogManager {
    disk_manager: Arc<dyn ManageDisk>,
}

impl ManageLog for LogManager {}

impl LogManager {
    pub fn new(disk_manager: Arc<dyn ManageDisk>) -> Self {
        Self { disk_manager }
    }
}
