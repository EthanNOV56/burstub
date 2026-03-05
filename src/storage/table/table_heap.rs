//! Table heap implementation for BurstUB
//! 
//! TableHeap represents a physical table on disk as a doubly-linked list of pages.

use std::sync::{Arc, Mutex};

use crate::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool};
use crate::common::config::{PageId, INVALID_PAGE_ID};
use crate::common::rid::RID;

use super::tuple::{Tuple, TupleMeta};
use super::table_page::TablePage;

/// Table heap for storing tuples across multiple pages
pub struct TableHeap {
    /// Buffer pool manager
    bpm: Arc<dyn ManageBufferPool>,
    /// First page ID in the linked list
    first_page_id: PageId,
    /// Last page ID in the linked list (for efficient appends)
    last_page_id: PageId,
    /// Page size (bytes)
    page_size: usize,
}

impl TableHeap {
    /// Create a new table heap
    pub fn new(bpm: Arc<dyn ManageBufferPool>, page_size: usize) -> Result<Self, String> {
        // Allocate first page
        let first_page_id = bpm.new_page()
            .map_err(|e| format!("Failed to allocate first page: {:?}", e))?;
        
        // Fetch the page to initialize it
        let mut page = bpm.fetch_page(first_page_id)
            .map_err(|e| format!("Failed to fetch first page: {:?}", e))?
            .ok_or_else(|| "First page not found after allocation".to_string())?;
        
        // Initialize the first page as a table page
        let mut table_page = TablePage::new(first_page_id, page_size);
        let table_page_data = table_page.get_data();
        
        // Copy table page data to buffer pool page
        let buffer_data = page.get_data_mut();
        println!("[DEBUG TableHeap::new] table_page_data len = {}, buffer_data len = {}", 
                 table_page_data.len(), buffer_data.len());
        println!("[DEBUG TableHeap::new] First 16 bytes of table_page_data: {:?}", 
                 &table_page_data[0..16.min(table_page_data.len())]);
        if table_page_data.len() <= buffer_data.len() {
            buffer_data[..table_page_data.len()].copy_from_slice(table_page_data);
            println!("[DEBUG TableHeap::new] After copy, first 16 bytes of buffer_data: {:?}", 
                     &buffer_data[0..16.min(buffer_data.len())]);
            
            // Update the page in buffer pool with modified data
            bpm.update_page(first_page_id, page)
                .map_err(|e| format!("Failed to update page: {:?}", e))?;
        } else {
            return Err("Page data too large for buffer".to_string());
        }
        
        // Mark as dirty and unpin
        bpm.unpin_page(first_page_id, true)
            .map_err(|e| format!("Failed to unpin first page: {:?}", e))?;
        
        Ok(Self {
            bpm,
            first_page_id,
            last_page_id: first_page_id,
            page_size,
        })
    }
    
    /// Open an existing table heap
    pub fn open(bpm: Arc<dyn ManageBufferPool>, first_page_id: PageId, page_size: usize) -> Self {
        // For now, we need to find the last page by traversing
        // This is inefficient but works for initial implementation
        let last_page_id = Self::find_last_page_id(&bpm, first_page_id, page_size);
        
        Self {
            bpm,
            first_page_id,
            last_page_id,
            page_size,
        }
    }
    
    /// Find the last page ID by traversing the linked list
    fn find_last_page_id(bpm: &Arc<dyn ManageBufferPool>, first_page_id: PageId, page_size: usize) -> PageId {
        let mut current_page_id = first_page_id;
        
        loop {
            // Fetch the page
            if let Ok(Some(page)) = bpm.fetch_page(current_page_id) {
                let data = page.get_data().to_vec();
                let table_page = TablePage::from_data(current_page_id, data);
                let next_page_id = table_page.get_next_page_id();
                
                if next_page_id.0 == INVALID_PAGE_ID as i32 {
                    return current_page_id;
                }
                
                current_page_id = next_page_id;
            } else {
                // If we can't fetch the page, return current as last
                return current_page_id;
            }
        }
    }
    
