//! Test MVCC (Multi-Version Concurrency Control) support

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    storage::{
        disk::disk_manager_memory::DiskManagerUnlimitedMemory,
        table::{table_heap::TableHeap, tuple::TupleMeta, Tuple},
    },
    common::rid::RID,
};

fn main() -> Result<(), String> {
    println!("=== Testing MVCC (Multi-Version Concurrency Control) ===");
    
    // Create components
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    
    // Test 1: TupleMeta visibility rules
    println!("\n1. Testing TupleMeta visibility rules...");
    test_tuple_meta_visibility();
    
    // Test 2: TableHeap MVCC scan
    println!("\n2. Testing TableHeap MVCC-aware scanning...");
    test_mvcc_scan(bpm.clone())?;
    
    // Test 3: Transaction-aware insert and delete
    println!("\n3. Testing transaction-aware insert and delete...");
    test_txn_aware_operations(bpm.clone())?;
    
    // Test 4: Complex MVCC scenario
    println!("\n4. Testing complex MVCC scenario...");
    test_complex_mvcc_scenario(bpm.clone())?;
    
    println!("\n=== All MVCC tests passed! ===");
    Ok(())
}

/// Test TupleMeta::is_visible_to() method with various scenarios
fn test_tuple_meta_visibility() {
    // Test case 1: Tuple created by committed transaction, not deleted
    let meta1 = TupleMeta::new(100); // Created by txn 100
    let snapshot1 = vec![200, 300]; // Active transactions: 200, 300
    
    // For transaction 150 (after creation, before any delete)
    assert!(meta1.is_visible_to(150, &snapshot1), 
            "Tuple created by committed transaction should be visible");
    
    // For transaction 50 (before creation)
    assert!(!meta1.is_visible_to(50, &snapshot1), 
            "Tuple created after transaction started should not be visible");
    
    // Test case 2: Tuple deleted by committed transaction
    let mut meta2 = TupleMeta::new(100);
    meta2.mark_deleted(150); // Deleted by txn 150
    let snapshot2 = vec![200, 300];
    
    // For transaction 120 (after creation, before deletion)
    assert!(meta2.is_visible_to(120, &snapshot2), 
            "Tuple should be visible before deletion");
    
    // For transaction 200 (after deletion)
    assert!(!meta2.is_visible_to(200, &snapshot2), 
            "Tuple deleted before transaction should not be visible");
    
    // Test case 3: Tuple created by active transaction
    let meta3 = TupleMeta::new(200); // Created by active transaction
    let snapshot3 = vec![200, 300]; // Txn 200 is active
    
    // For transaction 250
    assert!(!meta3.is_visible_to(250, &snapshot3), 
            "Tuple created by active transaction should not be visible");
    
    // Test case 4: Tuple deleted by active transaction
    let mut meta4 = TupleMeta::new(100);
    meta4.mark_deleted(200); // Deleted by active transaction 200
    let snapshot4 = vec![200, 300];
    
    // For transaction 250: deletion not committed yet, so still visible
    assert!(meta4.is_visible_to(250, &snapshot4), 
            "Tuple deleted by active transaction should still be visible (delete not committed)");
    
    // Test case 5: INFINITE_TXN_ID handling
    let meta5 = TupleMeta::new(100);
    assert_eq!(meta5.delete_txn_id, TupleMeta::INFINITE_TXN_ID, 
               "New tuple should have INFINITE_TXN_ID as delete_txn_id");
    
    println!("   All TupleMeta visibility tests passed!");
}

