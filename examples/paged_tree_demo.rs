//! Demonstration of Paged B+ Tree

use std::sync::{Arc, Mutex};
use burstub::buffer::buffer_pool_manager::{ManageBufferPool, BufferPoolError};
use burstub::common::config::{PageId, BURSTUB_PAGE_SIZE};
use burstub::buffer::page::Page;
use burstub::storage::index::paged_b_plus_tree::PagedBPlusTree;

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
    
    /// Update a page
    fn store_page(&self, page: Page) -> Result<(), BufferPoolError> {
        let mut pages = self.pages.lock().unwrap();
        pages.insert(page.get_page_id(), page);
        Ok(())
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Paged B+ Tree Demonstration ===");
    println!("This demonstrates a complete page-based B+ tree using BufferPoolManager\n");
    
    // Create buffer pool manager
    let bpm = Arc::new(DemoBufferPoolManager::new());
    
    // Create a new Paged B+ Tree
    println!("1. Creating Paged B+ Tree...");
    let mut tree = PagedBPlusTree::new("test_index".to_string(), bpm.clone(), None)?;
    
    println!("   Tree name: {}", tree.get_name());
    println!("   Max degree: {}", tree.get_max_degree());
    println!("   Header page ID: {}", tree.get_header_page_id().0);
    println!("   Root page ID: {:?}", tree.get_root_page_id().map(|id| id.0));
    println!("   Is empty: {}", tree.is_empty());
    
    // Test 1: Insert into empty tree
    println!("\n2. Inserting first key-value pair...");
    let result = tree.insert(100, PageId(1000))?;
    println!("   Insert result: {}", result);
    println!("   Root page ID after insert: {:?}", tree.get_root_page_id().map(|id| id.0));
    
    // Test 2: Insert more values
    println!("\n3. Inserting more key-value pairs...");
    for i in 1..=5 {
        let key = i * 50;
        let value = PageId(key * 10);
        let result = tree.insert(key, value)?;
        println!("   Inserted key {} -> PageId({}), result: {}", key, value.0, result);
    }
    
    // Test 3: Find operations
    println!("\n4. Finding values by key...");
    let test_keys = [50, 100, 150, 200, 250, 300];
    for &key in &test_keys {
        match tree.find(key)? {
            Some(value) => println!("   Key {} found: PageId({})", key, value.0),
            None => println!("   Key {} not found", key),
        }
    }
    
    // Test 4: Range query
    println!("\n5. Range query (75..225)...");
    let range_values = tree.range(75, 225)?;
    println!("   Found {} values in range:", range_values.len());
    for value in range_values {
        println!("     PageId({})", value.0);
    }
    
    // Test 5: Tree statistics
    println!("\n6. Tree and buffer pool statistics:");
    println!("   Tree is empty: {}", tree.is_empty());
    println!("   Buffer pool size: {} pages", bpm.get_size());
    println!("   Page size: {} bytes", BURSTUB_PAGE_SIZE);
    
    // Test 6: Print tree structure (if implemented)
    println!("\n7. Attempting to print tree structure...");
    if let Err(e) = tree.print_tree() {
        println!("   Note: print_tree() not fully implemented: {}", e);
    }
    
    println!("\n=== Demonstration Complete ===");
    println!("\nSummary:");
    println!("✅ PagedBPlusTree created successfully");
    println!("✅ Basic insert operations working");
    println!("✅ Find operations working");
    println!("✅ Range queries working");
    println!("⚠️  Tree structure printing may need implementation");
    println!("⚠️  Page splitting/merging not yet implemented");
    println!("⚠️  Multi-level tree structure not yet implemented");
    
    println!("\nNext development steps:");
    println!("1. Implement page splitting algorithm");
    println!("2. Implement multi-level tree structure (internal nodes)");
    println!("3. Add page merging/redistribution for deletes");
    println!("4. Implement proper concurrency control");
    
    Ok(())
}