    /// Insert a tuple into the table
    /// Returns RID if successful
    pub fn insert_tuple(&mut self, tuple: &mut Tuple) -> Result<RID, String> {
        let mut current_page_id = self.last_page_id;
        let mut slot_id = None;
        
        // Try to insert into the last page
        if let Some((page_id, s_id)) = self.try_insert_into_page(current_page_id, tuple) {
            slot_id = Some(s_id);
            // Update last page if we created a new one
            if page_id != current_page_id {
                self.last_page_id = page_id;
            }
        } else {
            // Last page is full, create new page
            let new_page_id = self.bpm.new_page()
                .map_err(|e| format!("Failed to allocate new page: {:?}", e))?;
            
            // Update previous last page's next pointer
            self.update_next_page_id(current_page_id, new_page_id)?;
            
            // Create new table page
            let mut new_page = TablePage::new(new_page_id, self.page_size);
            
            // Insert tuple into new page
            slot_id = new_page.insert_tuple(tuple);
            if slot_id.is_none() {
                return Err("Tuple too large for empty page".to_string());
            }
            
            // Write new page
            let mut page_buffer = crate::buffer::page::Page::new(new_page_id);
            let page_data = new_page.get_data();
            let buffer_data = page_buffer.get_data_mut();
            if page_data.len() <= buffer_data.len() {
                buffer_data[..page_data.len()].copy_from_slice(page_data);
            } else {
                return Err("Page data too large for buffer".to_string());
            }
            
            // Update the page in buffer pool with modified data
            self.bpm.update_page(new_page_id, page_buffer)
                .map_err(|e| format!("Failed to update new page: {:?}", e))?;
            
            // Mark as dirty and unpin
            self.bpm.unpin_page(new_page_id, true)
                .map_err(|e| format!("Failed to unpin new page: {:?}", e))?;
            
            self.last_page_id = new_page_id;
        }
        
        if let Some(s_id) = slot_id {
            let rid = RID::new(self.last_page_id, s_id);
            tuple.set_rid(rid);
            Ok(rid)
        } else {
            Err("Failed to insert tuple".to_string())
        }
    }
    
    /// Insert a tuple with transaction ID for MVCC
    /// 
    /// # Arguments
    /// * `tuple` - Tuple to insert (will have its metadata updated)
    /// * `txn_id` - Transaction ID that creates this tuple
    /// 
    /// # Returns
    /// * `RID` - Record ID if successful
    pub fn insert_tuple_with_txn(&mut self, tuple: &mut Tuple, txn_id: i64) -> Result<RID, String> {
        // Set tuple metadata for MVCC
        let mut meta = tuple.get_meta();
        meta.create_txn_id = txn_id;
        meta.delete_txn_id = TupleMeta::INFINITE_TXN_ID;
        meta.is_deleted = false;
        tuple.set_meta(meta);
        
        // Use existing insertion logic
        self.insert_tuple(tuple)
    }
    
    /// Try to insert a tuple into a specific page
    /// Returns (page_id, slot_id) if successful, or None if page is full
    fn try_insert_into_page(&self, page_id: PageId, tuple: &Tuple) -> Option<(PageId, u16)> {
        // Fetch the page
        let page = self.bpm.fetch_page(page_id).ok()??;
        let data = page.get_data().to_vec();
        let mut table_page = TablePage::from_data(page_id, data);
        
        // Try to insert
        if let Some(slot_id) = table_page.insert_tuple(tuple) {
            // Write back the page
            let mut page_buffer = crate::buffer::page::Page::new(page_id);
            let page_data = table_page.get_data();
            let buffer_data = page_buffer.get_data_mut();
            if page_data.len() <= buffer_data.len() {
                buffer_data[..page_data.len()].copy_from_slice(page_data);
            } else {
                // Should not happen, but handle gracefully
                return None;
            }
            
            // Update the page in buffer pool with modified data
            let _ = self.bpm.update_page(page_id, page_buffer);
            
            // Mark as dirty and unpin
            let _ = self.bpm.unpin_page(page_id, true);
            
            Some((page_id, slot_id))
        } else {
            None
        }
    }
    