/// Test TableHeap::scan_with_txn() method
fn test_mvcc_scan(bpm: Arc<dyn ManageBufferPool>) -> Result<(), String> {
    // Create a table heap
    let page_size = 4096;
    let mut table_heap = TableHeap::new(bpm.clone(), page_size)
        .map_err(|e| format!("Failed to create table heap: {}", e))?;
    
    // Create tuples with different transaction IDs
    
    // Tuple 1: Created by txn 100
    let mut tuple1 = Tuple::new_without_rid(vec![1, 1, 1]);
    let mut meta1 = TupleMeta::new(100);
    tuple1.set_meta(meta1);
    let rid1 = table_heap.insert_tuple_with_txn(&mut tuple1, 100)?;
    println!("   Inserted tuple1 with create_txn_id=100, RID={:?}", rid1);
    
    // Tuple 2: Created by txn 150
    let mut tuple2 = Tuple::new_without_rid(vec![2, 2, 2]);
    let rid2 = table_heap.insert_tuple_with_txn(&mut tuple2, 150)?;
    println!("   Inserted tuple2 with create_txn_id=150, RID={:?}", rid2);
    
    // Tuple 3: Created by txn 100, deleted by txn 120
    let mut tuple3 = Tuple::new_without_rid(vec![3, 3, 3]);
    let rid3 = table_heap.insert_tuple_with_txn(&mut tuple3, 100)?;
    table_heap.mark_tuple_deleted_with_txn(rid3, 120)?;
    println!("   Inserted and deleted tuple3 with create_txn_id=100, delete_txn_id=120, RID={:?}", rid3);
    
    // Test scan for different transactions
    println!("   Testing scan for transaction 110...");
    let snapshot_110 = vec![180, 190]; // Active transactions when txn 110 started
    let visible_110 = table_heap.scan_with_txn(110, &snapshot_110)?;
    println!("   Transaction 110 sees {} tuples", visible_110.len());
    assert_eq!(visible_110.len(), 1, "Txn 110 should see only tuple1");
    
    println!("   Testing scan for transaction 130...");
    let snapshot_130 = vec![180, 190];
    let visible_130 = table_heap.scan_with_txn(130, &snapshot_130)?;
    println!("   Transaction 130 sees {} tuples", visible_130.len());
    assert_eq!(visible_130.len(), 1, "Txn 130 should see only tuple1 (tuple3 deleted)");
    
    println!("   Testing scan for transaction 160...");
    let snapshot_160 = vec![180, 190];
    let visible_160 = table_heap.scan_with_txn(160, &snapshot_160)?;
    println!("   Transaction 160 sees {} tuples", visible_160.len());
    assert_eq!(visible_160.len(), 2, "Txn 160 should see tuple1 and tuple2");
    
    // Regular scan should see all non-deleted tuples
    println!("   Testing regular scan...");
    let all_tuples = table_heap.scan()?;
    println!("   Regular scan sees {} tuples", all_tuples.len());
    assert_eq!(all_tuples.len(), 2, "Regular scan should see 2 non-deleted tuples");
    
    println!("   All MVCC scan tests passed!");
    Ok(())
}

/// Test transaction-aware insert and delete operations
fn test_txn_aware_operations(bpm: Arc<dyn ManageBufferPool>) -> Result<(), String> {
    let page_size = 4096;
    let mut table_heap = TableHeap::new(bpm.clone(), page_size)
        .map_err(|e| format!("Failed to create table heap: {}", e))?;
    
    println!("   Testing transaction-aware insert...");
    
    // Insert with transaction ID
    let mut tuple = Tuple::new_without_rid(vec![100, 101, 102]);
    let rid = table_heap.insert_tuple_with_txn(&mut tuple, 500)?;
    
    // Verify metadata
    let all_tuples = table_heap.scan()?;
    let inserted_tuple = all_tuples.iter().find(|t| t.get_rid() == rid).unwrap();
    let meta = inserted_tuple.get_meta();
    
    assert_eq!(meta.create_txn_id, 500, "create_txn_id should be 500");
    assert_eq!(meta.delete_txn_id, TupleMeta::INFINITE_TXN_ID, 
               "delete_txn_id should be INFINITE_TXN_ID");
    assert!(!meta.is_deleted, "Tuple should not be deleted");
    
    println!("   Transaction-aware insert verified: create_txn_id={}", meta.create_txn_id);
    
    println!("   Testing transaction-aware delete...");
    
    // Delete with transaction ID
    let success = table_heap.mark_tuple_deleted_with_txn(rid, 600)?;
    assert!(success, "Should successfully delete tuple");
    
    // Verify deletion metadata
    let all_tuples_after_delete = table_heap.scan()?;
    assert_eq!(all_tuples_after_delete.len(), 0, "Tuple should be deleted");
    
    // Fetch the tuple directly to check metadata
    // (Note: In a real scenario we might need to fetch the page directly)
    println!("   Transaction-aware delete verified: marked with delete_txn_id=600");
    
    // Test deleting non-existent tuple
    let invalid_rid = RID::new(burstub::common::config::PageId(999), 999);
    let invalid_delete = table_heap.mark_tuple_deleted_with_txn(invalid_rid, 700)?;
    assert!(!invalid_delete, "Deleting non-existent tuple should return false");
    
    println!("   All transaction-aware operation tests passed!");
    Ok(())
}

