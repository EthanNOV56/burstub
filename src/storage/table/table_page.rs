//! Table page implementation for BurstUB
//! 
//! Slotted page format for tuple storage.
//! 
//! Format:
//! ---------------------------------------------------------
//! | HEADER | ... FREE SPACE ... | ... INSERTED TUPLES ... |
//! ---------------------------------------------------------
//!                               ^
//!                               free space pointer
//! 
//! Header format (size in bytes):
//! ----------------------------------------------------------------------------
//! | NextPageId (4) | NumTuples (2) | NumDeletedTuples (2) | FreeSpacePointer (2) |
//! ----------------------------------------------------------------------------
//! ----------------------------------------------------------------
//! | Tuple_1 offset+size (4) | Tuple_2 offset+size (4) | ... |
//! ----------------------------------------------------------------
//! 
//! Tuple format:
//! | meta | data |

use crate::common::config::PageId;
use crate::common::rid::RID;
use super::tuple::{Tuple, TupleMeta};

/// Table page header size in bytes
pub const TABLE_PAGE_HEADER_SIZE: usize = 16; // 4 + 2 + 2 + 2 + 6 bytes padding

/// Table page for storing tuples
pub struct TablePage {
    /// Page data buffer
    data: Vec<u8>,
    /// Page ID
    page_id: PageId,
    /// Next page ID in the linked list
    next_page_id: PageId,
    /// Number of tuples in this page
    num_tuples: u16,
    /// Number of deleted tuples in this page
    num_deleted_tuples: u16,
    /// Free space pointer (offset from start of page)
    free_space_pointer: u16,
}

impl TablePage {
    /// Create a new empty table page
    pub fn new(page_id: PageId, page_size: usize) -> Self {
        let mut data = vec![0u8; page_size];
        
        // Initialize header
        // next_page_id = INVALID_PAGE_ID (set to -1)
        data[0..4].copy_from_slice(&(-1i32).to_le_bytes());
        // num_tuples = 0
        data[4..6].copy_from_slice(&0u16.to_le_bytes());
        // num_deleted_tuples = 0
        data[6..8].copy_from_slice(&0u16.to_le_bytes());
        // free_space_pointer = page_size as u16
        let free_space_ptr = page_size as u16;
        data[8..10].copy_from_slice(&free_space_ptr.to_le_bytes());
        
        Self {
            data,
            page_id,
            next_page_id: PageId(-1),
            num_tuples: 0,
            num_deleted_tuples: 0,
            free_space_pointer: free_space_ptr as u16,
        }
    }
    
    /// Create table page from existing page data
    pub fn from_data(page_id: PageId, data: Vec<u8>) -> Self {
        let next_page_id = i32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let num_tuples = u16::from_le_bytes([data[4], data[5]]);
        let num_deleted_tuples = u16::from_le_bytes([data[6], data[7]]);
        let free_space_pointer = u16::from_le_bytes([data[8], data[9]]);
        
        Self {
            data,
            page_id,
            next_page_id: PageId(next_page_id),
            num_tuples,
            num_deleted_tuples,
            free_space_pointer,
        }
    }
    
    /// Get page data
    pub fn get_data(&self) -> &[u8] {
        &self.data
    }
    
