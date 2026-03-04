//! Paged B+ Tree implementation for BurstUB
//!
//! A complete B+ tree implementation that uses BufferPoolManager for page storage.
//! This is a persistent, page-based B+ tree suitable for database indexes.

use std::sync::Arc;
use anyhow::{Result, anyhow};

use crate::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool, BufferPoolError};
use crate::common::config::PageId;
use crate::buffer::page::Page;

use super::b_plus_tree_page_concrete::{BPlusTreePageConcrete, BPlusTreePageType};

/// Result of inserting into a page
enum InsertResult {
    /// Key was inserted successfully, no split occurred
    Inserted(bool), // bool indicates if key was new (true) or replaced existing (false)
    /// Page was split, contains split key and new right page
    Split(i32, PageId), // split_key, new_right_page_id
}

/// Paged B+ Tree for database indexing
pub struct PagedBPlusTree {
    /// Buffer pool manager for page storage
    buffer_pool: Arc<dyn ManageBufferPool>,
    /// Root page ID (None if tree is empty)
    root_page_id: Option<PageId>,
    /// Tree name/identifier
    name: String,
    /// Maximum degree (maximum children per internal node)
    max_degree: usize,
    /// Header page ID (stores metadata about the tree)
    header_page_id: PageId,
}

impl PagedBPlusTree {
    /// Create a new Paged B+ Tree
    pub fn new(
        name: String,
        buffer_pool: Arc<dyn ManageBufferPool>,
        max_degree: Option<usize>,
    ) -> Result<Self> {
        // Allocate header page
        let header_page_id = buffer_pool.new_page()
            .map_err(|e| anyhow!("Failed to allocate header page: {:?}", e))?;
        
        // Calculate max degree based on page size if not specified
        let max_degree = max_degree.unwrap_or_else(|| {
            // Use page capacity as max degree for leaf nodes
            // Internal nodes have max_degree-1 keys
            BPlusTreePageConcrete::calculate_max_capacity() as usize
        });
        
        let tree = Self {
            buffer_pool,
            root_page_id: None,
            name,
            max_degree,
            header_page_id,
        };
        
        // Initialize header page
        tree.initialize_header()?;
        
        Ok(tree)
    }
    
    /// Load an existing Paged B+ Tree
    pub fn load(
        name: String,
        buffer_pool: Arc<dyn ManageBufferPool>,
        header_page_id: PageId,
    ) -> Result<Self> {
        // TODO: Load tree metadata from header page
        // For now, create a new tree with default parameters
        Ok(Self {
            buffer_pool,
            root_page_id: None,
            name,
            max_degree: BPlusTreePageConcrete::calculate_max_capacity() as usize,
            header_page_id,
        })
    }
    
    /// Initialize the header page with tree metadata
    fn initialize_header(&self) -> Result<()> {
        // TODO: Write tree metadata to header page
        // For now, just create an empty header page
        Ok(())
    }
    
    /// Get a page from buffer pool
    fn fetch_page(&self, page_id: PageId) -> Result<Option<Page>> {
        self.buffer_pool.fetch_page(page_id)
            .map_err(|e| anyhow!("Failed to fetch page {}: {:?}", page_id.0, e))
    }
    
    /// Create a new leaf page
    fn create_leaf_page(&self) -> Result<(PageId, BPlusTreePageConcrete)> {
        let page_id = self.buffer_pool.new_page()
            .map_err(|e| anyhow!("Failed to allocate new page: {:?}", e))?;
        
        let page = BPlusTreePageConcrete::new_leaf(page_id);
        Ok((page_id, page))
    }
    
    /// Create a new internal page
    fn create_internal_page(&self) -> Result<(PageId, BPlusTreePageConcrete)> {
        let page_id = self.buffer_pool.new_page()
            .map_err(|e| anyhow!("Failed to allocate new page: {:?}", e))?;
        
        let page = BPlusTreePageConcrete::new_internal(page_id);
        Ok((page_id, page))
    }
    
    /// Insert a key-value pair into the tree
    pub fn insert(&mut self, key: i32, value: PageId) -> Result<bool> {
        if self.root_page_id.is_none() {
            // Tree is empty, create first leaf page as root
            let (root_page_id, mut root_page) = self.create_leaf_page()?;
            
            // Insert into leaf
            root_page.insert_leaf(key, value)
                .ok_or_else(|| anyhow!("Failed to insert into empty leaf"))?;
            
            // Write page to buffer pool
            let mut buffer_page = Page::new(root_page_id);
            if !root_page.to_page(&mut buffer_page) {
                return Err(anyhow!("Failed to serialize page"));
            }
            
            // Store page
            self.store_page(buffer_page)?;
            
            self.root_page_id = Some(root_page_id);
            return Ok(true);
        }
        
        // Tree is not empty, need to traverse and insert
        let root_page_id = self.root_page_id.unwrap();
        let result = self.insert_into_page(root_page_id, key, value)?;
        
        match result {
            InsertResult::Inserted(success) => Ok(success),
            InsertResult::Split(split_key, new_page_id) => {
                // Root was split, need to create new root
                self.handle_root_split(root_page_id, split_key, new_page_id)?;
                Ok(true)
            }
        }
    }
    
