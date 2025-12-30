use crate::{
    common::config::{BURSTUB_PAGE_SIZE, DEFAULT_DB_IO_SIZE, PageId},
    storage::disk::disk_manager::ManageDisk,
};

use std::{
    sync::{Arc, Mutex, RwLock},
    thread::ThreadId,
};

type Page = [u8; BURSTUB_PAGE_SIZE as _];
type ProtectedPage = RwLock<Page>;

pub struct DiskManagerUnlimitedMemory {
    // bool latency_simulator_enabled_{false};

    // std::mutex latency_processor_mutex_;
    recent_access: [PageId; 4],
    access_ptr: u64,

    mtx: Mutex<()>,
    thread_id_: Option<ThreadId>,
    data: Vec<Arc<ProtectedPage>>,
    pages: usize,
}

impl ManageDisk for DiskManagerUnlimitedMemory {
    fn read_page(&mut self, page_id: PageId, page_data: &mut [u8]) -> anyhow::Result<()> {
        unimplemented!("read_page")
    }

    fn write_page(&mut self, page_id: PageId, page_data: &[u8]) -> anyhow::Result<()> {
        unimplemented!("write_page")
    }

    fn read_log(&mut self, log_data: &mut [u8], size: usize, offset: usize) -> anyhow::Result<()> {
        unimplemented!("read_log")
    }

    fn write_log(&mut self, log_data: &[u8], size: usize) -> anyhow::Result<()> {
        unimplemented!("write_log")
    }

    fn delete_page(&mut self, page_id: PageId) -> anyhow::Result<()> {
        unimplemented!("delete_page")
    }

    fn flush_log_f(&self) -> &Option<tokio::sync::oneshot::Sender<()>> {
        unimplemented!("flush_log_f")
    }

    fn flush_log_f_mut(&mut self) -> &mut Option<tokio::sync::oneshot::Sender<()>> {
        unimplemented!("flush_log_f_mut")
    }

    fn get_flush_state(&self) -> bool {
        unimplemented!("get_flush_state")
    }

    fn get_log_file_name(&self) -> String {
        unimplemented!("get_log_file_name")
    }

    fn get_num_deletes(&self) -> usize {
        unimplemented!("get_num_deletes")
    }

    fn get_num_flushes(&self) -> usize {
        unimplemented!("get_num_flushes")
    }

    fn get_num_writes(&self) -> usize {
        unimplemented!("get_num_writes")
    }

    fn increase_disk_space(&mut self, pages: usize) -> anyhow::Result<()> {
        unimplemented!("increase_disk_space")
    }
}

impl DiskManagerUnlimitedMemory {
    pub fn new() -> Self {
        Self {
            recent_access: [PageId(0); 4],
            access_ptr: 0,
            mtx: Mutex::new(()),
            thread_id_: None,
            data: Vec::new(),
            pages: DEFAULT_DB_IO_SIZE,
        }
    }
}
