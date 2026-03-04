//! Concrete B+ Tree Page implementation for i32 keys and PageId values
//!
//! This module provides page-based B+ tree nodes specifically for i32 keys
//! and PageId values, which is the common case for database indexes.

use crate::common::config::{PageId, BURSTUB_PAGE_SIZE};
use crate::buffer::page::Page;
use std::mem::size_of;

/// B+ Tree page types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BPlusTreePageType {
    Internal = 0,
    Leaf = 1,
}

impl BPlusTreePageType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Internal),
            1 => Some(Self::Leaf),
            _ => None,
        }
    }
    
    pub fn to_u8(self) -> u8 {
        self as u8
    }
}

/// B+ Tree page header (packed for serialization)
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BPlusTreePageHeader {
    /// Page type (Internal or Leaf)
    page_type: u8,
    /// Current size (number of keys)
    size: u32,
    /// Maximum size (capacity)
    max_size: u32,
    /// Parent page ID
    parent_id: i32,
    /// Page ID of this node
    page_id: i32,
    /// Next leaf page ID (for leaf pages, linked list)
    next_page_id: i32,
    /// Reserved for future use
    _reserved: [u8; 3],
}

impl BPlusTreePageHeader {
    pub const SIZE: usize = size_of::<Self>();
    
    pub fn new(page_type: BPlusTreePageType, page_id: PageId, max_size: u32) -> Self {
        Self {
            page_type: page_type.to_u8(),
            size: 0,
            max_size,
            parent_id: -1, // INVALID_PAGE_ID
            page_id: page_id.0,
            next_page_id: -1, // INVALID_PAGE_ID
            _reserved: [0; 3],
        }
    }
    
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < Self::SIZE {
            return None;
        }
        
        // Safe because of repr(C, packed) and we verify size
        unsafe {
            let ptr = data.as_ptr() as *const Self;
            Some(std::ptr::read(ptr))
        }
    }
    
    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        let mut bytes = [0u8; Self::SIZE];
        unsafe {
            let src_ptr = self as *const Self as *const u8;
            std::ptr::copy_nonoverlapping(src_ptr, bytes.as_mut_ptr(), Self::SIZE);
        }
        bytes
    }
    
    pub fn get_page_type(&self) -> Option<BPlusTreePageType> {
        BPlusTreePageType::from_u8(self.page_type)
    }
    
    pub fn get_size(&self) -> u32 {
        self.size
    }
    
    pub fn set_size(&mut self, size: u32) {
        self.size = size;
    }
    
    pub fn get_max_size(&self) -> u32 {
        self.max_size
    }
    
    pub fn get_page_id(&self) -> PageId {
        PageId(self.page_id)
    }
    
    pub fn set_page_id(&mut self, page_id: PageId) {
        self.page_id = page_id.0;
    }
    
    pub fn get_parent_id(&self) -> PageId {
        PageId(self.parent_id)
    }
    
    pub fn set_parent_id(&mut self, parent_id: PageId) {
        self.parent_id = parent_id.0;
    }
    
    pub fn get_next_page_id(&self) -> PageId {
        PageId(self.next_page_id)
    }
    
    pub fn set_next_page_id(&mut self, next_page_id: PageId) {
        self.next_page_id = next_page_id.0;
    }
}

/// Concrete B+ Tree page for i32 keys and PageId values
pub struct BPlusTreePageConcrete {
    /// Page header
    header: BPlusTreePageHeader,
    /// Keys (for both internal and leaf pages)
    keys: Vec<i32>,
    /// Values (for leaf pages) or child page IDs (for internal pages)
    data: Vec<PageId>,
}

impl BPlusTreePageConcrete {
    // Constants for page layout
    const KEY_SIZE: usize = size_of::<i32>();
    const VALUE_SIZE: usize = size_of::<i32>(); // PageId is i32
    
    /// Calculate maximum capacity for a page
    pub fn calculate_max_capacity() -> u32 {
        let header_size = BPlusTreePageHeader::SIZE;
        let available_space = BURSTUB_PAGE_SIZE as usize - header_size;
        let entry_size = Self::KEY_SIZE + Self::VALUE_SIZE;
        (available_space / entry_size) as u32
    }
    
    /// Create a new internal page
    pub fn new_internal(page_id: PageId) -> Self {
        let max_size = Self::calculate_max_capacity();
        Self {
            header: BPlusTreePageHeader::new(BPlusTreePageType::Internal, page_id, max_size),
            keys: Vec::new(),
            data: Vec::new(), // child page IDs
        }
    }
    
    /// Create a new leaf page
    pub fn new_leaf(page_id: PageId) -> Self {
        let max_size = Self::calculate_max_capacity();
        Self {
            header: BPlusTreePageHeader::new(BPlusTreePageType::Leaf, page_id, max_size),
            keys: Vec::new(),
            data: Vec::new(), // values (PageId)
        }
    }
    
