//! B+ Tree Page implementation for BurstUB
//!
//! This module provides page-based B+ tree nodes that can be stored in buffer pool pages.

use crate::common::config::{PageId, BURSTUB_PAGE_SIZE};
use crate::buffer::page::Page;

use super::b_plus_tree_node::{BPlusTreeInternalNode, BPlusTreeLeafNode};

/// B+ Tree page types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BPlusTreePageType {
    Internal,
    Leaf,
}

/// B+ Tree page header
#[repr(C)]
pub struct BPlusTreePageHeader {
    /// Page type (Internal or Leaf)
    pub page_type: BPlusTreePageType,
    /// Current size (number of keys)
    pub size: u32,
    /// Maximum size (capacity)
    pub max_size: u32,
    /// Parent page ID
    pub parent_id: PageId,
    /// Page ID of this node
    pub page_id: PageId,
}

impl BPlusTreePageHeader {
    pub const SIZE: usize = std::mem::size_of::<BPlusTreePageHeader>();
    
    pub fn new(page_type: BPlusTreePageType, page_id: PageId, max_size: u32) -> Self {
        Self {
            page_type,
            size: 0,
            max_size,
            parent_id: PageId(-1), // INVALID_PAGE_ID
            page_id,
        }
    }
    
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < Self::SIZE {
            return None;
        }
        
        // TODO: Proper deserialization
        // For now, return a placeholder
        Some(Self::new(BPlusTreePageType::Leaf, PageId(0), 128))
    }
    
    pub fn to_bytes(&self) -> Vec<u8> {
        // TODO: Proper serialization
        vec![0; Self::SIZE]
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
        
        // Parse node data based on page type
        // TODO: Implement proper deserialization
        
        match header.page_type {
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
    }
    
    /// Get page ID
    pub fn get_page_id(&self) -> PageId {
        self.header.page_id
    }
    
    /// Get parent page ID
    pub fn get_parent_id(&self) -> PageId {
        self.header.parent_id
    }
    
    /// Set parent page ID
    pub fn set_parent_id(&mut self, parent_id: PageId) {
        self.header.parent_id = parent_id;
    }
    
    /// Get page type
    pub fn get_page_type(&self) -> BPlusTreePageType {
        self.header.page_type
    }
    
    /// Get current size
    pub fn get_size(&self) -> usize {
        self.header.size as usize
    }
    
    /// Check if page is full
    pub fn is_full(&self) -> bool {
        self.get_size() >= self.header.max_size as usize
    }
    
    /// Check if page is underfull
    pub fn is_underfull(&self) -> bool {
        self.get_size() < (self.header.max_size as usize) / 2
    }
}