    /// Update a page's next page ID
    fn update_next_page_id(&self, page_id: PageId, next_page_id: PageId) -> Result<(), String> {
        // Fetch the page
        let page = self.bpm.fetch_page(page_id)
            .map_err(|e| format!("Failed to fetch page {}: {:?}", page_id.0, e))?
            .ok_or_else(|| format!("Page {} not found", page_id.0))?;
        
        let data = page.get_data().to_vec();
        let mut table_page = TablePage::from_data(page_id, data);
        
        // Update next page ID
        table_page.set_next_page_id(next_page_id);
        
        // Write back the page
        let mut page_buffer = crate::buffer::page::Page::new(page_id);
        let page_data = table_page.get_data();
        let buffer_data = page_buffer.get_data_mut();
        if page_data.len() <= buffer_data.len() {
            buffer_data[..page_data.len()].copy_from_slice(page_data);
        } else {
            return Err("Page data too large for buffer".to_string());
        }
        
        // Update the page in buffer pool with modified data
        self.bpm.update_page(page_id, page_buffer)
            .map_err(|e| format!("Failed to update page {}: {:?}", page_id.0, e))?;
        
        // Mark as dirty and unpin
        self.bpm.unpin_page(page_id, true)
            .map_err(|e| format!("Failed to unpin page {}: {:?}", page_id.0, e))?;
        
        Ok(())
    }
    
    /// Get a tuple by RID
    pub fn get_tuple(&self, rid: RID) -> Result<Option<Tuple>, String> {
        let page_id = rid.get_page_id();
        let slot_id = rid.get_slot_id();
        
        // Fetch the page
        let page = match self.bpm.fetch_page(page_id) {
            Ok(Some(p)) => p,
            Ok(None) => return Ok(None),
            Err(e) => return Err(format!("Failed to fetch page {}: {:?}", page_id.0, e)),
        };
        
        let data = page.get_data().to_vec();
        let table_page = TablePage::from_data(page_id, data);
        
        // Get tuple
        let tuple = table_page.get_tuple(slot_id);
        
        // Unpin the page (not dirty since we only read)
        let _ = self.bpm.unpin_page(page_id, false);
        
        Ok(tuple)
    }
    
    /// Update tuple metadata
    pub fn update_tuple_meta(&self, rid: RID, meta: &crate::storage::table::tuple::TupleMeta) -> Result<bool, String> {
        let page_id = rid.get_page_id();
        let slot_id = rid.get_slot_id();
        
        // Fetch the page
        let page = self.bpm.fetch_page(page_id)
            .map_err(|e| format!("Failed to fetch page {}: {:?}", page_id.0, e))?
            .ok_or_else(|| format!("Page {} not found", page_id.0))?;
        
        let data = page.get_data().to_vec();
        let mut table_page = TablePage::from_data(page_id, data);
        
        // Update metadata
        let success = table_page.update_tuple_meta(slot_id, meta);
        
        if success {
            // Write back the page using update_page
            let mut page_buffer = crate::buffer::page::Page::new(page_id);
            let page_data = table_page.get_data();
            let buffer_data = page_buffer.get_data_mut();
            if page_data.len() <= buffer_data.len() {
                buffer_data[..page_data.len()].copy_from_slice(page_data);
            } else {
                return Ok(false);
            }
            
            // Update the page in buffer pool
            self.bpm.update_page(page_id, page_buffer)
                .map_err(|e| format!("Failed to update page {}: {:?}", page_id.0, e))?;
            
            // Unpin the page (marked as dirty by update_page)
            self.bpm.unpin_page(page_id, true)
                .map_err(|e| format!("Failed to unpin page {}: {:?}", page_id.0, e))?;
        } else {
            // Unpin without marking dirty
            let _ = self.bpm.unpin_page(page_id, false);
        }
        
        Ok(success)
    }
    
