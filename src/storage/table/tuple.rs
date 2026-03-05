//! Tuple implementation for BurstUB
//! 
//! A tuple is a row of data stored in a table.

use crate::common::config::PageId;
use crate::common::rid::RID;

/// Tuple metadata
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TupleMeta {
    /// Timestamp or transaction ID (simplified for now)
    pub ts: i64,
    /// Whether the tuple is marked as deleted
    pub is_deleted: bool,
}

impl TupleMeta {
    /// Create new tuple metadata
    pub fn new(ts: i64, is_deleted: bool) -> Self {
        Self { ts, is_deleted }
    }
    
    /// Default tuple metadata (not deleted)
    pub fn default() -> Self {
        Self {
            ts: 0,
            is_deleted: false,
        }
    }
    
    /// Size of tuple metadata in bytes
    pub fn size() -> usize {
        16 // 8 bytes for ts + 1 byte for is_deleted + 7 bytes padding
    }
}

/// A tuple (row) in a table
#[derive(Debug, Clone)]
pub struct Tuple {
    /// Record ID (page_id + slot_id)
    rid: RID,
    /// Tuple data (serialized bytes)
    data: Vec<u8>,
    /// Tuple metadata
    meta: TupleMeta,
}

impl Tuple {
    /// Create a new tuple with data
    pub fn new(rid: RID, data: Vec<u8>, meta: TupleMeta) -> Self {
        Self { rid, data, meta }
    }
    
    /// Create a new tuple with default metadata
    pub fn new_with_default_meta(rid: RID, data: Vec<u8>) -> Self {
        Self {
            rid,
            data,
            meta: TupleMeta::default(),
        }
    }
    
    /// Create a tuple without RID (for new inserts)
    pub fn new_without_rid(data: Vec<u8>) -> Self {
        Self {
            rid: RID::invalid(),
            data,
            meta: TupleMeta::default(),
        }
    }
    
    /// Get tuple data
    pub fn get_data(&self) -> &[u8] {
        &self.data
    }
    
    /// Get mutable tuple data
    pub fn get_data_mut(&mut self) -> &mut Vec<u8> {
        &mut self.data
    }
    
    /// Get RID
    pub fn get_rid(&self) -> RID {
        self.rid
    }
    
    /// Set RID
    pub fn set_rid(&mut self, rid: RID) {
        self.rid = rid;
    }
    
    /// Get tuple metadata
    pub fn get_meta(&self) -> TupleMeta {
        self.meta
    }
    
    /// Set tuple metadata
    pub fn set_meta(&mut self, meta: TupleMeta) {
        self.meta = meta;
    }
    
    /// Get tuple size (data only)
    pub fn size(&self) -> usize {
        self.data.len()
    }
    
    /// Get total size (metadata + data)
    pub fn total_size(&self) -> usize {
        TupleMeta::size() + self.data.len()
    }
    
    /// Check if tuple is deleted
    pub fn is_deleted(&self) -> bool {
        self.meta.is_deleted
    }
    
    /// Mark tuple as deleted
    pub fn mark_deleted(&mut self) {
        self.meta.is_deleted = true;
    }
    
    /// Serialize tuple for storage (metadata + data)
    pub fn serialize(&self) -> Vec<u8> {
        let mut result = Vec::with_capacity(self.total_size());
        
        // Serialize metadata
        result.extend_from_slice(&self.meta.ts.to_le_bytes());
        result.push(if self.meta.is_deleted { 1 } else { 0 });
        result.extend_from_slice(&[0u8; 7]); // Padding
        
        // Serialize data
        result.extend_from_slice(&self.data);
        
        result
    }
    
    /// Deserialize tuple from storage bytes
    pub fn deserialize(rid: RID, bytes: &[u8]) -> Option<Self> {
        if bytes.len() < TupleMeta::size() {
            return None;
        }
        
        // Deserialize metadata
        let ts = i64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        let is_deleted = bytes[8] != 0;
        
        let meta = TupleMeta { ts, is_deleted };
        
        // Get data (rest of bytes after metadata)
        let data = bytes[TupleMeta::size()..].to_vec();
        
        Some(Self { rid, data, meta })
    }
    
    /// Create a copy of tuple with new RID
    pub fn with_rid(&self, rid: RID) -> Self {
        Self {
            rid,
            data: self.data.clone(),
            meta: self.meta,
        }
    }
    
