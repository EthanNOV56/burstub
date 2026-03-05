//! Test MVCC integration with TableManager and TransactionManager

use burstub::catalog::table_manager::TableManager;
use burstub::catalog::catalog::Catalog;
use burstub::buffer::buffer_pool_manager::BufferPoolManager;
use burstub::concurrency::transaction_manager::{TransactionManager, ManageTransaction};
use burstub::storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory;
use burstub::concurrency::transaction::IsolationLevel;
use std::sync::Arc;

// Helper function to convert TableManager's String errors to anyhow::Error
fn table_result<T>(result: Result<T, String>) -> anyhow::Result<T> {
    result.map_err(|e| anyhow::anyhow!(e))
}

// Helper function to convert TransactionManager's String errors to anyhow::Error
fn txn_result(result: Result<(), String>) -> anyhow::Result<()> {
    result.map_err(|e| anyhow::anyhow!(e))
}

fn main() -> anyhow::Result<()> {
    println!("=== Testing MVCC Integration ===");
    
    // Create disk manager and buffer pool manager
    let disk_manager = DiskManagerUnlimitedMemory::new();
    let bpm = Arc::new(BufferPoolManager::new(
        100, // pool size
        None, // k_dist (use default)
        disk_manager,
        None, // no log manager for now
    ));
    
    // Create catalog and table manager
    let catalog = Arc::new(Catalog::new(bpm.clone(), None, None));
    let table_manager = Arc::new(TableManager::new(catalog.clone(), bpm.clone()));
    
    // Create transaction manager (no lock manager for now)
    let transaction_manager = Arc::new(TransactionManager::new(None));
    
    // Create a test table
    println!("\n[Test] Creating test table 'users'...");
    table_result(table_manager.create_table(
        "users",
        vec![
            ("id".to_string(), "INT".to_string()),
            ("name".to_string(), "VARCHAR".to_string()),
            ("age".to_string(), "INT".to_string()),
        ],
    ))?;
    
    println!("[Test] Table 'users' created successfully");
    
    // Start transaction 1
    println!("\n[Test] Starting transaction 1...");
    let txn1 = transaction_manager.begin(Some(IsolationLevel::SnapshotIsolation));
    let txn1_id = txn1.get_txn_id_as_i64();
    let txn1_snapshot = txn1.get_snapshot();
    println!("[Test] Transaction 1 ID: {}, Snapshot: {:?}", txn1_id, txn1_snapshot);
    
    // Insert data with transaction 1
    println!("\n[Test] Transaction 1 inserting data...");
    let row_id1 = table_result(table_manager.insert_with_txn("users", 
        vec!["1".to_string(), "Alice".to_string(), "30".to_string()], 
        txn1_id))?;
    println!("[Test] Transaction 1 inserted row with ID: {}", row_id1);
    
    // Start transaction 2 (should not see transaction 1's uncommitted data)
    println!("\n[Test] Starting transaction 2...");
    let txn2 = transaction_manager.begin(Some(IsolationLevel::SnapshotIsolation));
    let txn2_id = txn2.get_txn_id_as_i64();
    let txn2_snapshot = txn2.get_snapshot();
    println!("[Test] Transaction 2 ID: {}, Snapshot: {:?}", txn2_id, txn2_snapshot);
    
    // Transaction 2 should not see transaction 1's uncommitted insert
    println!("\n[Test] Transaction 2 selecting data (should not see uncommitted data)...");
    let txn2_rows = table_result(table_manager.select_with_txn("users", txn2_id, txn2_snapshot))?;
    println!("[Test] Transaction 2 sees {} rows (should be 0)", txn2_rows.len());
    
    // Commit transaction 1
    println!("\n[Test] Committing transaction 1...");
    txn_result(transaction_manager.commit(txn1))?;
    
    // Transaction 2 should now see committed data (depends on snapshot isolation)
    println!("\n[Test] Transaction 2 selecting data after commit...");
    let txn2_rows_after = table_result(table_manager.select_with_txn("users", txn2_id, txn2_snapshot))?;
    println!("[Test] Transaction 2 sees {} rows after commit", txn2_rows_after.len());
    
    // In snapshot isolation, transaction 2 should see snapshot at start (0 rows)
    // In read committed, it would see 1 row
    
    // Start transaction 3 (should see committed data)
    println!("\n[Test] Starting transaction 3...");
    let txn3 = transaction_manager.begin(Some(IsolationLevel::SnapshotIsolation));
    let txn3_id = txn3.get_txn_id_as_i64();
    let txn3_snapshot = txn3.get_snapshot();
    println!("[Test] Transaction 3 ID: {}, Snapshot: {:?}", txn3_id, txn3_snapshot);
    
    // Transaction 3 should see committed data
    println!("\n[Test] Transaction 3 selecting data (should see committed data)...");
    let txn3_rows = table_result(table_manager.select_with_txn("users", txn3_id, txn3_snapshot))?;
    println!("[Test] Transaction 3 sees {} rows (should be 1)", txn3_rows.len());
    
    if txn3_rows.len() == 1 {
        println!("[Test] Transaction 3 row data: {:?}", txn3_rows[0]);
    }
    
    // Test update with transaction
    println!("\n[Test] Transaction 3 updating age to 31...");
    let updated_count = table_result(table_manager.update_with_txn(
        "users", 
        "age", 
        "31", 
        Some("name = 'Alice'"), 
        txn3_id, 
        txn3_snapshot
    ))?;
    println!("[Test] Transaction 3 updated {} rows", updated_count);
    
    // Verify update
    let txn3_rows_after_update = table_result(table_manager.select_with_txn("users", txn3_id, txn3_snapshot))?;
    println!("[Test] Transaction 3 sees {} rows after update", txn3_rows_after_update.len());
    if !txn3_rows_after_update.is_empty() {
        println!("[Test] Updated row data: {:?}", txn3_rows_after_update[0]);
    }
    
    // Test delete with transaction
    println!("\n[Test] Transaction 3 deleting row...");
    let deleted_count = table_result(table_manager.delete_with_txn(
        "users", 
        Some("name = 'Alice'"), 
        txn3_id, 
        txn3_snapshot
    ))?;
    println!("[Test] Transaction 3 deleted {} rows", deleted_count);
    
    // Commit transaction 3
    println!("\n[Test] Committing transaction 3...");
    txn_result(transaction_manager.commit(txn3))?;
    
    // Start transaction 4 to verify final state
    println!("\n[Test] Starting transaction 4...");
    let txn4 = transaction_manager.begin(Some(IsolationLevel::SnapshotIsolation));
    let txn4_id = txn4.get_txn_id_as_i64();
    let txn4_snapshot = txn4.get_snapshot();
    
    // Transaction 4 should see empty table (Alice deleted)
    println!("\n[Test] Transaction 4 selecting final data...");
    let txn4_rows = table_result(table_manager.select_with_txn("users", txn4_id, txn4_snapshot))?;
    println!("[Test] Transaction 4 sees {} rows (should be 0)", txn4_rows.len());
    
    // Test regular (non-transaction) operations still work
    println!("\n[Test] Testing regular (non-transaction) insert...");
    let regular_row_id = table_result(table_manager.insert("users", 
        vec!["2".to_string(), "Bob".to_string(), "25".to_string()]))?;
    println!("[Test] Regular insert row ID: {}", regular_row_id);
    
    let regular_rows = table_result(table_manager.select("users"))?;
    println!("[Test] Regular select sees {} rows (should be 1)", regular_rows.len());
    
    // Clean up
    println!("\n[Test] Dropping table...");
    table_result(table_manager.drop_table("users"))?;
    
    println!("\n=== MVCC Integration Test COMPLETE ===");
    Ok(())
}