    /// Mark tuple as deleted
    pub fn mark_tuple_deleted(&self, rid: RID) -> Result<bool, String> {
        let page_id = rid.get_page_id();
        let slot_id = rid.get_slot_id();
        
        // Fetch the page
        let page = self.bpm.fetch_page(page_id)
            .map_err(|e| format!("Failed to fetch page {}: {:?}", page_id.0, e))?
            .ok_or_else(|| format!("Page {} not found", page_id.0))?;
        
        let data = page.get_data().to_vec();
        let mut table_page = TablePage::from_data(page_id, data);
        
        // Mark as deleted
        let success = table_page.mark_deleted(slot_id);
        
        if success {
            // Write back the page using update_page
            let mut page_buffer = crate::buffer::page::Page::new(page_id);
            let page_data = table_page.get_data();
            let buffer_data = page_buffer.get_data_mut();
            if page_data.len() <= buffer_data.len() {
                buffer_data[..page_data.len()].copy_from_slice(page_data);
            } else {
                return Ok(false);
            }
            
            // Update the page in buffer pool
            self.bpm.update_page(page_id, page_buffer)
                .map_err(|e| format!("Failed to update page {}: {:?}", page_id.0, e))?;
            
            // Unpin the page (marked as dirty by update_page)
            self.bpm.unpin_page(page_id, true)
                .map_err(|e| format!("Failed to unpin page {}: {:?}", page_id.0, e))?;
        } else {
            // Unpin without marking dirty
            let _ = self.bpm.unpin_page(page_id, false);
        }
        
        Ok(success)
    }
    
    /// Mark tuple as deleted with transaction ID for MVCC
    /// 
    /// # Arguments
    /// * `rid` - Record ID of tuple to delete
    /// * `txn_id` - Transaction ID that deletes this tuple
    /// 
    /// # Returns
    /// * `bool` - True if successfully marked as deleted
    pub fn mark_tuple_deleted_with_txn(&self, rid: RID, txn_id: i64) -> Result<bool, String> {
        let page_id = rid.get_page_id();
        let slot_id = rid.get_slot_id();
        
        // Fetch the page
        let page = self.bpm.fetch_page(page_id)
            .map_err(|e| format!("Failed to fetch page {}: {:?}", page_id.0, e))?
            .ok_or_else(|| format!("Page {} not found", page_id.0))?;
        
        let data = page.get_data().to_vec();
        let mut table_page = TablePage::from_data(page_id, data);
        
        // Get current tuple to check metadata
        if let Some(tuple) = table_page.get_tuple(slot_id) {
            let mut meta = tuple.get_meta();
            
            // Only mark if not already deleted
            if !meta.is_deleted {
                meta.mark_deleted(txn_id);
                
                // Update tuple metadata in page
                if table_page.update_tuple_meta(slot_id, &meta) {
                    // Write back the page using update_page
                    let mut page_buffer = crate::buffer::page::Page::new(page_id);
                    let page_data = table_page.get_data();
                    let buffer_data = page_buffer.get_data_mut();
                    if page_data.len() <= buffer_data.len() {
                        buffer_data[..page_data.len()].copy_from_slice(page_data);
                    } else {
                        return Ok(false);
                    }
                    
                    // Update the page in buffer pool
                    self.bpm.update_page(page_id, page_buffer)
                        .map_err(|e| format!("Failed to update page {}: {:?}", page_id.0, e))?;
                    
                    // Unpin the page (marked as dirty by update_page)
                    self.bpm.unpin_page(page_id, true)
                        .map_err(|e| format!("Failed to unpin page {}: {:?}", page_id.0, e))?;
                    
                    return Ok(true);
                }
            }
        }
        
        // Unpin without marking dirty if no change
        let _ = self.bpm.unpin_page(page_id, false);
        Ok(false)
    }
    
