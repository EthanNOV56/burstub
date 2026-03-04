//! B+ Tree implementation

use crate::common::config::PageId;

use super::b_plus_tree_node::{BPlusTreeLeafNode, BPlusTreeNode};

/// B+ Tree index
pub struct BPlusTree {
    /// Root node (could be internal or leaf)
    root: Option<Box<dyn BPlusTreeNode<i32, PageId>>>,
    /// Maximum degree (keys per node)
    max_degree: usize,
    /// Current tree size (number of key-value pairs)
    size: usize,
    /// Height of the tree
    height: usize,
}

impl BPlusTree {
    /// Create a new B+ Tree
    pub fn new(max_degree: usize) -> Self {
        Self {
            root: None,
            max_degree,
            size: 0,
            height: 0,
        }
    }

    /// Get the size of the tree
    pub fn size(&self) -> usize {
        self.size
    }

    /// Check if the tree is empty
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// Get the height of the tree
    pub fn height(&self) -> usize {
        self.height
    }

    /// Insert a key-value pair
    pub fn insert(&mut self, key: i32, value: PageId) -> bool {
        if self.root.is_none() {
            // Create first leaf node as root
            // For now, just track size
            self.size += 1;
            return true;
        }

        // TODO: Full B+ Tree insertion with split
        self.size += 1;
        true
    }

    /// Find value for a key
    pub fn find(&self, key: i32) -> Option<PageId> {
        if let Some(ref _root) = self.root {
            // TODO: Traverse tree to find key
            // For now, return None
        }
        None
    }

    /// Remove a key-value pair
    pub fn remove(&mut self, key: i32) -> bool {
        if self.root.is_none() {
            return false;
        }

        // TODO: Full B+ Tree deletion
        self.size = self.size.saturating_sub(1);
        true
    }

    /// Check if a key exists
    pub fn contains(&self, key: i32) -> bool {
        self.find(key).is_some()
    }

    /// Range query - get all values in a range
    pub fn range(&self, start: i32, end: i32) -> Vec<PageId> {
        // TODO: Implement range scan
        Vec::new()
    }

    /// Get all keys
    pub fn keys(&self) -> Vec<i32> {
        // TODO: Implement key iteration
        Vec::new()
    }
}

impl Default for BPlusTree {
    fn default() -> Self {
        Self::new(128)  // Default max degree
    }
}
