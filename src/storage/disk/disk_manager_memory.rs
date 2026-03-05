use crate::{
    common::config::{BURSTUB_PAGE_SIZE, DEFAULT_DB_IO_SIZE, PageId},
    storage::disk::disk_manager::ManageDisk,
};

use anyhow;
use std::{
    mem::ManuallyDrop,
    sync::{Arc, Mutex, RwLock},
    thread::ThreadId,
};
use tokio::sync::oneshot;


type Page = [u8; BURSTUB_PAGE_SIZE as _];
type ProtectedPage = RwLock<Page>;

#[repr(C, align(64))]
pub struct DiskManagerUnlimitedMemory {
    // bool latency_simulator_enabled_{false};

    // std::mutex latency_processor_mutex_;
    flush_log_f: ManuallyDrop<Option<oneshot::Sender<()>>>,  // Use ManuallyDrop to prevent tokio cleanup
    log_data: Mutex<Vec<u8>>,  // For storing log records
    data: Vec<Arc<ProtectedPage>>,
    recent_access: [PageId; 4],
    access_ptr: u64,
    pages: usize,
    num_writes: usize,
    num_deletes: usize,
    mtx: Mutex<()>,
    thread_id_: Option<ThreadId>,
    // Padding to ensure 64-byte alignment
    _padding: [u8; 48],  // Back to original size since ManuallyDrop<Option<oneshot::Sender<()>>> same size as Option<oneshot::Sender<()>>
}

impl ManageDisk for DiskManagerUnlimitedMemory {
    fn read_page(&mut self, page_id: PageId, page_data: &mut [u8]) -> anyhow::Result<()> {
        if page_id.0 < 0 {
            return Err(anyhow::anyhow!("Invalid page id: {}", page_id.0));
        }
        
        let idx = page_id.0 as usize;
        let _guard = self.mtx.lock().unwrap();
        
        // Ensure data vector is large enough
        if idx >= self.data.len() {
            // Page not initialized, fill with zeros
            page_data.fill(0);
            return Ok(());
        }
        
        let page_arc = &self.data[idx];
        let page_lock = page_arc.read().unwrap();
        
        // Copy page data to output buffer
        if page_data.len() >= page_lock.len() {
            page_data[..page_lock.len()].copy_from_slice(&page_lock[..]);
        } else {
            page_data.copy_from_slice(&page_lock[..page_data.len()]);
        }
        
        Ok(())
    }

    fn write_page(&mut self, page_id: PageId, page_data: &[u8]) -> anyhow::Result<()> {
        if page_id.0 < 0 {
            return Err(anyhow::anyhow!("Invalid page id: {}", page_id.0));
        }
        
        let idx = page_id.0 as usize;
        let _guard = self.mtx.lock().unwrap();
        
        // Ensure data vector is large enough
        if idx >= self.data.len() {
            self.data.resize_with(idx + 1, || Arc::new(RwLock::new([0u8; BURSTUB_PAGE_SIZE as _])));
        }
        
        let page_arc = &self.data[idx];
        let mut page_lock = page_arc.write().unwrap();
        
        // Copy data to page
        let page_len = page_lock.len();
        if page_len >= page_data.len() {
            page_lock[..page_data.len()].copy_from_slice(page_data);
            // Zero out the rest if page_data is smaller
            if page_len > page_data.len() {
                page_lock[page_data.len()..].fill(0);
            }
        } else {
            page_lock.copy_from_slice(&page_data[..page_len]);
        }
        
        self.num_writes += 1;
        Ok(())
    }

    fn read_log(&mut self, log_data: &mut [u8], size: usize, offset: usize) -> anyhow::Result<()> {
        let log_buffer = self.log_data.lock().unwrap();
        
        if offset >= log_buffer.len() {
            // End of log
            return Err(anyhow::anyhow!("Read past end of log"));
        }
        
        let bytes_to_read = std::cmp::min(size, log_buffer.len() - offset);
        if bytes_to_read > log_data.len() {
            return Err(anyhow::anyhow!("Output buffer too small"));
        }
        
        log_data[..bytes_to_read].copy_from_slice(&log_buffer[offset..offset + bytes_to_read]);
        
        // Fill the rest with zeros if needed
        if bytes_to_read < log_data.len() {
            log_data[bytes_to_read..].fill(0);
        }
        
        Ok(())
    }

    fn write_log(&mut self, log_data: &[u8], size: usize) -> anyhow::Result<()> {
        let mut log_buffer = self.log_data.lock().unwrap();
        
        // Ensure we don't write more than size bytes (though size should equal log_data.len())
        let bytes_to_write = std::cmp::min(size, log_data.len());
        log_buffer.extend_from_slice(&log_data[..bytes_to_write]);
        
        Ok(())
    }

    fn delete_page(&mut self, _page_id: PageId) -> anyhow::Result<()> {
        // Simple memory manager doesn't reclaim space
        self.num_deletes += 1;
        Ok(())
    }

    fn flush_log_f(&self) -> &Option<oneshot::Sender<()>> {
        &self.flush_log_f
    }

    fn flush_log_f_mut(&mut self) -> &mut Option<oneshot::Sender<()>> {
        &mut self.flush_log_f
    }

    fn get_flush_state(&self) -> bool {
        false
    }

    fn get_log_file_name(&self) -> String {
        String::new()
    }

    fn get_num_deletes(&self) -> usize {
        self.num_deletes
    }

    fn get_num_flushes(&self) -> usize {
        0
    }

    fn get_num_writes(&self) -> usize {
        self.num_writes
    }

    fn increase_disk_space(&mut self, pages: usize) -> anyhow::Result<()> {
        let _guard = self.mtx.lock().unwrap();
        self.pages = pages;
        // For memory manager, we just ensure capacity
        if self.data.len() < pages {
            self.data.resize_with(pages, || Arc::new(RwLock::new([0u8; BURSTUB_PAGE_SIZE as _])));
        }
        Ok(())
    }
}

impl DiskManagerUnlimitedMemory {
    pub fn new() -> Self {
        Self {
            flush_log_f: ManuallyDrop::new(None),
            log_data: Mutex::new(Vec::new()),
            data: Vec::new(),
            recent_access: [PageId(0); 4],
            access_ptr: 0,
            pages: DEFAULT_DB_IO_SIZE,
            num_writes: 0,
            num_deletes: 0,
            mtx: Mutex::new(()),
            thread_id_: None,
            _padding: [0; 48],
        }
    }
}