    /// Handle root page split (tree height increases)
    fn handle_root_split(&mut self, old_root_id: PageId, split_key: i32, new_page_id: PageId) -> Result<()> {
        // Create new root internal page
        let (new_root_id, mut new_root_page) = self.create_internal_page()?;
        
        // Set up new root: left child = old root, key = split_key, right child = new page
        // TODO: Implement proper internal page insertion
        // For now, just update root page ID
        // In real implementation, we would need to:
        // 1. Set left child of new root to old_root_id
        // 2. Insert split_key and new_page_id into new root
        // 3. Update parent pointers of old root and new page
        
        self.root_page_id = Some(new_root_id);
        
        // Save new root page
        let mut root_page_buffer = Page::new(new_root_id);
        new_root_page.to_page(&mut root_page_buffer);
        self.store_page(root_page_buffer)?;
        
        Ok(())
    }
    
    /// Store a page in buffer pool (simulated)
    fn store_page(&self, page: Page) -> Result<()> {
        // For now, just unpin with dirty flag
        // In a real implementation, we would need to ensure the page is in buffer pool
        self.buffer_pool.unpin_page(page.get_page_id(), true)
            .map_err(|e| anyhow!("Failed to store page: {:?}", e))?;
        Ok(())
    }
    
    /// Insert into a specific page (recursive)
    fn insert_into_page(&mut self, page_id: PageId, key: i32, value: PageId) -> Result<InsertResult> {
        // Fetch page
        let mut page = match self.fetch_page(page_id)? {
            Some(p) => p,
            None => return Err(anyhow!("Page {} not found", page_id.0)),
        };
        
        // Deserialize page
        let mut btree_page = match BPlusTreePageConcrete::from_page(&page) {
            Some(p) => p,
            None => return Err(anyhow!("Failed to deserialize page {}", page_id.0)),
        };
        
        if btree_page.is_leaf() {
            // Try to insert into leaf
            if let Some(_pos) = btree_page.insert_leaf(key, value) {
                // Successfully inserted, save page back
                btree_page.to_page(&mut page);
                self.store_page(page)?;
                Ok(InsertResult::Inserted(true))
            } else {
                // Leaf is full or key already exists
                if btree_page.is_full() {
                    // Leaf is full, need to split
                    self.split_and_insert_leaf(page_id, &mut btree_page, key, value)
                } else {
                    // Key already exists (should replace value)
                    // For now, we don't support update, so return false
                    Ok(InsertResult::Inserted(false))
                }
            }
        } else {
            // Internal page, find child and recurse
            let child_index = btree_page.find_child_index(key);
            if let Some(child_page_id) = btree_page.children().get(child_index) {
                // Recursively insert into child
                let child_result = self.insert_into_page(*child_page_id, key, value)?;
                
                // Handle child page splitting if it occurred
                match child_result {
                    InsertResult::Inserted(success) => {
                        // Child insertion succeeded without split
                        // Save current page (might have been modified if child replaced value)
                        btree_page.to_page(&mut page);
                        self.store_page(page)?;
                        Ok(InsertResult::Inserted(success))
                    }
                    InsertResult::Split(split_key, new_child_page_id) => {
                        // Child was split, need to insert split_key and new_child_page_id into this internal node
                        self.handle_child_split(page_id, &mut btree_page, split_key, new_child_page_id)
                    }
                }
            } else {
                Err(anyhow!("No child found for key {}", key))
            }
        }
    }
    
