use crate::common::config::{PageId, INVALID_PAGE_ID};

/// Record ID - identifies a tuple within a table
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RID {
    /// Page containing the tuple
    page_id: PageId,
    /// Slot number within the page
    slot_id: u16,
}

impl RID {
    /// Create a new RID
    pub fn new(page_id: PageId, slot_id: u16) -> Self {
        Self { page_id, slot_id }
    }
    
    /// Get page ID
    pub fn get_page_id(&self) -> PageId {
        self.page_id
    }
    
    /// Get slot ID
    pub fn get_slot_id(&self) -> u16 {
        self.slot_id
    }
    
    /// Check if RID is invalid
    pub fn is_invalid(&self) -> bool {
        self.page_id.0 == INVALID_PAGE_ID as i32
    }
    
    /// Create an invalid RID
    pub fn invalid() -> Self {
        Self {
            page_id: PageId(INVALID_PAGE_ID as i32),
            slot_id: 0,
        }
    }
    
    /// Set page ID
    pub fn set_page_id(&mut self, page_id: PageId) {
        self.page_id = page_id;
    }
    
    /// Set slot ID
    pub fn set_slot_id(&mut self, slot_id: u16) {
        self.slot_id = slot_id;
    }
}

impl Default for RID {
    fn default() -> Self {
        Self::invalid()
    }
}
