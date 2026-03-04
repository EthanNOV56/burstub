//! Example demonstrating B+ tree integration with BufferPoolManager

use std::sync::Arc;

use burstub::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool, BufferPoolError};
use burstub::common::config::{PageId, FrameId, BURSTUB_PAGE_SIZE};
use burstub::buffer::page::Page;
use burstub::storage::index::b_plus_tree_with_buffer::BPlusTreeWithBuffer;

/// Simple mock buffer pool manager for demonstration
struct MockBufferPoolManager {
    pages: std::sync::Mutex<std::collections::HashMap<PageId, Page>>,
    next_page_id: std::sync::Mutex<i32>,
}

impl MockBufferPoolManager {
    fn new() -> Self {
        Self {
            pages: std::sync::Mutex::new(std::collections::HashMap::new()),
            next_page_id: std::sync::Mutex::new(0),
        }
    }
}

impl ManageBufferPool for MockBufferPoolManager {
    fn new_page(&self) -> Result<PageId, BufferPoolError> {
        // Simple implementation: just return a new page ID
        let mut next_id = self.next_page_id.lock().unwrap();
        let page_id = PageId(*next_id);
        *next_id += 1;
        
        // Create and store a new page
        let mut pages = self.pages.lock().unwrap();
        pages.insert(page_id, Page::new(page_id));
        
        Ok(page_id)
    }
    
    fn fetch_page(&self, page_id: PageId) -> Result<Option<Page>, BufferPoolError> {
        // Return page if it exists
        let pages = self.pages.lock().unwrap();
        Ok(pages.get(&page_id).cloned())
    }
    
    fn unpin_page(&self, page_id: PageId, is_dirty: bool) -> Result<bool, BufferPoolError> {
        // Simple implementation
        Ok(true)
    }
    
    fn flush_page(&self, page_id: PageId) -> Result<bool, BufferPoolError> {
        // Simple implementation
        Ok(true)
    }
    
    fn delete_page(&self, page_id: PageId) -> Result<bool, BufferPoolError> {
        // Simple implementation
        Ok(true)
    }
    
    fn flush_all(&self) -> Result<(), BufferPoolError> {
        // Simple implementation
        Ok(())
    }
    
    fn get_size(&self) -> usize {
        let pages = self.pages.lock().unwrap();
        pages.len()
    }
}

fn main() {
    println!("=== Demonstrating B+ Tree Integration with Buffer Pool ===");
    
    // Create a mock buffer pool manager
    let mock_bpm = MockBufferPoolManager::new();
    let bpm_arc = Arc::new(mock_bpm);
    
    // Create a B+ tree with buffer pool integration
    let mut tree = BPlusTreeWithBuffer::new(bpm_arc.clone());
    
    // Test 1: Basic insert and find
    println!("\n1. Inserting key-page mappings...");
    for i in 1..=10 {
        let page_id = PageId(i * 100);
        tree.insert(i, page_id);
        println!("   Key {} -> PageId({})", i, page_id.0);
    }
    
    println!("\n2. Finding pages by key...");
    for i in 1..=10 {
        if let Some(page_id) = tree.find(&i) {
            println!("   Key {} found: PageId({})", i, page_id.0);
        } else {
            println!("   Key {} NOT FOUND", i);
        }
    }
    
    // Test 2: Range query
    println!("\n3. Range query (3..7)...");
    let pages = tree.range(&3, &7);
    println!("   Found {} pages in range:", pages.len());
    for page in pages {
        println!("     PageId({})", page.0);
    }
    
    // Test 3: Remove operation
    println!("\n4. Remove key 5...");
    let removed = tree.remove(&5);
    if let Some(page_id) = removed {
        println!("   Removed: PageId({})", page_id.0);
    }
    
    println!("   Key 5 still exists? {}", tree.contains(&5));
    
    // Test 4: Tree statistics
    println!("\n5. Tree statistics:");
    println!("   Size: {}", tree.size());
    println!("   Is empty: {}", tree.is_empty());
    println!("   All keys: {:?}", tree.keys());
    
    // Test 5: Buffer pool statistics
    println!("\n6. Buffer pool statistics:");
    println!("   Buffer pool size: {}", bpm_arc.get_size());
    
    println!("\n=== Demonstration Complete ===");
    println!("\nNote: This uses a mock BufferPoolManager.");
    println!("In a real implementation, the B+ tree would:");
    println!("1. Allocate pages for index nodes via buffer pool");
    println!("2. Store node data in buffer pool pages");
    println!("3. Use buffer pool for persistence and caching");
}