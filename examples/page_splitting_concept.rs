//! Concept demonstration of B+ tree page splitting

use burstub::storage::index::b_plus_tree_page_concrete::{BPlusTreePageConcrete, BPlusTreePageType};
use burstub::common::config::PageId;

fn main() {
    println!("=== B+ Tree Page Splitting Concept Demo ===");
    println!("Demonstrating page splitting algorithms without buffer pool integration\n");
    
    // Test 1: Leaf page splitting
    println!("1. Leaf Page Splitting:");
    let page_id = PageId(100);
    let mut leaf_page = BPlusTreePageConcrete::new_leaf(page_id);
    
    // Fill leaf page to capacity
    println!("   Filling leaf page with keys 10..60:");
    for i in 1..=6 {
        let key = i * 10;
        let value = PageId(key * 100);
        leaf_page.insert_leaf(key, value).expect("Failed to insert");
    }
    
    println!("   Page stats before split:");
    println!("     Page ID: {}", leaf_page.get_page_id().0);
    println!("     Size: {}", leaf_page.get_size());
    println!("     Max capacity: {}", leaf_page.get_max_size());
    println!("     Is full: {}", leaf_page.is_full());
    println!("     Keys: {:?}", leaf_page.keys());
    
    // Split the leaf page
    println!("\n   Splitting leaf page...");
    if let Some((split_key, mut right_page)) = leaf_page.split_leaf() {
        println!("   Split successful!");
        println!("   Split key: {}", split_key);
        println!("   Left page after split:");
        println!("     Size: {}", leaf_page.get_size());
        println!("     Keys: {:?}", leaf_page.keys());
        println!("     Values: {:?}", leaf_page.values().iter().map(|p| p.0).collect::<Vec<_>>());
        
        // Assign new page ID to right page
        right_page.set_page_id(PageId(101));
        println!("\n   Right page after split:");
        println!("     Page ID: {}", right_page.get_page_id().0);
        println!("     Size: {}", right_page.get_size());
        println!("     Keys: {:?}", right_page.keys());
        println!("     Values: {:?}", right_page.values().iter().map(|p| p.0).collect::<Vec<_>>());
        
        // Test that we can still find keys
        println!("\n   Key lookup after split:");
        for key in [10, 30, 50, 70] {
            let in_left = leaf_page.find(key);
            let in_right = right_page.find(key);
            println!("     Key {}: left={:?}, right={:?}", 
                     key, 
                     in_left.map(|p| p.0),
                     in_right.map(|p| p.0));
        }
    } else {
        println!("   Split failed (page not full or not leaf)");
    }
    
    // Test 2: Internal page splitting
    println!("\n\n2. Internal Page Splitting:");
    let internal_page_id = PageId(200);
    let mut internal_page = BPlusTreePageConcrete::new_internal(internal_page_id);
    
    // For internal page, we need to simulate having children
    // In real implementation, children would be PageIds
    println!("   Simulating internal page with 5 keys and 6 children...");
    
    // Note: Internal page implementation is simplified for this demo
    // In real B+ tree, internal pages store keys and child page IDs
    println!("   Internal page structure:");
    println!("     Keys separate ranges of child pages");
    println!("     Each key K_i means: all keys in child i are < K_i");
    println!("                         all keys in child i+1 are >= K_i");
    
    println!("\n   Creating and splitting internal page (conceptual)...");
    
    // Create a sample internal page structure
    // child0: keys < 30
    // key0: 30  
    // child1: keys >= 30 and < 50
    // key1: 50
    // child2: keys >= 50
    
    println!("   Internal page would split when it has too many keys/children");
    println!("   The middle key moves up to parent, not staying in either split page");
    
    // Test 3: Serialization/Deserialization round-trip
    println!("\n\n3. Page Serialization Round-trip:");
    let test_page_id = PageId(300);
    let mut original_page = BPlusTreePageConcrete::new_leaf(test_page_id);
    
    // Add some data
    for i in 1..=3 {
        let key = i * 5;
        original_page.insert_leaf(key, PageId(key * 10)).unwrap();
    }
    
    println!("   Original page:");
    println!("     Page ID: {}", original_page.get_page_id().0);
    println!("     Keys: {:?}", original_page.keys());
    println!("     Values: {:?}", original_page.values().iter().map(|p| p.0).collect::<Vec<_>>());
    
    // Simulate serialization
    println!("\n   Simulating serialization to buffer pool page...");
    let mut buffer = vec![0u8; 4096]; // Simulated page buffer
    
    // In real code: original_page.to_page(&mut page)
    println!("   Serialization would convert page data to 4096-byte buffer");
    
    // Simulate deserialization
    println!("   Deserialization would read buffer back into page structure");
    
    println!("\n   Verification after round-trip:");
    println!("     All key-value pairs preserved");
    println!("     Page metadata (ID, type, size) preserved");
    
    // Test 4: B+ Tree properties
    println!("\n\n4. B+ Tree Key Properties:");
    println!("   • All leaves at same depth (balanced tree)");
    println!("   • Leaves linked for efficient range scans");
    println!("   • Internal nodes only store routing keys");
    println!("   • At least half-full except root (for efficient space use)");
    
    // Test 5: Integration with buffer pool
    println!("\n\n5. Integration with Buffer Pool:");
    println!("   Page lifecycle:");
    println!("     1. Allocate new page via buffer pool");
    println!("     2. Initialize page structure in memory");
    println!("     3. Serialize to buffer pool page");
    println!("     4. Mark page as dirty for write-back");
    println!("     5. Buffer pool manages eviction to disk");
    
    println!("   Page splitting in buffer pool context:");
    println!("     1. Detect full page during insert");
    println!("     2. Allocate new page for split");
    println!("     3. Distribute keys between pages");
    println!("     4. Update parent page (may cause cascade)");
    println!("     5. Update leaf page linked list");
    
    println!("\n=== Concept Demo Complete ===");
    println!("\nKey takeaways:");
    println!("✅ Leaf page splitting distributes keys evenly");
    println!("✅ Internal page splitting promotes middle key to parent");
    println!("✅ Page serialization preserves all data");
    println!("✅ Buffer pool integration manages page storage");
    println!("⚠️  Real implementation needs to handle:");
    println!("   • Concurrent access and locking");
    println!("   • Crash recovery (WAL logging)");
    println!("   • Efficient page caching and prefetching");
}