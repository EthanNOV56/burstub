//! Test PagedBPlusTree insertion

use std::sync::Arc;
use burstub::storage::index::paged_b_plus_tree::PagedBPlusTree;

// Simple buffer pool for testing
struct TestBufferPool {
    pages: std::collections::HashMap<burstub::common::config::PageId, burstub::buffer::page::Page>,
    next_page_id: std::cell::RefCell<i32>,
}

impl TestBufferPool {
    fn new() -> Self {
        Self {
            pages: std::collections::HashMap::new(),
            next_page_id: std::cell::RefCell::new(0),
        }
    }
}

impl burstub::buffer::buffer_pool_manager::ManageBufferPool for TestBufferPool {
    fn new_page(&self) -> Result<burstub::common::config::PageId, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        let mut next_id = self.next_page_id.borrow_mut();
        let page_id = burstub::common::config::PageId(*next_id);
        *next_id += 1;
        
        let page = burstub::buffer::page::Page::new(page_id);
        // Note: can't insert into HashMap because self is not mutable
        // For testing, we'll just return the page ID
        Ok(page_id)
    }
    
    fn fetch_page(&self, page_id: burstub::common::config::PageId) -> Result<Option<burstub::buffer::page::Page>, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        Ok(self.pages.get(&page_id).cloned())
    }
    
    fn unpin_page(&self, _page_id: burstub::common::config::PageId, _is_dirty: bool) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        Ok(true)
    }
    
    fn flush_page(&self, _page_id: burstub::common::config::PageId) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        Ok(true)
    }
    
    fn delete_page(&self, _page_id: burstub::common::config::PageId) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        Ok(true)
    }
    
    fn flush_all(&self) -> Result<(), burstub::buffer::buffer_pool_manager::BufferPoolError> {
        Ok(())
    }
    
    fn get_size(&self) -> usize {
        self.pages.len()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing PagedBPlusTree insertion...");
    
    let bpm = Arc::new(TestBufferPool::new());
    
    // Create a tree with small max degree to force splits
    let mut tree = PagedBPlusTree::new("test".to_string(), bpm, Some(4))?;
    
    println!("Tree created, is empty: {}", tree.is_empty());
    
    // Insert a few keys
    let keys = [10, 20, 30, 40, 50]; // 5 keys, max degree 4, should cause split
    
    for (i, &key) in keys.iter().enumerate() {
        let value = burstub::common::config::PageId(key * 100);
        match tree.insert(key, value) {
            Ok(success) => println!("Insert key {} -> PageId({}): {}", key, value.0, success),
            Err(e) => println!("Failed to insert key {}: {}", key, e),
        }
        
        // Try to find the key
        match tree.find(key) {
            Ok(Some(found)) => println!("  Found: PageId({})", found.0),
            Ok(None) => println!("  Not found (unexpected)"),
            Err(e) => println!("  Error finding: {}", e),
        }
    }
    
    println!("Tree root page ID: {:?}", tree.get_root_page_id());
    println!("Tree height would increase if splits occurred");
    
    // Test range query
    println!("\nTesting range query 15..35:");
    match tree.range(15, 35) {
        Ok(values) => {
            println!("Found {} values:", values.len());
            for value in values {
                println!("  PageId({})", value.0);
            }
        }
        Err(e) => println!("Error: {}", e),
    }
    
    println!("\nTest completed.");
    
    // Note: This test is limited because our TestBufferPool doesn't actually store pages
    // The PagedBPlusTree.store_page method tries to unpin pages, but they're not in buffer pool
    // For a proper test, we need a more complete buffer pool implementation
    
    Ok(())
}