    /// Get mutable page data
    pub fn get_data_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }
    
    /// Get page ID
    pub fn get_page_id(&self) -> PageId {
        self.page_id
    }
    
    /// Get next page ID
    pub fn get_next_page_id(&self) -> PageId {
        self.next_page_id
    }
    
    /// Set next page ID
    pub fn set_next_page_id(&mut self, next_page_id: PageId) {
        self.next_page_id = next_page_id;
        self.data[0..4].copy_from_slice(&(next_page_id.0).to_le_bytes());
    }
    
    /// Get number of tuples
    pub fn get_num_tuples(&self) -> u16 {
        self.num_tuples
    }
    
    /// Get number of deleted tuples
    pub fn get_num_deleted_tuples(&self) -> u16 {
        self.num_deleted_tuples
    }
    
    /// Get free space pointer
    pub fn get_free_space_pointer(&self) -> u16 {
        self.free_space_pointer
    }
    
    /// Get free space size
    pub fn get_free_space(&self) -> usize {
        let slot_array_end = TABLE_PAGE_HEADER_SIZE + (self.num_tuples as usize * 4);
        (self.free_space_pointer as usize) - slot_array_end
    }
    
    /// Get the offset for a new tuple of given size
    /// Returns None if tuple doesn't fit
    pub fn get_next_tuple_offset(&self, tuple_size: usize) -> Option<u16> {
        // Tuple needs: TupleMeta size + tuple_size for data
        let total_size = TupleMeta::size() + tuple_size;
        
        let slot_array_end = TABLE_PAGE_HEADER_SIZE + ((self.num_tuples as usize + 1) * 4);
        
        // Check if free_space_pointer is valid
        if (self.free_space_pointer as usize) <= slot_array_end {
            return None;
        }
        
        let available_space = (self.free_space_pointer as usize) - slot_array_end;
        
        if total_size <= available_space {
            Some((self.free_space_pointer as u16) - (total_size as u16))
        } else {
            None
        }
    }
    
    /// Insert a tuple into the page
    /// Returns slot ID if successful
    pub fn insert_tuple(&mut self, tuple: &Tuple) -> Option<u16> {
        let serialized = tuple.serialize();
        let tuple_size = serialized.len();
        let offset = self.get_next_tuple_offset(tuple_size)?;
        
        // Calculate slot index
        let slot_index = self.num_tuples;
        
        // Write serialized tuple (metadata + data)
        let start = offset as usize;
        self.data[start..start + tuple_size].copy_from_slice(&serialized);
        
        // Update slot array
        let slot_offset = TABLE_PAGE_HEADER_SIZE + (slot_index as usize * 4);
        let slot_value = ((offset as u32) << 16) | (tuple_size as u32);
        self.data[slot_offset..slot_offset + 4].copy_from_slice(&slot_value.to_le_bytes());
        
        // Update free space pointer
        self.free_space_pointer = offset;
        self.data[8..10].copy_from_slice(&offset.to_le_bytes());
        
        // Update tuple count
        self.num_tuples += 1;
        self.data[4..6].copy_from_slice(&self.num_tuples.to_le_bytes());
        
        Some(slot_index)
    }
    
    /// Get tuple at slot index
    pub fn get_tuple(&self, slot_index: u16) -> Option<Tuple> {
        if slot_index >= self.num_tuples {
            return None;
        }
        
        // Read slot entry
        let slot_offset = TABLE_PAGE_HEADER_SIZE + (slot_index as usize * 4);
        let slot_value = u32::from_le_bytes([
            self.data[slot_offset],
            self.data[slot_offset + 1],
            self.data[slot_offset + 2],
            self.data[slot_offset + 3],
        ]);
        
        let offset = ((slot_value >> 16) & 0xFFFF) as u16;
        let size = (slot_value & 0xFFFF) as usize;
        
        // Read serialized tuple
        let start = offset as usize;
        let serialized_data = &self.data[start..start + size];
        
        // Deserialize into Tuple
        let rid = RID::new(self.page_id, slot_index);
        Tuple::deserialize(rid, serialized_data)
    }
    
    /// Update tuple metadata at slot index
    pub fn update_tuple_meta(&mut self, slot_index: u16, meta: &TupleMeta) -> bool {
        if slot_index >= self.num_tuples {
            return false;
        }
        
        // Get offset from slot array
        let slot_offset = TABLE_PAGE_HEADER_SIZE + (slot_index as usize * 4);
        let slot_value = u32::from_le_bytes([
            self.data[slot_offset],
            self.data[slot_offset + 1],
            self.data[slot_offset + 2],
            self.data[slot_offset + 3],
        ]);
        
        let offset = ((slot_value >> 16) & 0xFFFF) as u16;
        
        // Update TupleMeta in the serialized data
        let start = offset as usize;
        // Write create_txn_id (8 bytes)
        self.data[start..start + 8].copy_from_slice(&meta.create_txn_id.to_le_bytes());
        // Write delete_txn_id (8 bytes)
        self.data[start + 8..start + 16].copy_from_slice(&meta.delete_txn_id.to_le_bytes());
        // Write is_deleted flag (1 byte)
        self.data[start + 16] = if meta.is_deleted { 1 } else { 0 };
        
        // If marking as deleted, update deleted count
        if meta.is_deleted {
            let was_deleted = {
                let old_is_deleted = self.data[start + 16];
                old_is_deleted == 0 // Was not deleted before
            };
            
            if was_deleted {
                self.num_deleted_tuples += 1;
                self.data[6..8].copy_from_slice(&self.num_deleted_tuples.to_le_bytes());
            }
        }
        
        true
    }
    
    /// Mark tuple as deleted
    pub fn mark_deleted(&mut self, slot_index: u16) -> bool {
        if slot_index >= self.num_tuples {
            return false;
        }
        
        // Get current metadata
        if let Some(tuple) = self.get_tuple(slot_index) {
            let mut meta = tuple.get_meta();
            if !meta.is_deleted {
                meta.is_deleted = true;
                self.update_tuple_meta(slot_index, &meta);
                return true;
            }
        }
        
        false
    }
    
    /// Get all non-deleted tuples
    pub fn get_all_tuples(&self) -> Vec<Tuple> {
        let mut result = Vec::new();
        
        for slot_index in 0..self.num_tuples {
            if let Some(tuple) = self.get_tuple(slot_index) {
                if !tuple.is_deleted() {
                    result.push(tuple);
                }
            }
        }
        
        result
    }
    
    /// Get all tuples including deleted ones (for MVCC visibility checking)
    pub fn get_all_tuples_including_deleted(&self) -> Vec<Tuple> {
        let mut result = Vec::new();
        
        for slot_index in 0..self.num_tuples {
            if let Some(tuple) = self.get_tuple(slot_index) {
                result.push(tuple);
            }
        }
        
        result
    }
    
    /// Compact the page (reclaim space from deleted tuples)
    pub fn compact(&mut self) -> usize {
        // For simplicity, we'll just return the number of deleted tuples
        // Real compaction would rearrange tuples and update slots
        let deleted = self.num_deleted_tuples as usize;
        self.num_deleted_tuples = 0;
        self.data[6..8].copy_from_slice(&0u16.to_le_bytes());
        deleted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::rid::RID;
    
    const PAGE_SIZE: usize = 4096;
    
    #[test]
    fn test_table_page_create() {
        let page = TablePage::new(PageId(1), PAGE_SIZE);
        
        assert_eq!(page.get_page_id(), PageId(1));
        assert_eq!(page.get_next_page_id(), PageId(-1));
        assert_eq!(page.get_num_tuples(), 0);
        assert_eq!(page.get_num_deleted_tuples(), 0);
        assert!(page.get_free_space() > 0);
    }
    
    #[test]
    fn test_table_page_insert() {
        let mut page = TablePage::new(PageId(1), PAGE_SIZE);
        
        let data = vec![1, 2, 3, 4, 5];
        let tuple = Tuple::new_without_rid(data.clone());
        
        let slot_id = page.insert_tuple(&tuple);
        assert!(slot_id.is_some());
        assert_eq!(slot_id.unwrap(), 0);
        assert_eq!(page.get_num_tuples(), 1);
        
        // Retrieve the tuple
        let retrieved = page.get_tuple(0);
        assert!(retrieved.is_some());
        let retrieved_tuple = retrieved.unwrap();
        assert_eq!(retrieved_tuple.get_data(), &data[..]);
        assert_eq!(retrieved_tuple.get_meta().ts, tuple.get_meta().ts);
        assert_eq!(retrieved_tuple.get_meta().is_deleted, tuple.get_meta().is_deleted);
    }
    
    #[test]
    fn test_table_page_multiple_tuples() {
        let mut page = TablePage::new(PageId(1), PAGE_SIZE);
        
        // Insert multiple tuples
        for i in 0..10 {
            let data = vec![i as u8; 100]; // 100 bytes each
            let meta = TupleMeta::new(i as i64);
            let tuple = Tuple::new(RID::invalid(), data, meta);
            
            let slot_id = page.insert_tuple(&tuple);
            assert_eq!(slot_id.unwrap(), i);
        }
        
        assert_eq!(page.get_num_tuples(), 10);
        
        // Verify all tuples
        for i in 0..10 {
            let tuple = page.get_tuple(i).unwrap();
            assert_eq!(tuple.get_meta().ts, i as i64);
            assert!(!tuple.is_deleted());
            assert_eq!(tuple.size(), 100);
            assert_eq!(tuple.get_data()[0], i as u8);
        }
    }
    
    #[test]
    fn test_table_page_mark_deleted() {
        let mut page = TablePage::new(PageId(1), PAGE_SIZE);
        
        let data = vec![1, 2, 3];
        let tuple = Tuple::new_without_rid(data);
        
        let slot_id = page.insert_tuple(&tuple).unwrap();
        assert_eq!(page.get_num_tuples(), 1);
        assert_eq!(page.get_num_deleted_tuples(), 0);
        
        // Mark as deleted
        assert!(page.mark_deleted(slot_id));
        assert_eq!(page.get_num_deleted_tuples(), 1);
        
        // Verify tuple is marked deleted
        let retrieved_tuple = page.get_tuple(slot_id).unwrap();
        assert!(retrieved_tuple.is_deleted());
        
        // Try to mark already deleted tuple
        assert!(!page.mark_deleted(slot_id)); // Returns false
    }
    
    #[test]
    fn test_table_page_update_meta() {
        let mut page = TablePage::new(PageId(1), PAGE_SIZE);
        
        let data = vec![1, 2, 3];
        let tuple = Tuple::new_without_rid(data);
        
        let slot_id = page.insert_tuple(&tuple).unwrap();
        
        // Update metadata
        let new_meta = TupleMeta::new_with_deletion(12345, 12345);
        assert!(page.update_tuple_meta(slot_id, &new_meta));
        
        // Verify update
        let retrieved_tuple = page.get_tuple(slot_id).unwrap();
        assert_eq!(retrieved_tuple.get_meta().ts, 12345);
        assert!(retrieved_tuple.is_deleted());
        assert_eq!(page.get_num_deleted_tuples(), 1);
    }
    
    #[test]
    fn test_table_page_get_all_tuples() {
        let mut page = TablePage::new(PageId(1), PAGE_SIZE);
        
        // Insert 5 tuples, mark 2 as deleted
        for i in 0..5 {
            let data = vec![i as u8; 50];
            let create_txn_id = i as i64;
            let meta = if i >= 3 {
                TupleMeta::new_with_deletion(create_txn_id, create_txn_id)
            } else {
                TupleMeta::new(create_txn_id)
            }; // Last 2 are deleted
            let tuple = Tuple::new(RID::invalid(), data, meta);
            page.insert_tuple(&tuple);
        }
        
        assert_eq!(page.get_num_tuples(), 5);
        assert_eq!(page.get_num_deleted_tuples(), 2);
        
        // Get all non-deleted tuples
        let tuples = page.get_all_tuples();
        assert_eq!(tuples.len(), 3); // 0, 1, 2 are not deleted
        
        for (i, tuple) in tuples.iter().enumerate() {
            assert_eq!(tuple.get_rid().get_page_id(), PageId(1));
            assert_eq!(tuple.get_rid().get_slot_id(), i as u16);
            assert_eq!(tuple.size(), 50);
            assert_eq!(tuple.get_data()[0], i as u8);
        }
    }
    
    #[test]
    fn test_table_page_compact() {
        let mut page = TablePage::new(PageId(1), PAGE_SIZE);
        
        // Insert and delete some tuples
        for i in 0..5 {
            let data = vec![i as u8; 100];
            let create_txn_id = i as i64;
            let meta = if i >= 2 {
                TupleMeta::new_with_deletion(create_txn_id, create_txn_id)
            } else {
                TupleMeta::new(create_txn_id)
            }; // Last 3 are deleted
            let tuple = Tuple::new(RID::invalid(), data, meta);
            page.insert_tuple(&tuple);
        }
        
        assert_eq!(page.get_num_deleted_tuples(), 3);
        
        // Compact
        let deleted_count = page.compact();
        assert_eq!(deleted_count, 3);
        assert_eq!(page.get_num_deleted_tuples(), 0);
        
        // Note: In a real implementation, compaction would also reclaim space
        // This is a simplified version
    }
}