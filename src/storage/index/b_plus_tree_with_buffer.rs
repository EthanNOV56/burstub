//! B+ Tree with Buffer Pool Manager integration
//!
//! This module provides a B+ tree that integrates with BufferPoolManager
//! for page allocation and management.

use std::sync::Arc;

use crate::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool};
use crate::common::config::PageId;

use super::b_plus_tree::BPlusTree;

/// B+ Tree that integrates with BufferPoolManager
///
/// This wraps the memory-based B+ tree and adds integration with
/// BufferPoolManager for page allocation and future persistence.
pub struct BPlusTreeWithBuffer {
    /// Memory-based B+ tree (stores PageId -> PageId mappings for now)
    memory_tree: BPlusTree<i32, PageId>,
    /// Buffer pool manager for page allocation
    buffer_pool: Arc<dyn ManageBufferPool>,
    /// Root page ID of the index itself (metadata page)
    index_root_page_id: Option<PageId>,
}

impl BPlusTreeWithBuffer {
    /// Create a new B+ tree with buffer pool integration
    pub fn new(buffer_pool: Arc<dyn ManageBufferPool>) -> Self {
        Self {
            memory_tree: BPlusTree::new_default(),
            buffer_pool,
            index_root_page_id: None,
        }
    }
    
    /// Create from existing index root page
    pub fn from_existing(
        buffer_pool: Arc<dyn ManageBufferPool>,
        index_root_page_id: PageId,
    ) -> Self {
        // TODO: Load tree state from the index root page
        Self {
            memory_tree: BPlusTree::new_default(),
            buffer_pool,
            index_root_page_id: Some(index_root_page_id),
        }
    }
    
    /// Insert a key-page mapping
    pub fn insert(&mut self, key: i32, page_id: PageId) -> bool {
        // Insert into memory tree
        let result = self.memory_tree.insert(key, page_id);
        
        // TODO: Persist changes to buffer pool
        // 1. Allocate/update index pages as needed
        // 2. Write dirty pages to buffer pool
        
        // For now, just return the memory tree result
        result
    }
    
    /// Find a page by key
    pub fn find(&self, key: &i32) -> Option<PageId> {
        self.memory_tree.find(key).cloned()
    }
    
    /// Remove a key-page mapping
    pub fn remove(&mut self, key: &i32) -> Option<PageId> {
        let result = self.memory_tree.remove(key);
        
        // TODO: Persist removal to buffer pool
        // 1. Update index pages
        // 2. Possibly deallocate pages
        
        result
    }
    
    /// Get all keys in the index
    pub fn keys(&self) -> Vec<&i32> {
        self.memory_tree.keys()
    }
    
    /// Get all page IDs in the index
    pub fn values(&self) -> Vec<&PageId> {
        self.memory_tree.values()
    }
    
    /// Range query
    pub fn range(&self, start: &i32, end: &i32) -> Vec<&PageId> {
        self.memory_tree.range(start, end)
    }
    
    /// Check if key exists
    pub fn contains(&self, key: &i32) -> bool {
        self.memory_tree.contains(key)
    }
    
    /// Get tree size
    pub fn size(&self) -> usize {
        self.memory_tree.size()
    }
    
    /// Check if tree is empty
    pub fn is_empty(&self) -> bool {
        self.memory_tree.is_empty()
    }
    
    /// Clear the tree
    pub fn clear(&mut self) {
        self.memory_tree.clear();
        
        // TODO: Deallocate all index pages from buffer pool
    }
    
    /// Get index root page ID
    pub fn get_index_root_page_id(&self) -> Option<PageId> {
        self.index_root_page_id
    }
    
    /// Persist tree state to buffer pool
    pub fn persist(&mut self) -> bool {
        // TODO: Implement persistence
        // 1. Serialize tree structure to pages
        // 2. Write pages to buffer pool
        // 3. Update index root page ID
        
        // For now, just return success
        true
    }
    
    /// Load tree state from buffer pool
    pub fn load(&mut self) -> bool {
        // TODO: Implement loading
        // 1. Read index root page
        // 2. Deserialize tree structure
        // 3. Rebuild memory tree
        
        // For now, just return success
        true
    }
}

/// Demonstration of B+ tree integration with BufferPoolManager
pub fn demonstrate_integration(buffer_pool: Arc<dyn ManageBufferPool>) {
    println!("=== Demonstrating B+ Tree with Buffer Pool Integration ===");
    
    let mut tree = BPlusTreeWithBuffer::new(buffer_pool);
    
    // Test basic operations
    println!("\n1. Inserting test data...");
    for i in 1..=5 {
        let page_id = PageId(i * 100);
        tree.insert(i, page_id);
        println!("   Inserted key {} -> PageId({})", i, page_id.0);
    }
    
    println!("\n2. Querying data...");
    for i in 1..=5 {
        if let Some(page_id) = tree.find(&i) {
            println!("   Key {} found: PageId({})", i, page_id.0);
        }
    }
    
    println!("\n3. Range query (2..4)...");
    let pages = tree.range(&2, &4);
    for page in pages {
        println!("   PageId({})", page.0);
    }
    
    println!("\n4. Tree statistics:");
    println!("   Size: {}", tree.size());
    println!("   Is empty: {}", tree.is_empty());
    
    println!("\n=== Integration Demo Complete ===");
}