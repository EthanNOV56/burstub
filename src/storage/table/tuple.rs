//! Tuple implementation for BurstUB
//! 
//! A tuple is a row of data stored in a table.

use crate::common::config::PageId;
use crate::common::rid::RID;

/// Tuple metadata for MVCC (Multi-Version Concurrency Control)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TupleMeta {
    /// Transaction ID that created this tuple version
    pub create_txn_id: i64,
    /// Transaction ID that deleted this tuple version (INFINITE_TXN_ID if not deleted)
    pub delete_txn_id: i64,
    /// Whether the tuple is marked as deleted (cached flag for efficiency)
    pub is_deleted: bool,
}

impl TupleMeta {
    /// Special transaction ID values
    pub const INFINITE_TXN_ID: i64 = std::i64::MAX;
    pub const INVALID_TXN_ID: i64 = -1;
    
    /// Create new tuple metadata with creation transaction ID
    pub fn new(create_txn_id: i64) -> Self {
        Self {
            create_txn_id,
            delete_txn_id: Self::INFINITE_TXN_ID,
            is_deleted: false,
        }
    }
    
    /// Create tuple metadata with both creation and deletion IDs
    pub fn new_with_deletion(create_txn_id: i64, delete_txn_id: i64) -> Self {
        Self {
            create_txn_id,
            delete_txn_id,
            is_deleted: delete_txn_id != Self::INFINITE_TXN_ID,
        }
    }
    
    /// Default tuple metadata (not deleted, created by invalid transaction)
    pub fn default() -> Self {
        Self {
            create_txn_id: Self::INVALID_TXN_ID,
            delete_txn_id: Self::INFINITE_TXN_ID,
            is_deleted: false,
        }
    }
    
    /// Size of tuple metadata in bytes
    pub fn size() -> usize {
        24 // 8 bytes create_txn_id + 8 bytes delete_txn_id + 1 byte is_deleted + 7 bytes padding
    }
    
    /// Mark the tuple as deleted by a transaction
    pub fn mark_deleted(&mut self, delete_txn_id: i64) {
        self.delete_txn_id = delete_txn_id;
        self.is_deleted = true;
    }
    
    /// Check if tuple is visible to a transaction with given ID and snapshot
    pub fn is_visible_to(&self, txn_id: i64, snapshot: &[i64]) -> bool {
        // Basic visibility rules for snapshot isolation:
        // 1. Tuple was created by a transaction that committed before our snapshot
        // 2. Tuple was not deleted by a transaction that committed before our snapshot
        // 3. Tuple was not created by an active transaction in our snapshot
        
        // Check if created by an active transaction
        if snapshot.contains(&self.create_txn_id) {
            return false; // Created by active transaction, not visible
        }
        
        // Check if deleted by a committed transaction
        // A delete is committed if:
        // - delete_txn_id is not in snapshot (transaction not active when we started)
        // - AND delete_txn_id <= txn_id (transaction committed before we started)
        let deleted_by_committed = !snapshot.contains(&self.delete_txn_id) && 
                                   self.delete_txn_id <= txn_id &&
                                   self.delete_txn_id != Self::INFINITE_TXN_ID;
        
        // Tuple is visible if:
        // - Created by a committed transaction (create_txn_id <= txn_id)
        // - AND not deleted by a committed transaction
        self.create_txn_id <= txn_id && !deleted_by_committed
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
        result.extend_from_slice(&self.meta.create_txn_id.to_le_bytes());
        result.extend_from_slice(&self.meta.delete_txn_id.to_le_bytes());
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
        let create_txn_id = i64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        let delete_txn_id = i64::from_le_bytes([
            bytes[8], bytes[9], bytes[10], bytes[11],
            bytes[12], bytes[13], bytes[14], bytes[15],
        ]);
        let is_deleted = bytes[16] != 0;
        
        let meta = TupleMeta {
            create_txn_id,
            delete_txn_id,
            is_deleted,
        };
        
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
        let meta = TupleMeta::new(123);
        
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
        let meta = TupleMeta::new_with_deletion(999, 999);
        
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