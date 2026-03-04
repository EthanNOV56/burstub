//! Simple B+ Tree test

use burstub::storage::index::b_plus_tree::BPlusTree;

fn main() {
    println!("Testing B+ Tree with small degree (4)...");
    let mut tree: BPlusTree<i32, String> = BPlusTree::new(4);
    
    // Test 1: Basic insert and find
    println!("\n1. Basic insert/find:");
    tree.insert(10, "value10".to_string());
    tree.insert(20, "value20".to_string());
    tree.insert(5, "value5".to_string());
    
    println!("   find(10) = {:?}", tree.find(&10));
    println!("   find(20) = {:?}", tree.find(&20));
    println!("   find(5) = {:?}", tree.find(&5));
    println!("   find(99) = {:?}", tree.find(&99));
    
    // Test 2: Multiple inserts to trigger split
    println!("\n2. Multiple inserts (should trigger splits):");
    for i in 1..=8 {
        tree.insert(i, format!("value{}", i));
    }
    
    println!("   Size: {}", tree.size());
    println!("   Height: {}", tree.height());
    
    // Test 3: Check all values
    println!("\n3. Checking all values:");
    for i in 1..=8 {
        println!("   Key {}: {:?}", i, tree.find(&i));
    }
    
    // Test 4: Keys and values
    println!("\n4. Keys and values:");
    println!("   Keys: {:?}", tree.keys());
    println!("   Values: {:?}", tree.values());
    
    // Test 5: Range query
    println!("\n5. Range query (3 to 6):");
    let range = tree.range(&3, &6);
    println!("   Result: {:?}", range);
    
    // Test 6: Remove
    println!("\n6. Remove test:");
    println!("   Before remove - contains 5: {}", tree.contains(&5));
    tree.remove(&5);
    println!("   After remove - contains 5: {}", tree.contains(&5));
    println!("   Size after remove: {}", tree.size());
    
    println!("\n=== Test Complete ===");
}