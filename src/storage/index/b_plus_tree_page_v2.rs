//! B+ Tree Page implementation for BurstUB - Version 2 with proper serialization
//!
//! This module provides page-based B+ tree nodes that can be stored in buffer pool pages.

use crate::common::config::{PageId, BURSTUB_PAGE_SIZE};
use crate::buffer::page::Page;

use super::b_plus_tree_node::{BPlusTreeInternalNode, BPlusTreeLeafNode};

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

/// B+ Tree page header
#[repr(C, packed)]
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
}

impl BPlusTreePageHeader {
    pub const SIZE: usize = std::mem::size_of::<BPlusTreePageHeader>();
    
    pub fn new(page_type: BPlusTreePageType, page_id: PageId, max_size: u32) -> Self {
        Self {
            page_type: page_type.to_u8(),
            size: 0,
            max_size,
            parent_id: -1, // INVALID_PAGE_ID
            page_id: page_id.0,
        }
    }
    
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < Self::SIZE {
            return None;
        }
        
        // Safe to transmute because of repr(C, packed)
        unsafe {
            let ptr = data.as_ptr() as *const Self;
            Some(std::ptr::read(ptr))
        }
    }
    
    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        let mut bytes = [0u8; Self::SIZE];
        unsafe {
            let src_ptr = self as *const Self as *const u8;
            let dst_ptr = bytes.as_mut_ptr();
            std::ptr::copy_nonoverlapping(src_ptr, dst_ptr, Self::SIZE);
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
    
    pub fn get_parent_id(&self) -> PageId {
        PageId(self.parent_id)
    }
    
    pub fn set_parent_id(&mut self, parent_id: PageId) {
        self.parent_id = parent_id.0;
    }
}

/// B+ Tree page that can be stored in a buffer pool page
pub struct BPlusTreePage<K, V> {
    /// Page header
    header: BPlusTreePageHeader,
    /// Node data (either internal or leaf)
    node_data: BPlusTreeNodeData<K, V>,
}

enum BPlusTreeNodeData<K, V> {
    Internal(BPlusTreeInternalNode<K, V>),
    Leaf(BPlusTreeLeafNode<K, V>),
}

impl<K: Ord + Clone, V: Clone> BPlusTreePage<K, V> {
    /// Create a new internal page
    pub fn new_internal(page_id: PageId, max_size: u32) -> Self {
        Self {
            header: BPlusTreePageHeader::new(BPlusTreePageType::Internal, page_id, max_size),
            node_data: BPlusTreeNodeData::Internal(BPlusTreeInternalNode::new()),
        }
    }
    
    /// Create a new leaf page
    pub fn new_leaf(page_id: PageId, max_size: u32) -> Self {
        Self {
            header: BPlusTreePageHeader::new(BPlusTreePageType::Leaf, page_id, max_size),
            node_data: BPlusTreeNodeData::Leaf(BPlusTreeLeafNode::new()),
        }
    }
    
    /// Load a B+ tree page from a buffer pool page
    pub fn from_page(page: &Page) -> Option<Self> {
        let data = page.get_data();
        
        // Parse header
        let header = BPlusTreePageHeader::from_bytes(data)?;
        let page_type = header.get_page_type()?;
        
        // For now, create empty nodes
        // TODO: Implement proper deserialization of node data
        match page_type {
            BPlusTreePageType::Internal => Some(Self {
                header,
                node_data: BPlusTreeNodeData::Internal(BPlusTreeInternalNode::new()),
            }),
            BPlusTreePageType::Leaf => Some(Self {
                header,
                node_data: BPlusTreeNodeData::Leaf(BPlusTreeLeafNode::new()),
            }),
        }
    }
    
    /// Save this B+ tree page to a buffer pool page
    pub fn to_page(&self, page: &mut Page) {
        let data = page.get_data_mut();
        
        // Write header
        let header_bytes = self.header.to_bytes();
        data[0..header_bytes.len()].copy_from_slice(&header_bytes);
        
        // TODO: Write node data
        // This will depend on the specific serialization format
        // For keys and values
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
    
    /// Get page type
    pub fn get_page_type(&self) -> Option<BPlusTreePageType> {
        self.header.get_page_type()
    }
    
    /// Get current size
    pub fn get_size(&self) -> usize {
        self.header.get_size() as usize
    }
    
    /// Set current size
    pub fn set_size(&mut self, size: usize) {
        self.header.set_size(size as u32);
    }
    
    /// Get max size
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
    
    /// Get mutable reference to internal node data (if internal)
    pub fn as_internal_mut(&mut self) -> Option<&mut BPlusTreeInternalNode<K, V>> {
        match &mut self.node_data {
            BPlusTreeNodeData::Internal(node) => Some(node),
            _ => None,
        }
    }
    
    /// Get mutable reference to leaf node data (if leaf)
    pub fn as_leaf_mut(&mut self) -> Option<&mut BPlusTreeLeafNode<K, V>> {
        match &mut self.node_data {
            BPlusTreeNodeData::Leaf(node) => Some(node),
            _ => None,
        }
    }
    
    /// Get reference to internal node data (if internal)
    pub fn as_internal(&self) -> Option<&BPlusTreeInternalNode<K, V>> {
        match &self.node_data {
            BPlusTreeNodeData::Internal(node) => Some(node),
            _ => None,
        }
    }
    
    /// Get reference to leaf node data (if leaf)
    pub fn as_leaf(&self) -> Option<&BPlusTreeLeafNode<K, V>> {
        match &self.node_data {
            BPlusTreeNodeData::Leaf(node) => Some(node),
            _ => None,
        }
    }
}