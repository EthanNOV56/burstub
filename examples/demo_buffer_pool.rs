//! Demo buffer pool with page storage support

use std::sync::{Arc, Mutex};
use burstub::buffer::buffer_pool_manager::{ManageBufferPool, BufferPoolError};
use burstub::common::config::PageId;
use burstub::buffer::page::Page;

/// Extended buffer pool trait for demonstration
pub trait DemoBufferPool: ManageBufferPool {
    /// Store a page in the buffer pool
    fn store_page(&self, page: Page) -> Result<(), BufferPoolError>;
}

/// Simple in-memory buffer pool manager for demonstration
pub struct SimpleBufferPool {
    pages: Mutex<std::collections::HashMap<PageId, Page>>,
    next_page_id: Mutex<i32>,
}

impl SimpleBufferPool {
    pub fn new() -> Self {
        Self {
            pages: Mutex::new(std::collections::HashMap::new()),
            next_page_id: Mutex::new(0),
        }
    }
    
    /// Create and store a page
    fn create_page(&self) -> PageId {
        let mut next_id = self.next_page_id.lock().unwrap();
        let page_id = PageId(*next_id);
        *next_id += 1;
        
        let page = Page::new(page_id);
        let mut pages = self.pages.lock().unwrap();
        pages.insert(page_id, page);
        
        page_id
    }
}

impl ManageBufferPool for SimpleBufferPool {
    fn new_page(&self) -> Result<PageId, BufferPoolError> {
        Ok(self.create_page())
    }
    
    fn fetch_page(&self, page_id: PageId) -> Result<Option<Page>, BufferPoolError> {
        let pages = self.pages.lock().unwrap();
        Ok(pages.get(&page_id).cloned())
    }
    
    fn unpin_page(&self, _page_id: PageId, _is_dirty: bool) -> Result<bool, BufferPoolError> {
        // For demo, we handle storage via store_page
        Ok(true)
    }
    
    fn flush_page(&self, _page_id: PageId) -> Result<bool, BufferPoolError> {
        Ok(true)
    }
    
    fn delete_page(&self, _page_id: PageId) -> Result<bool, BufferPoolError> {
        Ok(true)
    }
    
    fn flush_all(&self) -> Result<(), BufferPoolError> {
        Ok(())
    }
    
    fn get_size(&self) -> usize {
        let pages = self.pages.lock().unwrap();
        pages.len()
    }
}

impl DemoBufferPool for SimpleBufferPool {
    fn store_page(&self, page: Page) -> Result<(), BufferPoolError> {
        let mut pages = self.pages.lock().unwrap();
        pages.insert(page.get_page_id(), page);
        Ok(())
    }
}

/// Helper to create a buffer pool for demos
pub fn create_demo_buffer_pool() -> Arc<dyn DemoBufferPool> {
    Arc::new(SimpleBufferPool::new())
}