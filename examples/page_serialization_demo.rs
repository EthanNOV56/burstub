//! Demonstration of B+ Tree page serialization

use burstub::storage::index::b_plus_tree_page_concrete::BPlusTreePageConcrete;
use burstub::common::config::PageId;

fn main() {
    println!("=== B+ Tree Page Serialization Demo ===");
    
    // Test 1: Create leaf page
    println!("\n1. Creating leaf page...");
    let page_id = PageId(100);
    let mut leaf_page = BPlusTreePageConcrete::new_leaf(page_id);
    
    println!("   Page ID: {}", leaf_page.get_page_id().0);
    println!("   Page type: {}", if leaf_page.is_leaf() { "Leaf" } else { "Internal" });
    println!("   Max capacity: {}", leaf_page.get_max_size());
    println!("   Current size: {}", leaf_page.get_size());
    println!("   Is full? {}", leaf_page.is_full());
    
    // Test 2: Insert key-value pairs
    println!("\n2. Inserting key-value pairs...");
    for i in 1..=5 {
        let key = i * 10;
        let value = PageId(key * 100);
        if leaf_page.insert_leaf(key, value).is_some() {
            println!("   Inserted key {} -> PageId({})", key, value.0);
        }
    }
    
    println!("   Current size: {}", leaf_page.get_size());
    println!("   Keys: {:?}", leaf_page.keys());
    println!("   Values: {:?}", leaf_page.values().iter().map(|p| p.0).collect::<Vec<_>>());
    
    // Test 3: Find operations
    println!("\n3. Finding values by key...");
    let test_keys = [10, 20, 30, 40, 50, 60];
    for &key in &test_keys {
        match leaf_page.find(key) {
            Some(value) => println!("   Key {} found: PageId({})", key, value.0),
            None => println!("   Key {} not found", key),
        }
    }
    
    // Test 4: Range query
    println!("\n4. Range query (15..35)...");
    let range_values = leaf_page.get_range(15, 35);
    println!("   Found {} values in range:", range_values.len());
    for value in range_values {
        println!("     PageId({})", value.0);
    }
    
    // Test 5: Serialization simulation
    println!("\n5. Page serialization stats:");
    println!("   Header size: {} bytes", burstub::storage::index::b_plus_tree_page_concrete::BPlusTreePageHeader::SIZE);
    println!("   Key size: {} bytes (i32)", std::mem::size_of::<i32>());
    println!("   Value size: {} bytes (PageId)", std::mem::size_of::<i32>());
    println!("   Max entries per page: {}", leaf_page.get_max_size());
    
    // Test 6: Create internal page (simplified demonstration)
    println!("\n6. Creating internal page (simplified)...");
    let internal_page_id = PageId(200);
    let internal_page = BPlusTreePageConcrete::new_internal(internal_page_id);
    
    println!("   Page ID: {}", internal_page.get_page_id().0);
    println!("   Page type: {}", if internal_page.is_internal() { "Internal" } else { "Leaf" });
    println!("   Max capacity: {}", internal_page.get_max_size());
    println!("   Note: Internal page implementation needs more work for proper child management");
    
    // Test 7: Page capacity calculation
    println!("\n7. Page capacity analysis:");
    let header_size = burstub::storage::index::b_plus_tree_page_concrete::BPlusTreePageHeader::SIZE;
    let page_size = burstub::common::config::BURSTUB_PAGE_SIZE as usize;
    let available = page_size - header_size;
    println!("   Page size: {} bytes", page_size);
    println!("   Header size: {} bytes", header_size);
    println!("   Available for data: {} bytes", available);
    println!("   Each entry (key+value): {} bytes", std::mem::size_of::<i32>() * 2);
    println!("   Max entries: {}", available / (std::mem::size_of::<i32>() * 2));
    
    println!("\n=== Demo Complete ===");
    println!("\nNext steps:");
    println!("1. Integrate with BufferPoolManager to allocate real pages");
    println!("2. Implement page splitting and merging");
    println!("3. Build complete PagedBPlusTree using these pages");
}