    /// Get all tuples in the table (scan) - returns all non-deleted tuples
    pub fn scan(&self) -> Result<Vec<Tuple>, String> {
        let mut result = Vec::new();
        let mut current_page_id = self.first_page_id;
        let mut iteration = 0;
        
        println!("[DEBUG] Scan starting from page_id: {}", current_page_id.0);
        
        while current_page_id.0 != INVALID_PAGE_ID as i32 {
            iteration += 1;
            println!("[DEBUG] Scan iteration {}, page_id: {}", iteration, current_page_id.0);
            
            if iteration > 20 {
                println!("[DEBUG] Too many iterations, breaking to avoid infinite loop");
                return Err("Scan infinite loop detected".to_string());
            }
            
            // Fetch the page
            let page = match self.bpm.fetch_page(current_page_id) {
                Ok(Some(p)) => {
                    println!("[DEBUG] Successfully fetched page {}", current_page_id.0);
                    p
                }
                Ok(None) => {
                    println!("[DEBUG] Page {} not found, stopping", current_page_id.0);
                    break; // Page not found, stop scanning
                }
                Err(e) => return Err(format!("Failed to fetch page {}: {:?}", current_page_id.0, e)),
            };
            
            let data = page.get_data().to_vec();
            println!("[DEBUG] Page {} data first 16 bytes: {:?}", 
                current_page_id.0, &data[0..16.min(data.len())]);
            let table_page = TablePage::from_data(current_page_id, data);
            
            println!("[DEBUG] Page {}: next_page_id = {}, num_tuples = {}", 
                current_page_id.0, table_page.get_next_page_id().0, table_page.get_num_tuples());
            
            // Get all non-deleted tuples from this page
            let page_tuples = table_page.get_all_tuples();
            println!("[DEBUG] Found {} tuples on page", page_tuples.len());
            result.extend(page_tuples);
            
            // Get next page ID before unpinning current page
            let next_page_id = table_page.get_next_page_id();
            println!("[DEBUG] Next page ID: {}", next_page_id.0);
            
            // Unpin the current page (not dirty since we only read)
            let _ = self.bpm.unpin_page(current_page_id, false);
            
            // Move to next page
            current_page_id = next_page_id;
        }
        
        println!("[DEBUG] Scan completed, found {} tuples total", result.len());
        Ok(result)
    }
    
    /// Get all tuples including deleted ones (for internal MVCC use)
    fn scan_all_tuples_including_deleted(&self) -> Result<Vec<Tuple>, String> {
        let mut result = Vec::new();
        let mut current_page_id = self.first_page_id;
        let mut iteration = 0;
        
        while current_page_id.0 != INVALID_PAGE_ID as i32 {
            iteration += 1;
            
            if iteration > 20 {
                return Err("Scan infinite loop detected".to_string());
            }
            
            // Fetch the page
            let page = match self.bpm.fetch_page(current_page_id) {
                Ok(Some(p)) => p,
                Ok(None) => break, // Page not found, stop scanning
                Err(e) => return Err(format!("Failed to fetch page {}: {:?}", current_page_id.0, e)),
            };
            
            let data = page.get_data().to_vec();
            let table_page = TablePage::from_data(current_page_id, data);
            
            // Get all tuples including deleted ones
            let page_tuples = table_page.get_all_tuples_including_deleted();
            result.extend(page_tuples);
            
            // Get next page ID before unpinning current page
            let next_page_id = table_page.get_next_page_id();
            
            // Unpin the current page (not dirty since we only read)
            let _ = self.bpm.unpin_page(current_page_id, false);
            
            // Move to next page
            current_page_id = next_page_id;
        }
        
        Ok(result)
    }
    
