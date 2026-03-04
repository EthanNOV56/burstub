//! Page structure for BurstUB buffer pool

use crate::common::config::{PageId, BURSTUB_PAGE_SIZE};

/// Represents a page in the database
#[derive(Debug, Clone)]
pub struct Page {
    /// Unique page identifier
    pub page_id: PageId,
    /// Pin count - number of users using this page
    pub pin_count: usize,
    /// Whether the page has been modified
    is_dirty: bool,
    /// The actual page data (4096 bytes)
    data: [u8; BURSTUB_PAGE_SIZE as usize],
}

impl Page {
    /// Create a new empty page
    pub fn new(page_id: PageId) -> Self {
        Self {
            page_id,
            pin_count: 0,
            is_dirty: false,
            data: [0; BURSTUB_PAGE_SIZE as usize],
        }
    }

    /// Get page ID
    pub fn get_page_id(&self) -> PageId {
        self.page_id
    }

    /// Get pin count
    pub fn get_pin_count(&self) -> usize {
        self.pin_count
    }

    /// Increment pin count
    pub fn pin(&mut self) {
        self.pin_count += 1;
    }

    /// Decrement pin count
    pub fn unpin(&mut self) {
        if self.pin_count > 0 {
            self.pin_count -= 1;
        }
    }

    /// Check if page is dirty
    pub fn is_dirty(&self) -> bool {
        self.is_dirty
    }

    /// Mark page as dirty
    pub fn mark_dirty(&mut self) {
        self.is_dirty = true;
    }

    /// Get mutable data reference
    pub fn get_data_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }

    /// Get immutable data reference
    pub fn get_data(&self) -> &[u8] {
        &self.data
    }

    /// Get a pointer to the data for FFI
    pub fn get_data_ptr(&self) -> *const u8 {
        self.data.as_ptr()
    }

    /// Get a mutable pointer to the data for FFI
    pub fn get_data_mut_ptr(&mut self) -> *mut u8 {
        self.data.as_mut_ptr()
    }

    /// Reset the page data
    pub fn reset(&mut self) {
        self.data = [0; BURSTUB_PAGE_SIZE as usize];
        self.is_dirty = false;
    }
}

impl Default for Page {
    fn default() -> Self {
        Self::new(PageId(0))
    }
}
