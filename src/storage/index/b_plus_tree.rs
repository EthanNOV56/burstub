//! B+ Tree implementation for BurstUB

use crate::common::config::PageId;

use super::b_plus_tree_node::{BPlusTreeNode, BPlusTreeInternalNode, BPlusTreeLeafNode};

/// B+ Tree index
pub struct BPlusTree<K: Ord + Clone, V: Clone> {
    /// Root node
    root: Option<BPlusTreeNode<K, V>>,
    /// Maximum degree (maximum number of children for internal nodes)
    max_degree: usize,
    /// Current tree size (number of key-value pairs)
    size: usize,
    /// Height of the tree
    height: usize,
}

impl<K: Ord + Clone, V: Clone> BPlusTree<K, V> {
    /// Create a new B+ Tree with given maximum degree
    pub fn new(max_degree: usize) -> Self {
        Self {
            root: None,
            max_degree,
            size: 0,
            height: 0,
        }
    }
    
    /// Get the size of the tree (number of key-value pairs)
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
    pub fn insert(&mut self, key: K, value: V) -> bool {
        if self.root.is_none() {
            // Create first leaf node as root
            let mut leaf = BPlusTreeLeafNode::new();
            leaf.keys.push(key);
            leaf.values.push(value);
            self.root = Some(BPlusTreeNode::Leaf(leaf));
            self.size = 1;
            self.height = 1;
            return true;
        }
        
        let mut root = self.root.take().unwrap();
        if let Some((split_key, new_child)) = root.insert(key, value, self.max_degree) {
            // Root was split, need to create new root
            let mut new_root = BPlusTreeInternalNode::new();
            
            // Add left child (old root) and right child (new child)
            new_root.keys.push(split_key);
            new_root.children.push(root);
            new_root.children.push(new_child);
            
            self.root = Some(BPlusTreeNode::Internal(new_root));
            self.height += 1;
        } else {
            self.root = Some(root);
        }
        
        self.size += 1;
        true
    }
    
    /// Find value for a key
    pub fn find(&self, key: &K) -> Option<&V> {
        self.root.as_ref().and_then(|root| root.find(key))
    }
    
    /// Remove a key-value pair
    pub fn remove(&mut self, key: &K) -> Option<V> {
        if self.root.is_none() {
            return None;
        }
        
        let mut root = self.root.take().unwrap();
        let (value, _) = root.remove(key, self.max_degree);
        
        // Check if root became empty
        match root {
            BPlusTreeNode::Internal(mut node) => {
                if node.children.len() == 1 {
                    // Root has only one child, make it the new root
                    self.root = Some(node.children.remove(0));
                    self.height -= 1;
                } else {
                    self.root = Some(BPlusTreeNode::Internal(node));
                }
            }
            BPlusTreeNode::Leaf(node) => {
                if node.keys.is_empty() {
                    self.root = None;
                    self.height = 0;
                } else {
                    self.root = Some(BPlusTreeNode::Leaf(node));
                }
            }
        }
        
        if value.is_some() {
            self.size -= 1;
        }
        
        value
    }
    
    /// Check if a key exists
    pub fn contains(&self, key: &K) -> bool {
        self.find(key).is_some()
    }
    
    /// Range query - get all values in a range [start, end]
    pub fn range(&self, start: &K, end: &K) -> Vec<&V> {
        let mut result = Vec::new();
        
        for (key, value) in self.iter() {
            if key > end {
                break;
            }
            if key >= start {
                result.push(value);
            }
        }
        
        result
    }
    
    /// Get all keys in sorted order
    pub fn keys(&self) -> Vec<&K> {
        self.iter().into_iter().map(|(k, _)| k).collect()
    }
    
    /// Get all values in key order
    pub fn values(&self) -> Vec<&V> {
        self.iter().into_iter().map(|(_, v)| v).collect()
    }
    
    /// Clear the tree
    pub fn clear(&mut self) {
        self.root = None;
        self.size = 0;
        self.height = 0;
    }
    
    /// Get iterator over all key-value pairs
    pub fn iter(&self) -> Vec<(&K, &V)> {
        let mut result = Vec::new();
        
        if let Some(root) = &self.root {
            self.collect_from_node(root, &mut result);
        }
        
        result
    }
    
    /// Recursively collect all key-value pairs from a node
    fn collect_from_node<'a>(&'a self, node: &'a BPlusTreeNode<K, V>, result: &mut Vec<(&'a K, &'a V)>) {
        match node {
            BPlusTreeNode::Internal(internal) => {
                for child in &internal.children {
                    self.collect_from_node(child, result);
                }
            }
            BPlusTreeNode::Leaf(leaf) => {
                for (key, value) in leaf.iter() {
                    result.push((key, value));
                }
            }
        }
    }
}

impl BPlusTree<i32, PageId> where PageId: Clone {
    /// Create a new B+ Tree with default parameters
    pub fn new_default() -> Self {
        Self::new(128)  // Default max degree
    }
}

impl<K: Ord + Clone, V: Clone> Default for BPlusTree<K, V> {
    fn default() -> Self {
        Self::new(128)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_b_plus_tree_basic() {
        let mut tree = BPlusTree::new(4);
        
        // Insert some values
        assert!(tree.insert(1, PageId(100)));
        assert!(tree.insert(2, PageId(200)));
        assert!(tree.insert(3, PageId(300)));
        
        // Check size
        assert_eq!(tree.size(), 3);
        assert!(!tree.is_empty());
        
        // Find values
        assert_eq!(tree.find(&1), Some(&PageId(100)));
        assert_eq!(tree.find(&2), Some(&PageId(200)));
        assert_eq!(tree.find(&3), Some(&PageId(300)));
        assert_eq!(tree.find(&4), None);
        
        // Check contains
        assert!(tree.contains(&1));
        assert!(!tree.contains(&4));
    }
    
    #[test]
    fn test_b_plus_tree_remove() {
        let mut tree = BPlusTree::new(4);
        
        // Insert values
        tree.insert(1, PageId(100));
        tree.insert(2, PageId(200));
        tree.insert(3, PageId(300));
        
        // Remove middle value
        assert_eq!(tree.remove(&2), Some(PageId(200)));
        assert_eq!(tree.size(), 2);
        
        // Remove non-existent value
        assert_eq!(tree.remove(&4), None);
        assert_eq!(tree.size(), 2);
        
        // Remove remaining values
        assert_eq!(tree.remove(&1), Some(PageId(100)));
        assert_eq!(tree.remove(&3), Some(PageId(300)));
        assert_eq!(tree.size(), 0);
        assert!(tree.is_empty());
    }
    
    #[test]
    fn test_b_plus_tree_range() {
        let mut tree = BPlusTree::new(4);
        
        // Insert values
        for i in 1..=10 {
            tree.insert(i, PageId(i as i32 * 100));
        }
        
        // Test range query
        let values = tree.range(&3, &7);
        assert_eq!(values.len(), 5);
    }
    
    #[test]
    fn test_b_plus_tree_node_split() {
        // Test that nodes split when they get too full
        let mut tree = BPlusTree::new(4);  // Small max degree to force splits
        
        // Insert enough values to cause splits
        for i in 1..=10 {
            tree.insert(i, PageId(i as i32));
        }
        
        // Tree should still work correctly
        assert_eq!(tree.size(), 10);
        
        for i in 1..=10 {
            assert_eq!(tree.find(&i), Some(&PageId(i as i32)));
        }
    }
}