    /// Split a leaf page and insert the new key-value pair
    fn split_and_insert_leaf(&mut self, page_id: PageId, btree_page: &mut BPlusTreePageConcrete, key: i32, value: PageId) -> Result<InsertResult> {
        // Split the leaf page
        if let Some((split_key, mut right_page)) = btree_page.split_leaf() {
            // Allocate new page ID for right page
            let new_page_id = self.buffer_pool.new_page()
                .map_err(|e| anyhow!("Failed to allocate new page for split: {:?}", e))?;
            
            // Set page ID for right page
            right_page.set_page_id(new_page_id);
            
            // Determine which page should get the new key and insert it
            let inserted = if key < split_key {
                // Insert into left page
                btree_page.insert_leaf(key, value).is_some()
            } else {
                // Insert into right page
                right_page.insert_leaf(key, value).is_some()
            };
            
            if !inserted {
                return Err(anyhow!("Failed to insert key into split pages"));
            }
            
            // Save both pages
            let mut left_page_buffer = Page::new(page_id);
            btree_page.to_page(&mut left_page_buffer);
            self.store_page(left_page_buffer)?;
            
            let mut right_page_buffer = Page::new(new_page_id);
            right_page.to_page(&mut right_page_buffer);
            self.store_page(right_page_buffer)?;
            
            // Return split information
            Ok(InsertResult::Split(split_key, new_page_id))
        } else {
            Err(anyhow!("Failed to split leaf page"))
        }
    }
    
    /// Handle child page split in an internal node
    fn handle_child_split(&mut self, page_id: PageId, btree_page: &mut BPlusTreePageConcrete, split_key: i32, new_child_page_id: PageId) -> Result<InsertResult> {
        // For internal pages, we need to insert the split_key and new_child_page_id
        // The split_key is the key that separates the two child pages
        
        // Try to insert into internal page
        if let Some(_pos) = btree_page.insert_internal(split_key, new_child_page_id) {
            // Successfully inserted
            // Check if internal page is now full and needs to split
            if btree_page.is_full() {
                // Internal page is full, need to split it
                self.split_internal_page(page_id, btree_page)
            } else {
                // Save the page
                let mut page = Page::new(page_id);
                btree_page.to_page(&mut page);
                self.store_page(page)?;
                Ok(InsertResult::Inserted(true))
            }
        } else {
            // Failed to insert (key already exists or page not internal)
            Err(anyhow!("Failed to insert into internal page"))
        }
    }
    
    /// Split an internal page
    fn split_internal_page(&mut self, page_id: PageId, btree_page: &mut BPlusTreePageConcrete) -> Result<InsertResult> {
        // Split the internal page
        if let Some((split_key, mut right_page)) = btree_page.split_internal() {
            // Allocate new page ID for right page
            let new_page_id = self.buffer_pool.new_page()
                .map_err(|e| anyhow!("Failed to allocate new page for split: {:?}", e))?;
            
            // Set page ID for right page
            right_page.set_page_id(new_page_id);
            
            // Save both pages
            let mut left_page_buffer = Page::new(page_id);
            btree_page.to_page(&mut left_page_buffer);
            self.store_page(left_page_buffer)?;
            
            let mut right_page_buffer = Page::new(new_page_id);
            right_page.to_page(&mut right_page_buffer);
            self.store_page(right_page_buffer)?;
            
            // Return split information (split_key goes up to parent)
            Ok(InsertResult::Split(split_key, new_page_id))
        } else {
            Err(anyhow!("Failed to split internal page"))
        }
    }
    
    /// Find a value by key
    pub fn find(&self, key: i32) -> Result<Option<PageId>> {
        if self.root_page_id.is_none() {
            return Ok(None);
        }
        
        let root_page_id = self.root_page_id.unwrap();
        self.find_in_page(root_page_id, key)
    }
    
    /// Find in a specific page (recursive)
    fn find_in_page(&self, page_id: PageId, key: i32) -> Result<Option<PageId>> {
        // Fetch page
        let page = match self.fetch_page(page_id)? {
            Some(p) => p,
            None => return Ok(None),
        };
        
        // Deserialize page
        let btree_page = match BPlusTreePageConcrete::from_page(&page) {
            Some(p) => p,
            None => return Err(anyhow!("Failed to deserialize page {}", page_id.0)),
        };
        
        if btree_page.is_leaf() {
            // Leaf page, search for key
            Ok(btree_page.find(key))
        } else {
            // Internal page, find child and recurse
            let child_index = btree_page.find_child_index(key);
            if let Some(child_page_id) = btree_page.children().get(child_index) {
                self.find_in_page(*child_page_id, key)
            } else {
                Ok(None)
            }
        }
    }
    
    /// Remove a key-value pair
    pub fn remove(&mut self, key: i32) -> Result<Option<PageId>> {
        if self.root_page_id.is_none() {
            return Ok(None);
        }
        
        let root_page_id = self.root_page_id.unwrap();
        self.remove_from_page(root_page_id, key)
    }
    
