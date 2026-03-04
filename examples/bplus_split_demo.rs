//! Demonstration of B+ tree page splitting algorithm

use burstub::storage::index::b_plus_tree::BPlusTree;
use burstub::common::config::PageId;

fn main() {
    println!("=== B+ Tree Page Splitting Demonstration ===");
    println!("Testing memory-based B+ tree with small capacity to force splits\n");
    
    // Create a B+ tree with very small max degree to force splits
    let mut tree = BPlusTree::new(4); // Max degree 4, so leaf holds max 4 keys
    
    println!("1. Inserting keys to trigger leaf split...");
    let keys = [10, 20, 30, 40, 50]; // Inserting 5 keys into leaf with capacity 4
    
    for (i, &key) in keys.iter().enumerate() {
        let value = PageId(key * 100);
        let inserted = tree.insert(key, value);
        println!("   Insert key {} -> PageId({}): {}", key, value.0, if inserted { "Success" } else { "Failed" });
        
        println!("   Tree after insert {}:", i+1);
        println!("     Size: {}", tree.size());
        println!("     Height: {}", tree.height());
        println!("     Keys: {:?}", tree.keys());
    }
    
    println!("\n2. Verifying all keys are present...");
    for &key in &keys {
        match tree.find(&key) {
            Some(value) => println!("   Key {} found: PageId({})", key, value.0),
            None => println!("   Key {} NOT FOUND", key),
        }
    }
    
    println!("\n3. Testing range queries...");
    let ranges = [(15, 35), (5, 45), (25, 55)];
    for &(start, end) in &ranges {
        let values = tree.range(&start, &end);
        println!("   Range {}..{}: found {} values: {:?}", 
                 start, end, values.len(), 
                 values.iter().map(|v| v.0).collect::<Vec<_>>());
    }
    
    println!("\n4. Testing remove operation...");
    let key_to_remove = 30;
    let removed = tree.remove(&key_to_remove);
    match removed {
        Some(value) => println!("   Removed key {}: PageId({})", key_to_remove, value.0),
        None => println!("   Key {} not found for removal", key_to_remove),
    }
    
    println!("   Tree after removal:");
    println!("     Size: {}", tree.size());
    println!("     Contains key {}: {}", key_to_remove, tree.contains(&key_to_remove));
    println!("     Keys: {:?}", tree.keys());
    
    println!("\n5. Testing internal node splits (more inserts)...");
    // Insert more keys to trigger internal node splits
    let more_keys = [60, 70, 80, 90, 100, 110, 120];
    for &key in &more_keys {
        let value = PageId(key * 100);
        tree.insert(key, value);
    }
    
    println!("   After inserting {} more keys:", more_keys.len());
    println!("     Size: {}", tree.size());
    println!("     Height: {}", tree.height());
    println!("     Total keys: {}", tree.keys().len());
    
    println!("\n6. Final verification...");
    let all_keys: Vec<i32> = keys.iter().chain(more_keys.iter()).copied().collect();
    let mut missing_keys = Vec::new();
    
    for &key in &all_keys {
        if key == key_to_remove {
            continue; // We removed this one
        }
        if !tree.contains(&key) {
            missing_keys.push(key);
        }
    }
    
    if missing_keys.is_empty() {
        println!("   ✅ All {} keys present in tree", all_keys.len() - 1);
    } else {
        println!("   ❌ Missing keys: {:?}", missing_keys);
    }
    
    println!("\n=== Demonstration Complete ===");
    println!("\nSummary of B+ tree behavior:");
    println!("• Leaf nodes split when they exceed max degree (4)");
    println!("• Internal nodes split when they exceed max degree - 1 (3)");
    println!("• Range queries work across leaf node boundaries");
    println!("• Tree height increases as needed (currently: {})", tree.height());
    println!("\nThis demonstrates the core algorithms needed for PagedBPlusTree.");
}