    /// Get all tuples visible to a transaction (MVCC-aware scan)
    /// 
    /// # Arguments
    /// * `txn_id` - Current transaction ID
    /// * `snapshot` - List of active transaction IDs when this transaction started
    /// 
    /// # Returns
    /// * `Vec<Tuple>` - Tuples visible to the transaction according to snapshot isolation rules
    pub fn scan_with_txn(&self, txn_id: i64, snapshot: &[i64]) -> Result<Vec<Tuple>, String> {
        let all_tuples = self.scan_all_tuples_including_deleted()?;
        let visible_tuples = all_tuples
            .into_iter()
            .filter(|tuple| tuple.get_meta().is_visible_to(txn_id, snapshot))
            .collect();
        Ok(visible_tuples)
    }
    
    /// Get first page ID
    pub fn get_first_page_id(&self) -> PageId {
        self.first_page_id
    }
    
    /// Get last page ID
    pub fn get_last_page_id(&self) -> PageId {
        self.last_page_id
    }
    
    /// Get page size
    pub fn get_page_size(&self) -> usize {
        self.page_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    
    // Mock buffer pool for testing
    struct TestBufferPool {
        pages: Mutex<std::collections::HashMap<PageId, Vec<u8>>>,
        next_page_id: Mutex<i32>,
    }
    
    impl TestBufferPool {
        fn new() -> Self {
            Self {
                pages: Mutex::new(std::collections::HashMap::new()),
                next_page_id: Mutex::new(0),
            }
        }
    }
    
    impl ManageBufferPool for TestBufferPool {
        fn new_page(&self) -> Result<PageId, crate::buffer::buffer_pool_manager::BufferPoolError> {
            let mut next_id = self.next_page_id.lock().unwrap();
            let page_id = PageId(*next_id);
            *next_id += 1;
            
            // Initialize with empty data
            self.pages.lock().unwrap().insert(page_id, vec![0; 4096]);
            
            Ok(page_id)
        }
        
        fn fetch_page(&self, page_id: PageId) -> Result<Option<crate::buffer::page::Page>, crate::buffer::buffer_pool_manager::BufferPoolError> {
            let pages = self.pages.lock().unwrap();
            if let Some(data) = pages.get(&page_id) {
                let mut page = crate::buffer::page::Page::new(page_id);
                page.set_data(data);
                Ok(Some(page))
            } else {
                Ok(None)
            }
        }
        
        fn unpin_page(&self, _page_id: PageId, _is_dirty: bool) -> Result<bool, crate::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(true)
        }
        
        fn flush_page(&self, _page_id: PageId) -> Result<bool, crate::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(true)
        }
        