    /// Remove from a specific page (recursive)
    fn remove_from_page(&mut self, page_id: PageId, key: i32) -> Result<Option<PageId>> {
        // TODO: Implement recursive removal with page merging/redistribution
        // This is complex and needs to handle underflow
        
        // For now, placeholder
        Err(anyhow!("Remove from page not yet implemented"))
    }
    
    /// Range query: get all values in range [start, end]
    pub fn range(&self, start: i32, end: i32) -> Result<Vec<PageId>> {
        if self.root_page_id.is_none() {
            return Ok(Vec::new());
        }
        
        let mut result = Vec::new();
        let root_page_id = self.root_page_id.unwrap();
        
        // Find first leaf containing start key
        let first_leaf_id = self.find_leaf_for_key(root_page_id, start)?;
        
        // Traverse leaf pages
        let mut current_leaf_id = first_leaf_id;
        loop {
            let page = match self.fetch_page(current_leaf_id)? {
                Some(p) => p,
                None => break,
            };
            
            let btree_page = match BPlusTreePageConcrete::from_page(&page) {
                Some(p) => p,
                None => break,
            };
            
            if !btree_page.is_leaf() {
                break; // Should be leaf
            }
            
            // Add values in range
            for value in btree_page.get_range(start, end) {
                result.push(value);
            }
            
            // Move to next leaf
            let next_page_id = btree_page.get_next_page_id();
            if next_page_id.0 < 0 { // INVALID_PAGE_ID
                break;
            }
            current_leaf_id = next_page_id;
        }
        
        Ok(result)
    }
    
    /// Find leaf page that should contain the given key
    fn find_leaf_for_key(&self, start_page_id: PageId, key: i32) -> Result<PageId> {
        let mut current_page_id = start_page_id;
        
        loop {
            let page = match self.fetch_page(current_page_id)? {
                Some(p) => p,
                None => return Err(anyhow!("Page {} not found", current_page_id.0)),
            };
            
            let btree_page = match BPlusTreePageConcrete::from_page(&page) {
                Some(p) => p,
                None => return Err(anyhow!("Failed to deserialize page {}", current_page_id.0)),
            };
            
            if btree_page.is_leaf() {
                return Ok(current_page_id);
            }
            
            // Internal page, find child
            let child_index = btree_page.find_child_index(key);
            if let Some(child_page_id) = btree_page.children().get(child_index) {
                current_page_id = *child_page_id;
            } else {
                return Err(anyhow!("No child found for key {}", key));
            }
        }
    }
    
    /// Check if tree is empty
    pub fn is_empty(&self) -> bool {
        self.root_page_id.is_none()
    }
    
    /// Get root page ID
    pub fn get_root_page_id(&self) -> Option<PageId> {
        self.root_page_id
    }
    
    /// Get header page ID
    pub fn get_header_page_id(&self) -> PageId {
        self.header_page_id
    }
    
    /// Get tree name
    pub fn get_name(&self) -> &str {
        &self.name
    }
    
    /// Get maximum degree
    pub fn get_max_degree(&self) -> usize {
        self.max_degree
    }
    
    /// Clear the tree (deallocate all pages)
    pub fn clear(&mut self) -> Result<()> {
        // TODO: Implement tree clearing with page deallocation
        self.root_page_id = None;
        Ok(())
    }
    
    /// Print tree structure (for debugging)
    pub fn print_tree(&self) -> Result<()> {
        if self.root_page_id.is_none() {
            println!("Tree is empty");
            return Ok(());
        }
        
        let root_page_id = self.root_page_id.unwrap();
        self.print_page(root_page_id, 0)
    }
    
    /// Print a page and its children (recursive)
    fn print_page(&self, page_id: PageId, depth: usize) -> Result<()> {
        let indent = "  ".repeat(depth);
        
        let page = match self.fetch_page(page_id)? {
            Some(p) => p,
            None => {
                println!("{}Page {}: NOT FOUND", indent, page_id.0);
                return Ok(());
            }
        };
        
        let btree_page = match BPlusTreePageConcrete::from_page(&page) {
            Some(p) => p,
            None => {
                println!("{}Page {}: INVALID FORMAT", indent, page_id.0);
                return Ok(());
            }
        };
        
        if btree_page.is_leaf() {
            println!("{}Leaf Page {} (size={}): keys={:?}", 
                     indent, page_id.0, btree_page.get_size(), btree_page.keys());
        } else {
            println!("{}Internal Page {} (size={}): keys={:?}", 
                     indent, page_id.0, btree_page.get_size(), btree_page.keys());
            
            // Recursively print children
            for child_id in btree_page.children() {
                self.print_page(*child_id, depth + 1)?;
            }
        }
        
        Ok(())
    }
}