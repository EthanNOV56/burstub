//! Hash Index implementation for BurstUB
//! 
//! A simple in-memory hash index using std::collections::HashMap.
//! This provides O(1) average case lookup time but doesn't support range queries.

use std::collections::{HashMap, HashSet};
use crate::common::config::PageId;

/// Hash index for key-value pairs
pub struct HashIndex<K, V> {
    /// Underlying hash map
    map: HashMap<K, HashSet<V>>,
    /// Number of key-value pairs
    size: usize,
}

impl<K, V> HashIndex<K, V> 
where
    K: Eq + std::hash::Hash + Clone,
    V: Eq + std::hash::Hash + Clone,
{
    /// Create a new empty hash index
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            size: 0,
        }
    }
    
    /// Get the number of key-value pairs in the index
    pub fn size(&self) -> usize {
        self.size
    }
    
    /// Check if the index is empty
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    
    /// Insert a key-value pair
    /// Returns true if the key-value pair was new (not already present)
    pub fn insert(&mut self, key: K, value: V) -> bool {
        let values = self.map.entry(key).or_insert_with(HashSet::new);
        if values.insert(value) {
            self.size += 1;
            true
        } else {
            false
        }
    }
    
    /// Find all values associated with a key
    pub fn find(&self, key: &K) -> Option<Vec<V>> {
        self.map.get(key).map(|values| values.iter().cloned().collect())
    }
    
    /// Check if a key-value pair exists
    pub fn contains(&self, key: &K, value: &V) -> bool {
        self.map.get(key).map_or(false, |values| values.contains(value))
    }
    
    /// Remove a specific key-value pair
    /// Returns true if the pair was found and removed
    pub fn remove(&mut self, key: &K, value: &V) -> bool {
        let mut removed = false;
        if let Some(values) = self.map.get_mut(key) {
            if values.remove(value) {
                self.size -= 1;
                removed = true;
                // Clean up empty key entries
                if values.is_empty() {
                    self.map.remove(key);
                }
            }
        }
        removed
    }
    
    /// Remove all values associated with a key
    /// Returns the number of values removed
    pub fn remove_key(&mut self, key: &K) -> usize {
        if let Some(values) = self.map.remove(key) {
            let count = values.len();
            self.size -= count;
            count
        } else {
            0
        }
    }
    
    /// Get all keys in the index
    pub fn keys(&self) -> Vec<K> {
        self.map.keys().cloned().collect()
    }
    
    /// Get all key-value pairs (for debugging/testing)
    pub fn entries(&self) -> Vec<(K, V)> {
        let mut result = Vec::with_capacity(self.size);
        for (key, values) in &self.map {
            for value in values {
                result.push((key.clone(), value.clone()));
            }
        }
        result
    }
    
    /// Clear the index
    pub fn clear(&mut self) {
        self.map.clear();
        self.size = 0;
    }
    
    /// Get iterator over key-value pairs
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.map.iter()
            .flat_map(|(k, vs)| vs.iter().map(move |v| (k, v)))
    }
}

impl<K, V> Default for HashIndex<K, V> 
where
    K: Eq + std::hash::Hash + Clone,
    V: Eq + std::hash::Hash + Clone,
{
    fn default() -> Self {
        Self::new()
    }
}

/// Hash index specialized for i32 keys and PageId values
/// This matches the B+ tree specialization for burstub
pub type HashIndexPage = HashIndex<i32, PageId>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::config::PageId;
    
    #[test]
    fn test_hash_index_basic() {
        let mut index = HashIndex::new();
        assert!(index.is_empty());
        
        // Test insert
        assert!(index.insert(1, PageId(100)));
        assert_eq!(index.size(), 1);
        assert!(!index.is_empty());
        
        // Test duplicate insert
        assert!(!index.insert(1, PageId(100))); // Already exists
        assert_eq!(index.size(), 1);
        
        // Test find
        let values = index.find(&1).unwrap();
        assert_eq!(values, vec![PageId(100)]);
        
        // Test contains
        assert!(index.contains(&1, &PageId(100)));
        assert!(!index.contains(&1, &PageId(200)));
        assert!(!index.contains(&2, &PageId(100)));
        
        // Test multiple values per key
        assert!(index.insert(1, PageId(200)));
        assert_eq!(index.size(), 2);
        let mut values = index.find(&1).unwrap();
        values.sort_by_key(|p| p.0);
        assert_eq!(values, vec![PageId(100), PageId(200)]);
        
        // Test remove specific value
        assert!(index.remove(&1, &PageId(100)));
        assert_eq!(index.size(), 1);
        assert!(!index.contains(&1, &PageId(100)));
        assert!(index.contains(&1, &PageId(200)));
        
        // Test remove non-existent
        assert!(!index.remove(&1, &PageId(300)));
        assert_eq!(index.size(), 1);
        
        // Test remove key
        let removed = index.remove_key(&1);
        assert_eq!(removed, 1);
        assert!(index.is_empty());
        assert!(index.find(&1).is_none());
    }
    
    #[test]
    fn test_hash_index_multiple_keys() {
        let mut index = HashIndex::new();
        
        index.insert(1, PageId(100));
        index.insert(2, PageId(200));
        index.insert(1, PageId(150));
        index.insert(2, PageId(250));
        index.insert(3, PageId(300));
        
        assert_eq!(index.size(), 5);
        
        let mut keys = index.keys();
        keys.sort();
        assert_eq!(keys, vec![1, 2, 3]);
        
        // Test entries
        let mut entries = index.entries();
        entries.sort_by_key(|(k, v)| (*k, v.0));
        assert_eq!(entries, vec![
            (1, PageId(100)),
            (1, PageId(150)),
            (2, PageId(200)),
            (2, PageId(250)),
            (3, PageId(300)),
        ]);
        
        // Test iterator
        let mut iter_result: Vec<(i32, PageId)> = index.iter()
            .map(|(k, v)| (*k, *v))
            .collect();
        iter_result.sort_by_key(|(k, v)| (*k, v.0));
        assert_eq!(iter_result, entries);
        
        // Test clear
        index.clear();
        assert!(index.is_empty());
        assert_eq!(index.size(), 0);
    }
    
    #[test]
    fn test_hash_index_page_specialization() {
        let mut index = HashIndexPage::new();
        
        index.insert(42, PageId(123));
        index.insert(42, PageId(456));
        index.insert(99, PageId(789));
        
        assert_eq!(index.size(), 3);
        
        let values = index.find(&42).unwrap();
        assert_eq!(values.len(), 2);
        
        assert!(index.contains(&99, &PageId(789)));
    }
}