    /// Load a page from buffer pool page data
    pub fn from_page(page: &Page) -> Option<Self> {
        let data = page.get_data();
        
        // Parse header
        let header = BPlusTreePageHeader::from_bytes(data)?;
        let page_type = header.get_page_type()?;
        let size = header.get_size() as usize;
        
        // Calculate offsets
        let header_size = BPlusTreePageHeader::SIZE;
        let mut keys = Vec::with_capacity(size);
        let mut values = Vec::with_capacity(size);
        
        // Deserialize keys and values
        for i in 0..size {
            // Key offset
            let key_offset = header_size + i * Self::KEY_SIZE;
            if key_offset + 4 > data.len() {
                return None;
            }
            
            // Read key (i32, little-endian)
            let key_bytes = &data[key_offset..key_offset + 4];
            let key = i32::from_le_bytes(key_bytes.try_into().ok()?);
            keys.push(key);
            
            // Value/child offset
            let value_offset = header_size + size * Self::KEY_SIZE + i * Self::VALUE_SIZE;
            if value_offset + 4 > data.len() {
                return None;
            }
            
            // Read value (PageId, i32)
            let value_bytes = &data[value_offset..value_offset + 4];
            let value = i32::from_le_bytes(value_bytes.try_into().ok()?);
            values.push(PageId(value));
        }
        
        Some(Self {
            header,
            keys,
            data: values,
        })
    }
    
    /// Save this page to buffer pool page
    pub fn to_page(&self, page: &mut Page) -> bool {
        let data = page.get_data_mut();
        let size = self.keys.len();
        
        // Update header size
        let mut header = self.header;
        header.set_size(size as u32);
        
        // Write header
        let header_bytes = header.to_bytes();
        if header_bytes.len() > data.len() {
            return false;
        }
        data[0..header_bytes.len()].copy_from_slice(&header_bytes);
        
        let header_size = BPlusTreePageHeader::SIZE;
        
        // Write keys
        for (i, &key) in self.keys.iter().enumerate() {
            let offset = header_size + i * Self::KEY_SIZE;
            if offset + 4 > data.len() {
                return false;
            }
            data[offset..offset + 4].copy_from_slice(&key.to_le_bytes());
        }
        
        // Write values/children
        for (i, &value) in self.data.iter().enumerate() {
            let offset = header_size + size * Self::KEY_SIZE + i * Self::VALUE_SIZE;
            if offset + 4 > data.len() {
                return false;
            }
            data[offset..offset + 4].copy_from_slice(&value.0.to_le_bytes());
        }
        
        true
    }
    
    /// Get page ID
    pub fn get_page_id(&self) -> PageId {
        self.header.get_page_id()
    }
    
    /// Get parent page ID
    pub fn get_parent_id(&self) -> PageId {
        self.header.get_parent_id()
    }
    
    /// Set parent page ID
    pub fn set_parent_id(&mut self, parent_id: PageId) {
        self.header.set_parent_id(parent_id);
    }
    
    /// Get next page ID (for leaf pages)
    pub fn get_next_page_id(&self) -> PageId {
        self.header.get_next_page_id()
    }
    
    /// Set next page ID (for leaf pages)
    pub fn set_next_page_id(&mut self, next_page_id: PageId) {
        self.header.set_next_page_id(next_page_id);
    }
    
    /// Get page type
    pub fn get_page_type(&self) -> Option<BPlusTreePageType> {
        self.header.get_page_type()
    }
    
    /// Check if this is an internal page
    pub fn is_internal(&self) -> bool {
        self.header.get_page_type() == Some(BPlusTreePageType::Internal)
    }
    
    /// Check if this is a leaf page
    pub fn is_leaf(&self) -> bool {
        self.header.get_page_type() == Some(BPlusTreePageType::Leaf)
    }
    
    /// Get current size (number of keys)
    pub fn get_size(&self) -> usize {
        self.keys.len()
    }
    
    /// Get max capacity
    pub fn get_max_size(&self) -> usize {
        self.header.get_max_size() as usize
    }
    
    /// Check if page is full
    pub fn is_full(&self) -> bool {
        self.get_size() >= self.get_max_size()
    }
    
    /// Check if page is underfull
    pub fn is_underfull(&self) -> bool {
        self.get_size() < self.get_max_size() / 2
    }
    
    /// Get keys slice
    pub fn keys(&self) -> &[i32] {
        &self.keys
    }
    
    /// Get values slice (for leaf pages)
    pub fn values(&self) -> &[PageId] {
        &self.data
    }
    
    /// Get child page IDs slice (for internal pages)
    pub fn children(&self) -> &[PageId] {
        &self.data
    }
    