    /// Create an empty/invalid tuple
    pub fn empty() -> Self {
        Self {
            rid: RID::invalid(),
            data: Vec::new(),
            meta: TupleMeta::default(),
        }
    }
    
    /// Check if tuple is empty/invalid
    pub fn is_empty(&self) -> bool {
        self.rid.is_invalid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_tuple_creation() {
        let rid = RID::new(PageId(1), 5);
        let data = vec![1, 2, 3, 4, 5];
        let meta = TupleMeta::new(123, false);
        
        let tuple = Tuple::new(rid, data.clone(), meta);
        
        assert_eq!(tuple.get_rid(), rid);
        assert_eq!(tuple.get_data(), &data[..]);
        assert_eq!(tuple.get_meta(), meta);
        assert_eq!(tuple.size(), 5);
        assert!(!tuple.is_deleted());
    }
    
    #[test]
    fn test_tuple_without_rid() {
        let data = vec![10, 20, 30];
        let tuple = Tuple::new_without_rid(data.clone());
        
        assert!(tuple.get_rid().is_invalid());
        assert_eq!(tuple.get_data(), &data[..]);
        assert_eq!(tuple.get_meta().ts, 0);
        assert!(!tuple.is_deleted());
    }
    
    #[test]
    fn test_tuple_serialization() {
        let rid = RID::new(PageId(2), 10);
        let data = vec![100, 101, 102];
        let meta = TupleMeta::new(999, true);
        
        let tuple = Tuple::new(rid, data, meta);
        let serialized = tuple.serialize();
        
        // Check size
        assert_eq!(serialized.len(), 16 + 3); // 16 bytes metadata + 3 bytes data
        
        // Check metadata in serialized form
        assert_eq!(i64::from_le_bytes([serialized[0], serialized[1], serialized[2], serialized[3],
                                       serialized[4], serialized[5], serialized[6], serialized[7]]), 999);
        assert_eq!(serialized[8], 1); // is_deleted = true
        // Bytes 9-15 should be padding (0)
        
        // Check data
        assert_eq!(serialized[16], 100);
        assert_eq!(serialized[17], 101);
        assert_eq!(serialized[18], 102);
    }
    
    #[test]
    fn test_tuple_deserialization() {
        // Create serialized tuple data
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&9876i64.to_le_bytes()); // ts = 9876
        bytes.push(0); // is_deleted = false
        bytes.extend_from_slice(&[0u8; 7]); // padding
        bytes.extend_from_slice(&[42, 43, 44, 45]); // data
        
        let rid = RID::new(PageId(3), 15);
        let tuple = Tuple::deserialize(rid, &bytes).unwrap();
        
        assert_eq!(tuple.get_rid(), rid);
        assert_eq!(tuple.get_meta().ts, 9876);
        assert!(!tuple.is_deleted());
        assert_eq!(tuple.get_data(), &[42, 43, 44, 45]);
    }
    
    #[test]
    fn test_tuple_mark_deleted() {
        let mut tuple = Tuple::new_without_rid(vec![1, 2, 3]);
        assert!(!tuple.is_deleted());
        
        tuple.mark_deleted();
        assert!(tuple.is_deleted());
        
        let meta = tuple.get_meta();
        assert!(meta.is_deleted);
    }
    
    #[test]
    fn test_tuple_with_rid() {
        let original_rid = RID::new(PageId(1), 1);
        let tuple = Tuple::new(original_rid, vec![10, 20], TupleMeta::default());
        
        let new_rid = RID::new(PageId(2), 2);
        let new_tuple = tuple.with_rid(new_rid);
        
        assert_eq!(new_tuple.get_rid(), new_rid);
        assert_eq!(tuple.get_rid(), original_rid); // Original unchanged
        assert_eq!(new_tuple.get_data(), tuple.get_data());
        assert_eq!(new_tuple.get_meta(), tuple.get_meta());
    }
    
    #[test]
    fn test_tuple_empty() {
        let tuple = Tuple::empty();
        assert!(tuple.is_empty());
        assert!(tuple.get_rid().is_invalid());
        assert!(tuple.get_data().is_empty());
        assert_eq!(tuple.size(), 0);
    }
}