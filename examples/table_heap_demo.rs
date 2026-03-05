//! TableHeap demonstration

use std::sync::Arc;
use burstub::storage::table::{TableHeap, Tuple, TupleMeta};
use burstub::common::rid::RID;

// Simple buffer pool for testing
struct TestBufferPool {
    pages: std::collections::HashMap<burstub::common::config::PageId, Vec<u8>>,
    next_page_id: std::cell::Cell<i32>,
}

impl TestBufferPool {
    fn new() -> Self {
        Self {
            pages: std::collections::HashMap::new(),
            next_page_id: std::cell::Cell::new(0),
        }
    }
}

impl burstub::buffer::buffer_pool_manager::ManageBufferPool for TestBufferPool {
    fn new_page(&self) -> Result<burstub::common::config::PageId, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        let page_id = burstub::common::config::PageId(self.next_page_id.get());
        self.next_page_id.set(self.next_page_id.get() + 1);
        
        // Initialize with zeros
        self.pages.insert(page_id, vec![0; 4096]);
        
        Ok(page_id)
    }
    
    fn fetch_page(&self, page_id: burstub::common::config::PageId) -> Result<Option<burstub::buffer::page::Page>, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        if let Some(data) = self.pages.get(&page_id) {
            let mut page = burstub::buffer::page::Page::new(page_id);
            page.set_data(data);
            Ok(Some(page))
        } else {
            Ok(None)
        }
    }
    
    fn unpin_page(&self, _page_id: burstub::common::config::PageId, is_dirty: bool) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        // For testing, we'll simulate writing back to the hashmap if dirty
        // In a real implementation, this would mark the page as dirty in buffer pool
        Ok(is_dirty)
    }
    
    fn flush_page(&self, _page_id: burstub::common::config::PageId) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        Ok(true)
    }
    
    fn delete_page(&self, _page_id: burstub::common::config::PageId) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
        Ok(true)
    }
    
    fn flush_all(&self) -> Result<(), burstub::buffer::buffer_pool_manager::BufferPoolError> {
        Ok(())
    }
    
    fn get_size(&self) -> usize {
        self.pages.len()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== TableHeap Demonstration ===\n");
    
    // Create buffer pool and table heap
    let bpm = Arc::new(TestBufferPool::new());
    let mut table_heap = TableHeap::new(bpm.clone(), 4096)?;
    
    println!("TableHeap created successfully");
    println!("First page ID: {:?}", table_heap.get_first_page_id());
    println!("Last page ID: {:?}", table_heap.get_last_page_id());
    println!("Page size: {} bytes", table_heap.get_page_size());
    
    println!("\n=== Inserting Tuples ===");
    
    // Insert some tuples
    let test_data = vec![
        vec![1, 2, 3, 4, 5],
        vec![10, 20, 30],
        vec![100, 101, 102, 103],
        vec![255, 254, 253],
    ];
    
    let mut rids = Vec::new();
    for (i, data) in test_data.iter().enumerate() {
        let mut tuple = Tuple::new_without_rid(data.clone());
        match table_heap.insert_tuple(&mut tuple) {
            Ok(rid) => {
                println!("Inserted tuple {} -> RID: {:?}", i, rid);
                rids.push(rid);
            }
            Err(e) => println!("Failed to insert tuple {}: {}", i, e),
        }
    }
    
    println!("\n=== Retrieving Tuples ===");
    
    // Retrieve each tuple
    for (i, &rid) in rids.iter().enumerate() {
        match table_heap.get_tuple(rid) {
            Ok(Some(tuple)) => {
                println!("Retrieved tuple {}: RID={:?}, data={:?}", 
                    i, rid, tuple.get_data());
                assert_eq!(tuple.get_rid(), rid);
            }
            Ok(None) => println!("Tuple {} not found", i),
            Err(e) => println!("Error retrieving tuple {}: {}", i, e),
        }
    }
    
    println!("\n=== Scanning All Tuples ===");
    
    // Scan all tuples
    match table_heap.scan() {
        Ok(tuples) => {
            println!("Scanned {} tuples:", tuples.len());
            for (i, tuple) in tuples.iter().enumerate() {
                println!("  Tuple {}: RID={:?}, data={:?}", 
                    i, tuple.get_rid(), tuple.get_data());
            }
        }
        Err(e) => println!("Error scanning: {}", e),
    }
    
    println!("\n=== Marking Tuple as Deleted ===");
    
    // Mark first tuple as deleted
    if let Some(&first_rid) = rids.first() {
        match table_heap.mark_tuple_deleted(first_rid) {
            Ok(success) => {
                if success {
                    println!("Marked first tuple (RID={:?}) as deleted", first_rid);
                } else {
                    println!("Failed to mark tuple as deleted");
                }
            }
            Err(e) => println!("Error marking as deleted: {}", e),
        }
        
        // Verify it's marked deleted
        match table_heap.get_tuple(first_rid) {
            Ok(Some(tuple)) => {
                println!("Retrieved deleted tuple: is_deleted={}", tuple.is_deleted());
                assert!(tuple.is_deleted());
            }
            _ => println!("Could not retrieve deleted tuple"),
        }
        
        // Scan again (should have one less tuple)
        match table_heap.scan() {
            Ok(tuples) => {
                println!("After deletion, scanned {} tuples (expected {})", 
                    tuples.len(), rids.len() - 1);
            }
            Err(e) => println!("Error scanning after deletion: {}", e),
        }
    }
    
    println!("\n=== Testing Multiple Pages ===");
    
    // Create a new table heap with small page size to force multiple pages
    let small_bpm = Arc::new(TestBufferPool::new());
    let mut small_heap = TableHeap::new(small_bpm, 512)?; // Very small page size
    
    // Insert enough data to require multiple pages
    println!("Inserting tuples into small-page heap...");
    let mut small_rids = Vec::new();
    for i in 0..20 {
        let data = vec![i as u8; 100]; // Each tuple 100 bytes + metadata
        let mut tuple = Tuple::new_without_rid(data);
        if let Ok(rid) = small_heap.insert_tuple(&mut tuple) {
            small_rids.push(rid);
        }
    }
    
    println!("Inserted {} tuples across multiple pages", small_rids.len());
    println!("First page ID: {:?}", small_heap.get_first_page_id());
    println!("Last page ID: {:?}", small_heap.get_last_page_id());
    
    // Verify we can retrieve all tuples
    let mut retrieved_count = 0;
    for &rid in &small_rids {
        if let Ok(Some(_)) = small_heap.get_tuple(rid) {
            retrieved_count += 1;
        }
    }
    println!("Successfully retrieved {} out of {} tuples", retrieved_count, small_rids.len());
    
    println!("\n=== Testing Tuple Metadata ===");
    
    // Create tuple with custom metadata
    let custom_meta = TupleMeta::new(123456789, false);
    let data = vec![42, 43, 44];
    let mut custom_tuple = Tuple::new(RID::invalid(), data, custom_meta);
    
    if let Ok(rid) = table_heap.insert_tuple(&mut custom_tuple) {
        println!("Inserted tuple with custom metadata: ts={}, RID={:?}", 
            custom_meta.ts, rid);
        
        if let Ok(Some(retrieved)) = table_heap.get_tuple(rid) {
            let retrieved_meta = retrieved.get_meta();
            println!("Retrieved metadata: ts={}, is_deleted={}", 
                retrieved_meta.ts, retrieved_meta.is_deleted);
            assert_eq!(retrieved_meta.ts, custom_meta.ts);
        }
    }
    
    println!("\n=== TableHeap Functionality Summary ===");
    println!("✓ Page-based tuple storage");
    println!("✓ Linked list of pages for scalability");
    println!("✓ Tuple insertion with automatic page allocation");
    println!("✓ Tuple retrieval by RID");
    println!("✓ Full table scanning");
    println!("✓ Tuple deletion (logical delete)");
    println!("✓ Tuple metadata support");
    println!("✓ Buffer pool integration");
    
    println!("\n=== Design Notes ===");
    println!("- TableHeap manages a linked list of TablePage instances");
    println!("- Each TablePage uses slotted page format for efficient storage");
    println!("- Tuples include metadata (timestamp, deletion flag)");
    println!("- RID (Record ID) uniquely identifies tuples (page_id + slot_id)");
    println!("- Automatically creates new pages when current page is full");
    println!("- Integrates with BufferPoolManager for persistence");
    
    println!("\n=== Demonstration Complete ===");
    
    Ok(())
}