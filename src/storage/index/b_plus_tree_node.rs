//! B+ Tree for BurstUB
//! 
//! A B+ tree implementation for index storage.

use std::cmp::Ordering;
use std::collections::VecDeque;

/// B+ Tree node trait
pub trait BPlusTreeNode<K: Ord, V> {
    fn is_leaf(&self) -> bool;
    fn size(&self) -> usize;
}

/// Internal node in B+ Tree
pub struct BPlusTreeInternalNode<K: Ord, V> {
    /// Keys (size = n-1)
    keys: Vec<K>,
    /// Children (size = n)
    children: Vec<Box<dyn BPlusTreeNode<K, V>>>,
    /// Is this node a leaf?
    is_leaf: bool,
}

impl<K: Ord, V> BPlusTreeInternalNode<K, V> {
    pub fn new() -> Self {
        Self {
            keys: Vec::new(),
            children: Vec::new(),
            is_leaf: false,
        }
    }

    pub fn is_leaf(&self) -> bool {
        self.is_leaf
    }

    pub fn size(&self) -> usize {
        self.keys.len()
    }

    /// Find the child index for a given key
    pub fn find_child_index(&self, key: &K) -> usize {
        for (i, k) in self.keys.iter().enumerate() {
            if key < k {
                return i;
            }
        }
        self.keys.len()
    }
}

impl<K: Ord, V> Default for BPlusTreeInternalNode<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// Leaf node in B+ Tree
pub struct BPlusTreeLeafNode<K: Ord, V> {
    /// Keys
    keys: Vec<K>,
    /// Values
    values: Vec<V>,
    /// Next leaf node (for range queries)
    next: Option<Box<BPlusTreeLeafNode<K, V>>>,
    /// Previous leaf node
    prev: Option<Box<BPlusTreeLeafNode<K, V>>>,
}

impl<K: Ord, V> BPlusTreeLeafNode<K, V> {
    pub fn new() -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
            next: None,
            prev: None,
        }
    }

    pub fn is_leaf(&self) -> bool {
        true
    }

    pub fn size(&self) -> usize {
        self.keys.len()
    }

    /// Insert a key-value pair (maintaining sorted order)
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        for (i, k) in self.keys.iter().enumerate() {
            match key.cmp(k) {
                Ordering::Equal => {
                    // Key exists, replace value
                    return Some(std::mem::replace(&mut self.values[i], value));
                }
                Ordering::Less => {
                    // Insert before this position
                    self.keys.insert(i, key);
                    self.values.insert(i, value);
                    return None;
                }
                Ordering::Greater => continue,
            }
        }
        // Insert at end
        self.keys.push(key);
        self.values.push(value);
        None
    }

    /// Find value for a key
    pub fn find(&self, key: &K) -> Option<&V> {
        for (i, k) in self.keys.iter().enumerate() {
            if k == key {
                return Some(&self.values[i]);
            }
        }
        None
    }

    /// Remove a key and return its value
    pub fn remove(&mut self, key: &K) -> Option<V> {
        for (i, k) in self.keys.iter().enumerate() {
            if k == key {
                self.keys.remove(i);
                return Some(self.values.remove(i));
            }
        }
        None
    }

    pub fn next(&self) -> Option<&Box<BPlusTreeLeafNode<K, V>>> {
        self.next.as_ref()
    }

    pub fn set_next(&mut self, next: Option<Box<BPlusTreeLeafNode<K, V>>>) {
        self.next = next;
    }
}

impl<K: Ord, V> Default for BPlusTreeLeafNode<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
