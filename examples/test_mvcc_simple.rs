//! Simple MVCC test for debugging

use burstub::storage::table::tuple::TupleMeta;

fn main() {
    println!("=== Simple MVCC Test ===");
    
    // Test 1: Basic visibility
    let meta1 = TupleMeta::new(100); // Created by txn 100
    let snapshot1 = vec![115, 125]; // Active transactions when txn 110 started
    
    println!("Test 1: Tuple created by txn 100, snapshot [115, 125]");
    println!("  For txn 110: is_visible_to = {}", meta1.is_visible_to(110, &snapshot1));
    println!("  Expected: true (txn 100 committed before txn 110)");
    assert!(meta1.is_visible_to(110, &snapshot1));
    
    // Test 2: Tuple deleted later
    let mut meta2 = TupleMeta::new(100);
    meta2.mark_deleted(130); // Deleted by txn 130 (after txn 110)
    
    println!("\nTest 2: Tuple created by txn 100, deleted by txn 130, snapshot [115, 125]");
    println!("  For txn 110: is_visible_to = {}", meta2.is_visible_to(110, &snapshot1));
    println!("  Expected: true (delete at txn 130 happens after txn 110)");
    println!("  create_txn_id={}, delete_txn_id={}, is_deleted={}", 
             meta2.create_txn_id, meta2.delete_txn_id, meta2.is_deleted);
    println!("  snapshot contains delete_txn_id: {}", snapshot1.contains(&meta2.delete_txn_id));
    println!("  delete_txn_id <= txn_id: {} <= {} = {}", 
             meta2.delete_txn_id, 110, meta2.delete_txn_id <= 110);
    
    // Calculate deleted_by_committed manually
    let deleted_by_committed = !snapshot1.contains(&meta2.delete_txn_id) && 
                               meta2.delete_txn_id <= 110 &&
                               meta2.delete_txn_id != TupleMeta::INFINITE_TXN_ID;
    println!("  deleted_by_committed = {}", deleted_by_committed);
    println!("  create_txn_id <= txn_id: {} <= {} = {}", 
             meta2.create_txn_id, 110, meta2.create_txn_id <= 110);
    
    let result = meta2.is_visible_to(110, &snapshot1);
    println!("  Actual result: {}", result);
    
    // This might fail - let's see
    if !result {
        println!("  WARNING: Tuple not visible to txn 110 - this might be the bug!");
    }
    
    // Test 3: What the test expects
    println!("\nTest 3: What the complex scenario test expects...");
    println!("In complex test, txn 110 should see tuple A (created by 100)");
    println!("Even though it was later deleted by txn 130");
    
    println!("\n=== Simple test completed ===");
}