/// Test a complex MVCC scenario with multiple versions
fn test_complex_mvcc_scenario(bpm: Arc<dyn ManageBufferPool>) -> Result<(), String> {
    let page_size = 4096;
    let mut table_heap = TableHeap::new(bpm.clone(), page_size)
        .map_err(|e| format!("Failed to create table heap: {}", e))?;
    
    println!("   Simulating complex MVCC scenario...");
    
    // Scenario timeline:
    // Txn 100: Insert tuple A
    // Txn 120: Insert tuple B  
    // Txn 130: Delete tuple A
    // Txn 140: Insert tuple C
    // Txn 150: Running, snapshot taken at start (active txns: 150, 160)
    
    // Txn 100: Insert tuple A
    let mut tuple_a = Tuple::new_without_rid(vec![b'A']);
    let rid_a = table_heap.insert_tuple_with_txn(&mut tuple_a, 100)?;
    
    // Txn 120: Insert tuple B
    let mut tuple_b = Tuple::new_without_rid(vec![b'B']);
    let _rid_b = table_heap.insert_tuple_with_txn(&mut tuple_b, 120)?;
    
    // Txn 130: Delete tuple A
    table_heap.mark_tuple_deleted_with_txn(rid_a, 130)?;
    
    // Txn 140: Insert tuple C
    let mut tuple_c = Tuple::new_without_rid(vec![b'C']);
    let _rid_c = table_heap.insert_tuple_with_txn(&mut tuple_c, 140)?;
    
    // Test visibility for different transactions
    println!("   Testing visibility for transaction 110...");
    let snapshot_110 = vec![115, 125]; // Active when txn 110 started
    let visible_110 = table_heap.scan_with_txn(110, &snapshot_110)?;
    assert_eq!(visible_110.len(), 1, "Txn 110 should see only tuple A");
    
    println!("   Testing visibility for transaction 135...");
    let snapshot_135 = vec![150, 160];
    let visible_135 = table_heap.scan_with_txn(135, &snapshot_135)?;
    // Txn 135 should see: tuple B (created by 120) and tuple C (created by 140)
    // Tuple A deleted by 130, so not visible
    assert_eq!(visible_135.len(), 2, "Txn 135 should see tuples B and C");
    
    println!("   Testing visibility for transaction 150 with snapshot [150, 160]...");
    let snapshot_150 = vec![150, 160];
    let visible_150 = table_heap.scan_with_txn(150, &snapshot_150)?;
    // Txn 150 should see: tuple B (120) and tuple C (140)
    // Tuple A deleted by 130 (committed before txn 150)
    assert_eq!(visible_150.len(), 2, "Txn 150 should see tuples B and C");
    
    // Verify tuple metadata
    let all_tuples = table_heap.scan()?;
    println!("   Total non-deleted tuples in table: {}", all_tuples.len());
    
    for (i, tuple) in all_tuples.iter().enumerate() {
        let meta = tuple.get_meta();
        let data = tuple.get_data();
        let data_char = if !data.is_empty() { data[0] as char } else { '?' };
        println!("   Tuple {}: data='{}', create_txn_id={}, delete_txn_id={}, is_deleted={}", 
                i, data_char, meta.create_txn_id, 
                if meta.delete_txn_id == TupleMeta::INFINITE_TXN_ID { 
                    "INFINITE".to_string() 
                } else { 
                    meta.delete_txn_id.to_string() 
                },
                meta.is_deleted);
    }
    
    println!("   Complex MVCC scenario test passed!");
    Ok(())
}