//! Hash Index demonstration
//! 
//! Compares hash index with B+ tree index for simple lookups.

use burstub::storage::index::hash_index::HashIndex;
use burstub::storage::index::b_plus_tree::BPlusTree;
use burstub::common::config::PageId;

fn main() {
    println!("=== Hash Index vs B+ Tree Index Demo ===\n");
    
    // Create both indices
    let mut hash_index = HashIndex::new();
    let mut bplus_tree = BPlusTree::<i32, PageId>::new(4); // Small max degree for testing
    
    // Test data
    let test_data = vec![
        (10, PageId(100)),
        (20, PageId(200)),
        (30, PageId(300)),
        (10, PageId(150)), // Duplicate key
        (40, PageId(400)),
        (50, PageId(500)),
    ];
    
    println!("Inserting test data:");
    for &(key, value) in &test_data {
        let hash_inserted = hash_index.insert(key, value);
        let bplus_inserted = bplus_tree.insert(key, value);
        println!("  Key: {}, Value: PageId({}) -> Hash: {}, B+Tree: {}",
                 key, value.0, hash_inserted, bplus_inserted);
    }
    
    println!("\n=== Statistics ===");
    println!("Hash Index size: {}", hash_index.size());
    println!("B+Tree size: {}", bplus_tree.size());
    println!("B+Tree height: {}", bplus_tree.height());
    println!("B+Tree empty: {}", bplus_tree.is_empty());
    
    println!("\n=== Lookup Tests ===");
    
    // Test lookup for key 10 (has two values)
    println!("Lookup key 10:");
    let hash_values = hash_index.find(&10).unwrap_or_else(|| vec![]);
    let bplus_values = bplus_tree.find(&10);
    
    println!("  Hash Index: {:?}", hash_values.iter().map(|p| p.0).collect::<Vec<_>>());
    println!("  B+Tree: {:?}", bplus_values.iter().map(|p| p.0).collect::<Vec<_>>());
    
    // Test lookup for key 99 (non-existent)
    println!("\nLookup key 99 (non-existent):");
    let hash_values = hash_index.find(&99);
    let bplus_values = bplus_tree.find(&99);
    
    println!("  Hash Index: {:?}", hash_values);
    println!("  B+Tree: {:?}", bplus_values);
    
    println!("\n=== Contains Tests ===");
    println!("Contains key 10 (any value):");
    println!("  Hash Index (has key): {}", hash_index.find(&10).is_some());
    println!("  B+Tree: {}", bplus_tree.contains(&10));
    
    println!("\nContains specific key-value pair (10, PageId(100)):");
    println!("  Hash Index: {}", hash_index.contains(&10, &PageId(100)));
    println!("  B+Tree cannot check specific value, only key");
    
    println!("\nContains key 99 (non-existent key):");
    println!("  Hash Index: {}", hash_index.find(&99).is_some());
    println!("  B+Tree: {}", bplus_tree.contains(&99));
    
    println!("\n=== Remove Tests ===");
    println!("Removing key 10, value PageId(100) (specific value):");
    let hash_removed = hash_index.remove(&10, &PageId(100));
    println!("  Hash Index: removed = {}", hash_removed);
    
    println!("\nRemoving key 10 (entire key from B+Tree):");
    let bplus_removed = bplus_tree.remove(&10);
    println!("  B+Tree: removed = {:?}", bplus_removed);
    
    println!("\nAfter removal:");
    println!("  Hash Index size: {}", hash_index.size());
    println!("  B+Tree size: {}", bplus_tree.size());
    
    println!("\n=== Range Query (B+Tree only) ===");
    println!("Range query 15..35:");
    let range_result = bplus_tree.range(&15, &35);
    println!("  B+Tree: {:?}", range_result.iter().map(|p| p.0).collect::<Vec<_>>());
    
    println!("\n=== Performance Characteristics ===");
    println!("Hash Index:");
    println!("  - O(1) average lookup time");
    println!("  - No range query support");
    println!("  - In-memory only");
    println!("  - Simple implementation");
    
    println!("\nB+Tree Index:");
    println!("  - O(log n) lookup time");
    println!("  - Supports range queries");
    println!("  - Can be persisted to disk");
    println!("  - More complex implementation");
    
    println!("\n=== Hash Index Keys ===");
    let keys = hash_index.keys();
    println!("Keys in hash index: {:?}", keys);
    
    println!("\n=== Hash Index Entries ===");
    let entries = hash_index.entries();
    println!("All entries in hash index:");
    for (key, value) in entries {
        println!("  Key: {}, Value: PageId({})", key, value.0);
    }
    
    println!("\n=== Demo Complete ===");
}