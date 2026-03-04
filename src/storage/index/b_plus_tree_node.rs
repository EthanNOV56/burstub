//! B+ Tree Nodes for BurstUB
//! 
//! Implementation of internal and leaf nodes for B+ Tree index.

/// B+ Tree node type (enum to avoid downcasting)
pub enum BPlusTreeNode<K: Ord + Clone, V: Clone> {
    Internal(BPlusTreeInternalNode<K, V>),
    Leaf(BPlusTreeLeafNode<K, V>),
}

impl<K: Ord + Clone, V: Clone> BPlusTreeNode<K, V> {
    /// Check if this is a leaf node
    pub fn is_leaf(&self) -> bool {
        match self {
            Self::Internal(_) => false,
            Self::Leaf(_) => true,
        }
    }
    
    /// Get number of keys in the node
    pub fn size(&self) -> usize {
        match self {
            Self::Internal(node) => node.keys.len(),
            Self::Leaf(node) => node.keys.len(),
        }
    }
    
    /// Check if node is full (has reached max capacity)
    pub fn is_full(&self, max_degree: usize) -> bool {
        match self {
            Self::Internal(node) => node.keys.len() >= max_degree - 1,
            Self::Leaf(node) => node.keys.len() >= max_degree,
        }
    }
    
    /// Check if node is underfull (below minimum capacity)
    pub fn is_underfull(&self, max_degree: usize) -> bool {
        match self {
            Self::Internal(node) => node.keys.len() < (max_degree - 1) / 2,
            Self::Leaf(node) => node.keys.len() < max_degree / 2,
        }
    }
    
    /// Insert a key-value pair, returns the middle key if split occurs
    pub fn insert(&mut self, key: K, value: V, max_degree: usize) -> Option<(K, BPlusTreeNode<K, V>)> {
        match self {
            Self::Internal(node) => node.insert(key, value, max_degree),
            Self::Leaf(node) => node.insert(key, value, max_degree),
        }
    }
    
    /// Find value for a key
    pub fn find(&self, key: &K) -> Option<&V> {
        match self {
            Self::Internal(node) => node.find(key),
            Self::Leaf(node) => node.find(key),
        }
    }
    
    /// Remove a key
    pub fn remove(&mut self, key: &K, max_degree: usize) -> (Option<V>, Option<bool>) {
        match self {
            Self::Internal(node) => node.remove(key, max_degree),
            Self::Leaf(node) => node.remove(key, max_degree),
        }
    }
    
    /// Get the smallest key
    pub fn min_key(&self) -> Option<&K> {
        match self {
            Self::Internal(node) => node.min_key(),
            Self::Leaf(node) => node.min_key(),
        }
    }
    
    /// Get the largest key
    pub fn max_key(&self) -> Option<&K> {
        match self {
            Self::Internal(node) => node.max_key(),
            Self::Leaf(node) => node.max_key(),
        }
    }
}

/// Internal node in B+ Tree
pub struct BPlusTreeInternalNode<K: Ord + Clone, V: Clone> {
    /// Keys (size = n-1)
    pub keys: Vec<K>,
    /// Children (size = n)
    pub children: Vec<BPlusTreeNode<K, V>>,
}

