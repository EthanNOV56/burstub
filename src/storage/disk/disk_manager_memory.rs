use std::{
    sync::{Arc, RwLock},
    thread::ThreadId,
};

use crate::{
    common::config::{BURSTUB_PAGE_SIZE, DEFAULT_DB_IO_SIZE, PageId},
    storage::disk::disk_manager::ManageDisk,
};

type Page = [u8; BURSTUB_PAGE_SIZE as _];
type ProtectedPage = RwLock<Page>;

pub struct DiskManagerUnlimitedMemory {
    // bool latency_simulator_enabled_{false};

    // std::mutex latency_processor_mutex_;
    recent_access: [PageId; 4],
    access_ptr: u64,

    // std::mutex mutex_;
    thread_id_: Option<ThreadId>,
    data: Vec<Arc<ProtectedPage>>,
    pages: usize,
}

impl ManageDisk for DiskManagerUnlimitedMemory {}

impl DiskManagerUnlimitedMemory {
    pub fn new() -> Self {
        Self {
            recent_access: [PageId(0); 4],
            access_ptr: 0,
            thread_id_: None,
            data: Vec::new(),
            pages: DEFAULT_DB_IO_SIZE,
        }
    }
}
