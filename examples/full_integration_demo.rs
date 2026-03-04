//! Full integration demo: B+ Tree pages with BufferPoolManager

use std::sync::{Arc, Mutex};
use burstub::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool, BufferPoolError};
use burstub::common::config::{PageId, BURSTUB_PAGE_SIZE};
use burstub::buffer::page::Page;
use burstub::storage::index::b_plus_tree_page_concrete::BPlusTreePageConcrete;

/// Simple in-memory buffer pool manager for demonstration
struct DemoBufferPoolManager {
    pages: Mutex<std::collections::HashMap<PageId, Page>>,
    next_page_id: Mutex<i32>,
}

impl DemoBufferPoolManager {
    fn new() -> Self {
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
    
    /// Get a mutable page reference
    fn get_page_mut(&self, page_id: PageId) -> Option<Page> {
        let mut pages = self.pages.lock().unwrap();
        pages.get(&page_id).cloned()
    }
    
    /// Update a page
    fn update_page(&self, page: Page) {
        let mut pages = self.pages.lock().unwrap();
        pages.insert(page.get_page_id(), page);
    }
}

impl ManageBufferPool for DemoBufferPoolManager {
    fn new_page(&self) -> Result<PageId, BufferPoolError> {
        Ok(self.create_page())
    }
    
    fn fetch_page(&self, page_id: PageId) -> Result<Option<Page>, BufferPoolError> {
        let pages = self.pages.lock().unwrap();
        Ok(pages.get(&page_id).cloned())
    }
    
    fn unpin_page(&self, _page_id: PageId, _is_dirty: bool) -> Result<bool, BufferPoolError> {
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

fn main() {
    println!("=== Full B+ Tree Page Integration Demo ===");
    println!("Demonstrating: Page allocation -> Serialization -> Storage -> Retrieval -> Deserialization\n");
    
    // Create buffer pool manager
    let bpm = Arc::new(DemoBufferPoolManager::new());
    
    // Step 1: Create a B+ tree leaf page in memory
    println!("1. Creating B+ tree leaf page in memory...");
    let page_id = PageId(100);
    let mut leaf_page = BPlusTreePageConcrete::new_leaf(page_id);
    
    // Add some data
    println!("   Adding key-value pairs to leaf page:");
    for i in 1..=5 {
        let key = i * 10;
        let value = PageId(key * 100);
        leaf_page.insert_leaf(key, value).unwrap();
        println!("     Key {} -> PageId({})", key, value.0);
    }
    
    println!("   Page stats: size={}, max_capacity={}", 
             leaf_page.get_size(), leaf_page.get_max_size());
    
    // Step 2: Allocate a buffer pool page
    println!("\n2. Allocating buffer pool page...");
    let allocated_page_id = bpm.new_page().unwrap();
    println!("   Allocated page ID: {}", allocated_page_id.0);
    
    // Step 3: Serialize B+ tree page to buffer pool page
    println!("\n3. Serializing B+ tree page to buffer pool page...");
    
    // Fetch the page from buffer pool
    let mut buffer_page = bpm.fetch_page(allocated_page_id).unwrap().unwrap();
    
    // Update page ID to match our leaf page
    buffer_page.page_id = leaf_page.get_page_id();
    
    // Serialize leaf page data into buffer page
    let serialization_success = leaf_page.to_page(&mut buffer_page);
    println!("   Serialization successful: {}", serialization_success);
    
    // Store back to buffer pool
    bpm.update_page(buffer_page);
    
    // Step 4: Retrieve and deserialize
    println!("\n4. Retrieving and deserializing from buffer pool...");
    
    let retrieved_page = bpm.fetch_page(leaf_page.get_page_id()).unwrap().unwrap();
    let deserialized_page = BPlusTreePageConcrete::from_page(&retrieved_page);
    
    match deserialized_page {
        Some(page) => {
            println!("   Deserialization successful!");
            println!("   Page ID: {}", page.get_page_id().0);
            println!("   Page type: {}", if page.is_leaf() { "Leaf" } else { "Internal" });
            println!("   Size: {}", page.get_size());
            println!("   Keys: {:?}", page.keys());
            println!("   Values: {:?}", page.values().iter().map(|p| p.0).collect::<Vec<_>>());
            
            // Verify data integrity
            println!("\n5. Verifying data integrity...");
            let mut all_correct = true;
            for i in 1..=5 {
                let key = i * 10;
                let expected_value = PageId(key * 100);
                let retrieved_value = page.find(key);
                
                match retrieved_value {
                    Some(value) if value == expected_value => {
                        println!("   ✓ Key {}: PageId({}) [CORRECT]", key, value.0);
                    }
                    Some(value) => {
                        println!("   ✗ Key {}: PageId({}) [EXPECTED PageId({})]", key, value.0, expected_value.0);
                        all_correct = false;
                    }
                    None => {
                        println!("   ✗ Key {}: NOT FOUND [EXPECTED PageId({})]", key, expected_value.0);
                        all_correct = false;
                    }
                }
            }
            
            if all_correct {
                println!("\n   ✅ All data correctly preserved through serialization/deserialization!");
            } else {
                println!("\n   ❌ Data corruption detected!");
            }
            
            // Step 5: Demonstrate range query on deserialized page
            println!("\n6. Testing range query on deserialized page...");
            let range_values = page.get_range(25, 45);
            println!("   Range query 25..45 found {} values:", range_values.len());
            for value in range_values {
                println!("     PageId({})", value.0);
            }
        }
        None => {
            println!("   ❌ Deserialization failed!");
        }
    }
    
    // Step 6: Buffer pool statistics
    println!("\n7. Buffer pool statistics:");
    println!("   Total pages in buffer pool: {}", bpm.get_size());
    println!("   Page size: {} bytes", BURSTUB_PAGE_SIZE);
    
    println!("\n=== Integration Demo Complete ===");
    println!("\nKey concepts demonstrated:");
    println!("1. ✅ B+ tree page creation and manipulation");
    println!("2. ✅ Buffer pool page allocation");
    println!("3. ✅ Page serialization (in-memory -> buffer pool)");
    println!("4. ✅ Page deserialization (buffer pool -> in-memory)");
    println!("5. ✅ Data integrity verification");
    println!("6. ✅ Range query on deserialized data");
    println!("\nNext steps for production implementation:");
    println!("1. Implement page splitting/merging algorithms");
    println!("2. Add concurrency control (locking)");
    println!("3. Implement proper disk I/O with real BufferPoolManager");
    println!("4. Build complete PagedBPlusTree with multi-level structure");
}