impl<K: Ord + Clone, V: Clone> BPlusTreeInternalNode<K, V> {
    /// Create a new internal node
    pub fn new() -> Self {
        Self {
            keys: Vec::new(),
            children: Vec::new(),
        }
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
    
    /// Check if node is full
    pub fn is_full(&self, max_degree: usize) -> bool {
        self.keys.len() >= max_degree - 1
    }
    
    /// Check if node is underfull
    pub fn is_underfull(&self, max_degree: usize) -> bool {
        self.keys.len() < (max_degree - 1) / 2
    }
    
    /// Insert a key-value pair
    pub fn insert(&mut self, key: K, value: V, max_degree: usize) -> Option<(K, BPlusTreeNode<K, V>)> {
        let child_index = self.find_child_index(&key);
        let child = &mut self.children[child_index];
        
        if let Some((split_key, new_child)) = child.insert(key, value, max_degree) {
            // Child was split, need to insert split_key and new_child
            self.keys.insert(child_index, split_key);
            self.children.insert(child_index + 1, new_child);
            
            // Check if we need to split this node
            if self.is_full(max_degree) {
                let (mid_key, new_node) = self.split(max_degree);
                return Some((mid_key, BPlusTreeNode::Internal(new_node)));
            }
        }
        
        None
    }
    
    /// Find value for a key
    pub fn find(&self, key: &K) -> Option<&V> {
        let child_index = self.find_child_index(key);
        self.children[child_index].find(key)
    }
    
    /// Remove a key
    pub fn remove(&mut self, key: &K, max_degree: usize) -> (Option<V>, Option<bool>) {
        let child_index = self.find_child_index(key);
        let child = &mut self.children[child_index];
        
        let (value, _needs_rebalance) = child.remove(key, max_degree);
        
        // Simplified: don't handle rebalancing for now
        (value, None)
    }
    
    /// Get the smallest key
    pub fn min_key(&self) -> Option<&K> {
        self.children.first().and_then(|c| c.min_key())
    }
    
    /// Get the largest key
    pub fn max_key(&self) -> Option<&K> {
        self.children.last().and_then(|c| c.max_key())
    }
    
    /// Split the node, returning the middle key and new right node
    fn split(&mut self, max_degree: usize) -> (K, BPlusTreeInternalNode<K, V>) {
        let mid = max_degree / 2;
        let mid_key = self.keys.remove(mid);
        
        let right_keys = self.keys.split_off(mid);
        let right_children = self.children.split_off(mid + 1);
        
        let right_node = BPlusTreeInternalNode {
            keys: right_keys,
            children: right_children,
        };
        
        (mid_key, right_node)
    }
}

/// Leaf node in B+ Tree
#[derive(Clone)]
pub struct BPlusTreeLeafNode<K: Ord + Clone, V: Clone> {
    /// Keys
    pub keys: Vec<K>,
    /// Values
    pub values: Vec<V>,
    /// Next leaf node (for range queries)
    next: Option<Box<BPlusTreeLeafNode<K, V>>>,
}

impl<K: Ord + Clone, V: Clone> BPlusTreeLeafNode<K, V> {
    /// Create a new leaf node
    pub fn new() -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
            next: None,
        }
    }
    
    /// Find index for a key (binary search)
    fn find_index(&self, key: &K) -> Result<usize, usize> {
        self.keys.binary_search(key)
    }
    
    /// Check if node is full
    pub fn is_full(&self, max_degree: usize) -> bool {
        self.keys.len() >= max_degree
    }
    
    /// Check if node is underfull
    pub fn is_underfull(&self, max_degree: usize) -> bool {
        self.keys.len() < max_degree / 2
    }
    
    /// Insert a key-value pair
    pub fn insert(&mut self, key: K, value: V, max_degree: usize) -> Option<(K, BPlusTreeNode<K, V>)> {
        match self.find_index(&key) {
            Ok(index) => {
                // Key exists, replace value
                self.values[index] = value;
                None
            }
            Err(index) => {
                // Insert new key-value pair
                self.keys.insert(index, key);
                self.values.insert(index, value);
                
                // Check if we need to split
                if self.is_full(max_degree) {
                    let (split_key, new_node) = self.split(max_degree);
                    return Some((split_key, BPlusTreeNode::Leaf(new_node)));
                }
                
                None
            }
        }
    }
    
    /// Find value for a key
    pub fn find(&self, key: &K) -> Option<&V> {
        self.find_index(key)
            .ok()
            .map(|index| &self.values[index])
    }
    
    /// Remove a key
    pub fn remove(&mut self, key: &K, max_degree: usize) -> (Option<V>, Option<bool>) {
        match self.find_index(key) {
            Ok(index) => {
                let value = self.values.remove(index);
                self.keys.remove(index);
                
                // Return whether this node is now underfull
                let underfull = self.is_underfull(max_degree);
                (Some(value), Some(underfull))
            }
            Err(_) => (None, None),
        }
    }
    
    /// Get the smallest key
    pub fn min_key(&self) -> Option<&K> {
        self.keys.first()
    }
    
    /// Get the largest key
    pub fn max_key(&self) -> Option<&K> {
        self.keys.last()
    }
    
    /// Split the leaf node, returning the middle key and new right node
    fn split(&mut self, max_degree: usize) -> (K, BPlusTreeLeafNode<K, V>) {
        let mid = max_degree / 2;
        
        // Split keys and values
        let right_keys = self.keys.split_off(mid);
        let right_values = self.values.split_off(mid);
        
        // The first key of the right node is the split key
        let split_key = right_keys[0].clone();
        
        // Create right node with current next pointer
        let right_node = BPlusTreeLeafNode {
            keys: right_keys,
            values: right_values,
            next: self.next.take(),
        };
        
        // Update this node's next pointer to point to right node
        let boxed_right = Box::new(right_node);
        let cloned_right = boxed_right.as_ref().clone();
        self.next = Some(boxed_right);
        
        (split_key, cloned_right)
    }
    
    /// Get next leaf node
    pub fn next(&self) -> Option<&Self> {
        self.next.as_deref()
    }
    
    /// Get iterator over key-value pairs
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.keys.iter().zip(self.values.iter())
    }
    
    /// Get all key-value pairs in this leaf and following leaves
    pub fn iter_all(&self) -> Vec<(&K, &V)> {
        let mut result = Vec::new();
        let mut current = self;
        
        loop {
            for (key, value) in current.iter() {
                result.push((key, value));
            }
            
            if let Some(next) = current.next() {
                current = next;
            } else {
                break;
            }
        }
        
        result
    }
}

impl<K: Ord + Clone, V: Clone> Default for BPlusTreeLeafNode<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord + Clone, V: Clone> Default for BPlusTreeInternalNode<K, V> {
    fn default() -> Self {
        Self::new()
    }
}