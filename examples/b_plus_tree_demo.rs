//! B+ Tree demonstration for BurstUB

use burstub::storage::index::b_plus_tree::BPlusTree;
use burstub::common::config::PageId;

fn main() {
    println!("=== B+ Tree Demonstration ===\n");
    
    // Create a new B+ Tree with max degree 4
    let mut tree = BPlusTree::new(4);
    
    println!("1. Inserting values...");
    for i in 1..=10 {
        tree.insert(i, PageId(i * 100));
        println!("   Inserted key: {}, value: PageId({})", i, i * 100);
    }
    
    println!("\n2. Tree statistics:");
    println!("   Size: {}", tree.size());
    println!("   Height: {}", tree.height());
    println!("   Is empty: {}", tree.is_empty());
    
    println!("\n3. Lookup tests:");
    for i in 1..=12 {
        match tree.find(&i) {
            Some(value) => println!("   Key {} found: PageId({})", i, value.0),
            None => println!("   Key {} not found", i),
        }
    }
    
    println!("\n4. Range query (3 to 7):");
    let range_result = tree.range(&3, &7);
    for value in range_result {
        println!("   PageId({})", value.0);
    }
    
    println!("\n5. Remove tests:");
    println!("   Removing key 5...");
    let removed = tree.remove(&5);
    match removed {
        Some(value) => println!("   Removed: PageId({})", value.0),
        None => println!("   Key 5 not found"),
    }
    
    println!("   Removing key 5 again...");
    let removed_again = tree.remove(&5);
    match removed_again {
        Some(value) => println!("   Removed: PageId({})", value.0),
        None => println!("   Key 5 not found (as expected)"),
    }
    
    println!("\n6. Final statistics:");
    println!("   Size: {}", tree.size());
    println!("   Contains key 5: {}", tree.contains(&5));
    println!("   Contains key 6: {}", tree.contains(&6));
    
    println!("\n7. All keys in tree:");
    let keys = tree.keys();
    for key in keys {
        print!(" {} ", key);
    }
    println!();
    
    println!("\n=== Demonstration Complete ===");
    
    // Test with string keys
    println!("\n=== B+ Tree with String Keys ===");
    let mut string_tree: BPlusTree<String, String> = BPlusTree::new(4);
    
    let fruits = vec!["apple", "banana", "cherry", "date", "elderberry"];
    for fruit in fruits {
        string_tree.insert(fruit.to_string(), format!("value_{}", fruit));
    }
    
    println!("Contains 'banana': {}", string_tree.contains(&"banana".to_string()));
    println!("Contains 'fig': {}", string_tree.contains(&"fig".to_string()));
    
    let range = string_tree.range(&"b".to_string(), &"d".to_string());
    println!("Range 'b' to 'd': {:?}", range.iter().map(|v| v.as_str()).collect::<Vec<_>>());
}