    /// Insert a key-value pair (for leaf pages)
    pub fn insert_leaf(&mut self, key: i32, value: PageId) -> Option<usize> {
        if self.is_full() || !self.is_leaf() {
            return None;
        }
        
        // Find insertion position
        let pos = match self.keys.binary_search(&key) {
            Ok(_) => return None, // Key already exists
            Err(pos) => pos,
        };
        
        self.keys.insert(pos, key);
        self.data.insert(pos, value);
        Some(pos)
    }
    
    /// Insert a key-child pair (for internal pages)
    pub fn insert_internal(&mut self, key: i32, child_page_id: PageId) -> Option<usize> {
        if self.is_full() || !self.is_internal() {
            return None;
        }
        
        // For internal nodes, we need to insert key and child
        // The structure is: child0, key0, child1, key1, ..., childN
        // But we store keys and children separately
        let pos = match self.keys.binary_search(&key) {
            Ok(_) => return None, // Key already exists
            Err(pos) => pos,
        };
        
        self.keys.insert(pos, key);
        self.data.insert(pos + 1, child_page_id);
        Some(pos)
    }
    
    /// Find value for key (leaf pages only)
    pub fn find(&self, key: i32) -> Option<PageId> {
        if !self.is_leaf() {
            return None;
        }
        
        self.keys.binary_search(&key)
            .ok()
            .map(|idx| self.data[idx])
    }
    
    /// Find child index for key (internal pages only)
    pub fn find_child_index(&self, key: i32) -> usize {
        if !self.is_internal() {
            return 0;
        }
        
        for (i, &k) in self.keys.iter().enumerate() {
            if key < k {
                return i;
            }
        }
        self.keys.len()
    }
    
    /// Get child page ID at index (internal pages only)
    pub fn get_child(&self, index: usize) -> Option<PageId> {
        if !self.is_internal() || index >= self.data.len() {
            return None;
        }
        Some(self.data[index])
    }
    
    /// Get range of values (leaf pages only)
    pub fn get_range(&self, start: i32, end: i32) -> Vec<PageId> {
        if !self.is_leaf() {
            return Vec::new();
        }
        
        let mut result = Vec::new();
        for (i, &key) in self.keys.iter().enumerate() {
            if key >= start && key <= end {
                result.push(self.data[i]);
            }
            if key > end {
                break;
            }
        }
        result
    }
    
    /// Split a leaf page into two pages
    /// Returns: (split_key, right_page)
    pub fn split_leaf(&mut self) -> Option<(i32, BPlusTreePageConcrete)> {
        if !self.is_leaf() || self.keys.len() < 2 {
            return None;
        }
        
        let mid = self.keys.len() / 2;
        let split_key = self.keys[mid];
        
        // Split keys and values
        let right_keys = self.keys.split_off(mid);
        let right_values = self.data.split_off(mid);
        
        // Create right page (will get new page ID from caller)
        let mut right_page = BPlusTreePageConcrete::new_leaf(PageId(-1)); // Temporary invalid ID
        right_page.keys = right_keys;
        right_page.data = right_values;
        
        // Update next page pointer
        right_page.header.set_next_page_id(self.header.get_next_page_id());
        self.header.set_next_page_id(PageId(-1)); // Will be set to right page ID by caller
        
        Some((split_key, right_page))
    }
    
    /// Split an internal page into two pages
    /// Returns: (split_key, right_page)
    pub fn split_internal(&mut self) -> Option<(i32, BPlusTreePageConcrete)> {
        if !self.is_internal() || self.keys.len() < 2 {
            return None;
        }
        
        // For internal pages, the middle key goes up to parent
        let mid = self.keys.len() / 2;
        let split_key = self.keys[mid];
        
        // Remove the middle key (it goes to parent)
        self.keys.remove(mid);
        
        // Split keys and children
        // Note: internal page has n keys and n+1 children
        // After removing middle key, we have n-1 keys and n+1 children
        let right_keys = self.keys.split_off(mid);
        let right_children = self.data.split_off(mid + 1); // +1 because of the extra child
        
        // Create right page
        let mut right_page = BPlusTreePageConcrete::new_internal(PageId(-1));
        right_page.keys = right_keys;
        right_page.data = right_children;
        
        Some((split_key, right_page))
    }
    
    /// Get the minimum key in the page
    pub fn min_key(&self) -> Option<i32> {
        self.keys.first().copied()
    }
    
    /// Get the maximum key in the page
    pub fn max_key(&self) -> Option<i32> {
        self.keys.last().copied()
    }
    
    /// Set page ID (used after page allocation)
    pub fn set_page_id(&mut self, page_id: PageId) {
        self.header.set_page_id(page_id);
    }
}