        fn delete_page(&self, _page_id: PageId) -> Result<bool, crate::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(true)
        }
        
        fn flush_all(&self) -> Result<(), crate::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(())
        }
        
        fn get_size(&self) -> usize {
            self.pages.lock().unwrap().len()
        }
    }
    
    const PAGE_SIZE: usize = 4096;
    
    #[test]
    fn test_table_heap_create() {
        let bpm = Arc::new(TestBufferPool::new());
        let heap = TableHeap::new(bpm, PAGE_SIZE);
        
        assert!(heap.is_ok());
        let heap = heap.unwrap();
        
        assert_ne!(heap.get_first_page_id().0, INVALID_PAGE_ID);
        assert_eq!(heap.get_first_page_id(), heap.get_last_page_id());
        assert_eq!(heap.get_page_size(), PAGE_SIZE);
    }
    
    #[test]
    fn test_table_heap_insert() {
        let bpm = Arc::new(TestBufferPool::new());
        let mut heap = TableHeap::new(bpm, PAGE_SIZE).unwrap();
        
        let mut tuple = Tuple::new_without_rid(vec![1, 2, 3, 4, 5]);
        let result = heap.insert_tuple(&mut tuple);
        
        assert!(result.is_ok());
        let rid = result.unwrap();
        
        assert!(!rid.is_invalid());
        assert_eq!(rid.get_page_id(), heap.get_first_page_id());
        assert_eq!(tuple.get_rid(), rid);
    }
    
    #[test]
    fn test_table_heap_get_tuple() {
        let bpm = Arc::new(TestBufferPool::new());
        let mut heap = TableHeap::new(bpm, PAGE_SIZE).unwrap();
        
        let original_data = vec![10, 20, 30, 40, 50];
        let mut tuple = Tuple::new_without_rid(original_data.clone());
        
        let rid = heap.insert_tuple(&mut tuple).unwrap();
        
        // Retrieve the tuple
        let result = heap.get_tuple(rid);
        assert!(result.is_ok());
        let retrieved = result.unwrap();
        
        assert!(retrieved.is_some());
        let retrieved_tuple = retrieved.unwrap();
        
        assert_eq!(retrieved_tuple.get_rid(), rid);
        assert_eq!(retrieved_tuple.get_data(), &original_data[..]);
    }
    
    #[test]
    fn test_table_heap_scan() {
        let bpm = Arc::new(TestBufferPool::new());
        let mut heap = TableHeap::new(bpm, PAGE_SIZE).unwrap();
        
        // Insert multiple tuples
        let mut tuples_data = Vec::new();
        for i in 0..10 {
            let data = vec![i as u8; 100];
            tuples_data.push(data.clone());
            
            let mut tuple = Tuple::new_without_rid(data);
            heap.insert_tuple(&mut tuple).unwrap();
        }
        
        // Scan all tuples
        let result = heap.scan();
        assert!(result.is_ok());
        let scanned_tuples = result.unwrap();
        
        assert_eq!(scanned_tuples.len(), 10);
        
        // Verify all tuples were retrieved
        for (i, tuple) in scanned_tuples.iter().enumerate() {
            assert!(!tuple.get_rid().is_invalid());
            assert_eq!(tuple.size(), 100);
            assert_eq!(tuple.get_data()[0], i as u8);
        }
    }
    
    #[test]
    fn test_table_heap_mark_deleted() {
        let bpm = Arc::new(TestBufferPool::new());
        let mut heap = TableHeap::new(bpm, PAGE_SIZE).unwrap();
        
        let mut tuple = Tuple::new_without_rid(vec![1, 2, 3]);
        let rid = heap.insert_tuple(&mut tuple).unwrap();
        
        // Mark as deleted
        let result = heap.mark_tuple_deleted(rid);
        assert!(result.is_ok());
        assert!(result.unwrap());
        
        // Try to get the tuple (should still exist but marked deleted)
        let retrieved = heap.get_tuple(rid).unwrap();
        assert!(retrieved.is_some());
        let retrieved_tuple = retrieved.unwrap();
        assert!(retrieved_tuple.is_deleted());
        
        // Scan should not return deleted tuples
        let scanned = heap.scan().unwrap();
        assert_eq!(scanned.len(), 0);
    }
    
    #[test]
    fn test_table_heap_multiple_pages() {
        let bpm = Arc::new(TestBufferPool::new());
        let mut heap = TableHeap::new(bpm, 512).unwrap(); // Small page size
        
        // Insert enough tuples to force multiple pages
        let mut rids = Vec::new();
        for i in 0..50 {
            let data = vec![i as u8; 200]; // Large tuples
            let mut tuple = Tuple::new_without_rid(data);
            let rid = heap.insert_tuple(&mut tuple).unwrap();
            rids.push(rid);
        }
        
        // Verify all tuples can be retrieved
        for (i, &rid) in rids.iter().enumerate() {
            let tuple = heap.get_tuple(rid).unwrap().unwrap();
            assert_eq!(tuple.get_data()[0], i as u8);
        }
        
        // Scan should return all tuples
        let scanned = heap.scan().unwrap();
        assert_eq!(scanned.len(), 50);
    }
}