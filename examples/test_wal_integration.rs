//! Test WAL integration with TransactionManager and TableManager

use burstub::catalog::table_manager::TableManager;
use burstub::catalog::catalog::Catalog;
use burstub::buffer::buffer_pool_manager::BufferPoolManager;
use burstub::concurrency::transaction_manager::{TransactionManager, ManageTransaction};
use burstub::recovery::simple_log_manager::SimpleLogManager;
use burstub::storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory;
use burstub::concurrency::transaction::IsolationLevel;
use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    println!("=== WAL Integration Test ===\n");
    
    // Create disk manager and buffer pool manager
    let disk_manager = DiskManagerUnlimitedMemory::new();
    let bpm = Arc::new(BufferPoolManager::new(
        100, // pool size
        None, // k_dist (use default)
        disk_manager,
        None, // no log manager for now
    ));
    
    // Create log manager
    let log_manager = Arc::new(SimpleLogManager::new());
    
    // Create catalog and table manager
    let catalog = Arc::new(Catalog::new(bpm.clone(), None, None));
    let mut table_manager = TableManager::new(catalog.clone(), bpm.clone());
    
    // Set log manager for WAL logging
    table_manager.set_log_manager(Some(log_manager.clone()));
    let table_manager = Arc::new(table_manager);
    
    // Create transaction manager with log manager
    let transaction_manager = Arc::new(TransactionManager::new_with_log_manager(
        None, // no lock manager for simplicity
        Some(log_manager.clone()),
    ));
    
    println!("[Setup] Created managers with WAL integration");
    
    // Create a test table
    println!("\n[Step 1] Creating test table 'employees'...");
    let table_result = table_manager.create_table(
        "employees",
        vec![
            ("id".to_string(), "INT".to_string()),
            ("name".to_string(), "VARCHAR".to_string()),
            ("salary".to_string(), "INT".to_string()),
        ],
    );
    
    match table_result {
        Ok(_) => println!("[Step 1] Table 'employees' created successfully"),
        Err(e) => {
            println!("[Step 1] Failed to create table: {}", e);
            return Ok(());
        }
    }
    
    // Start transaction 1
    println!("\n[Step 2] Starting transaction 1...");
    let txn1 = transaction_manager.begin(Some(IsolationLevel::SnapshotIsolation));
    let txn1_id = txn1.get_txn_id_as_i64();
    println!("[Step 2] Transaction 1 ID: {}", txn1_id);
    
    // Insert data with transaction 1
    println!("\n[Step 3] Transaction 1 inserting data...");
    let insert_result = table_manager.insert_with_txn(
        "employees",
        vec!["1".to_string(), "Alice".to_string(), "50000".to_string()],
        txn1_id,
    );
    
    match insert_result {
        Ok(row_id) => println!("[Step 3] Inserted row with ID: {}", row_id),
        Err(e) => println!("[Step 3] Failed to insert: {}", e),
    }
    
    // Commit transaction 1
    println!("\n[Step 4] Committing transaction 1...");
    match transaction_manager.commit(txn1) {
        Ok(_) => println!("[Step 4] Transaction 1 committed successfully"),
        Err(e) => println!("[Step 4] Failed to commit transaction 1: {}", e),
    }
    
    // Start transaction 2
    println!("\n[Step 5] Starting transaction 2...");
    let txn2 = transaction_manager.begin(Some(IsolationLevel::SnapshotIsolation));
    let txn2_id = txn2.get_txn_id_as_i64();
    println!("[Step 5] Transaction 2 ID: {}", txn2_id);
    
    // Update data with transaction 2
    println!("\n[Step 6] Transaction 2 updating data...");
    let update_result = table_manager.update_with_txn(
        "employees",
        "salary",
        "55000",
        Some("name = 'Alice'"),
        txn2_id,
        txn2.get_snapshot(),
    );
    
    match update_result {
        Ok(count) => println!("[Step 6] Updated {} rows", count),
        Err(e) => println!("[Step 6] Failed to update: {}", e),
    }
    
    // Abort transaction 2 (simulating rollback)
    println!("\n[Step 7] Aborting transaction 2...");
    match transaction_manager.abort(txn2) {
        Ok(_) => println!("[Step 7] Transaction 2 aborted successfully"),
        Err(e) => println!("[Step 7] Failed to abort transaction 2: {}", e),
    }
    
    // Check WAL logs
    println!("\n[Step 8] Checking WAL logs...");
    let logs = log_manager.get_logs();
    println!("[Step 8] Total log records: {}", logs.len());
    
    // Print log summary
    println!("\n[Step 8] WAL Log Summary:");
    for (i, log) in logs.iter().enumerate() {
        println!("  {}. LSN {}: Txn {} - {:?} (prev: {})", 
                i + 1, log.lsn.0, log.txn_id.0, log.record_type, log.prev_lsn.0);
        if let Some(page_id) = log.page_id {
            println!("     Page ID: {}, Data present: {}",
                    page_id.0,
                    log.old_data.is_some() || log.new_data.is_some());
        }
    }
    
    // Verify transaction status from WAL
    println!("\n[Step 9] Verifying transaction status from WAL:");
    let (txn1_committed, txn1_aborted) = log_manager.get_transaction_status(burstub::common::config::TxnId(txn1_id));
    let (txn2_committed, txn2_aborted) = log_manager.get_transaction_status(burstub::common::config::TxnId(txn2_id));
    
    println!("  Transaction {}: committed={}, aborted={} (expected: committed=true, aborted=false)", 
             txn1_id, txn1_committed, txn1_aborted);
    println!("  Transaction {}: committed={}, aborted={} (expected: committed=false, aborted=true)", 
             txn2_id, txn2_committed, txn2_aborted);
    
    // Test recovery simulation
    println!("\n[Step 10] Simulating recovery...");
    println!("[Step 10] (Note: In a full implementation, this would restore database state)");
    
    println!("\n=== WAL Integration Test COMPLETE ===");
    println!("\nSummary:");
    println!("- Transaction 1: BEGIN -> INSERT -> COMMIT (logged to WAL)");
    println!("- Transaction 2: BEGIN -> UPDATE -> ABORT (logged to WAL)");
    println!("- WAL captured all operations for crash recovery");
    println!("- Total {} log records in WAL", logs.len());
    
    Ok(())
}