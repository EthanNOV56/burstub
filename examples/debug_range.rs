//! Debug range query issue

use burstub::storage::index::b_plus_tree::BPlusTree;
use burstub::common::config::PageId;

fn main() {
    println!("=== Debug B+ Tree Range Query ===");
    
    let mut tree = BPlusTree::new(4);
    
    // Insert values 1..=10
    println!("\nInserting keys 1..=10:");
    for i in 1..=10 {
        tree.insert(i, PageId(i * 100));
        println!("  Inserted key {} -> PageId({})", i, i * 100);
    }
    
    println!("\nTree stats:");
    println!("  Size: {}", tree.size());
    println!("  Height: {}", tree.height());
    println!("  Is empty: {}", tree.is_empty());
    
    // Check all keys exist
    println!("\nChecking all keys exist:");
    for i in 1..=10 {
        let found = tree.find(&i);
        println!("  Key {}: {:?}", i, found);
    }
    
    // Test range query 3..=7
    println!("\nRange query 3..=7:");
    let values = tree.range(&3, &7);
    println!("  Found {} values: {:?}", values.len(), values);
    
    // Debug: print all key-value pairs
    println!("\nAll key-value pairs in tree:");
    let all_pairs = tree.iter();
    for (key, value) in all_pairs {
        println!("  Key {} -> PageId({})", key, value.0);
    }
    
    // Debug: print all keys
    println!("\nAll keys in tree:");
    let keys = tree.keys();
    println!("  Keys: {:?}", keys);
    
    // Check what's missing
    println!("\nMissing keys in range 3..7:");
    for i in 3..=7 {
        if !keys.contains(&&i) {
            println!("  Key {} is missing!", i);
        }
    }
    
    // Try individual finds
    println!("\nIndividual finds in range:");
    for i in 3..=7 {
        let found = tree.find(&i);
        println!("  Key {}: {:?}", i, found);
    }
}