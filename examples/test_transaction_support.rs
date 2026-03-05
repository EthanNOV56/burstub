//! Test Transaction Support

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    catalog::table_manager::TableManager,
    concurrency::{
        lock_manager::LockManager,
        transaction::{IsolationLevel, TransactionState},
        transaction_manager::{ManageTransaction, TransactionManager},
    },
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
};

fn main() -> Result<(), String> {
    println!("=== Testing Transaction Support ===");
    
    // Create components
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    let catalog = Arc::new(Catalog::new(bpm.clone(), None, None));
    let table_manager = Arc::new(TableManager::new(catalog.clone(), bpm.clone()));
    
    // Create lock manager and transaction manager
    let lock_manager = Arc::new(LockManager::new());
    let txnm = Arc::new(TransactionManager::new(Some(lock_manager.clone())));
    
    // Test 1: Basic transaction lifecycle
    println!("\n1. Testing basic transaction lifecycle...");
    
    let txn1 = txnm.begin(Some(IsolationLevel::ReadCommitted));
    println!("   Transaction {} started with state: {:?}", 
             txn1.get_transaction_id_human_readable(),
             txn1.get_transaction_state());
    
    assert_eq!(txn1.get_transaction_state(), TransactionState::Running);
    
    // Test 2: Multiple transactions
    println!("\n2. Testing multiple transactions...");
    
    let txn2 = txnm.begin(Some(IsolationLevel::SnapshotIsolation));
    let txn3 = txnm.begin(Some(IsolationLevel::Serializable));
    
    println!("   Transaction {} started with isolation: {:?}", 
             txn2.get_transaction_id_human_readable(),
             IsolationLevel::SnapshotIsolation);
    println!("   Transaction {} started with isolation: {:?}", 
             txn3.get_transaction_id_human_readable(),
             IsolationLevel::Serializable);
    
    // Check active transaction count
    println!("   Active transactions count: {}", txnm.active_count());
    let active_ids = txnm.active_txn_ids();
    println!("   Active transaction IDs: {:?}", active_ids.iter().map(|id| id.0).collect::<Vec<_>>());
    
    // Test 3: Commit a transaction
    println!("\n3. Testing transaction commit...");
    
    match txnm.commit(txn1) {
        Ok(_) => println!("   Transaction committed successfully"),
        Err(e) => println!("   Failed to commit transaction: {}", e),
    }
    
    println!("   Active transactions after commit: {}", txnm.active_count());
    
    // Test 4: Create a table within a transaction
    println!("\n4. Testing table creation within transaction...");
    
    let txn4 = txnm.begin(None); // Default isolation level
    println!("   Transaction {} started for table creation", txn4.get_transaction_id_human_readable());
    
    // Create a table within transaction
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
    ];
    
    match table_manager.create_table_with_txn("test_table", columns, Some(txn4.as_ref())) {
        Ok(_) => println!("   Table 'test_table' created successfully within transaction"),
        Err(e) => println!("   Failed to create table: {}", e),
    }
    
    // Commit the transaction
    match txnm.commit(txn4.clone()) {
        Ok(_) => println!("   Transaction committed, table should be persisted"),
        Err(e) => println!("   Failed to commit transaction: {}", e),
    }
    
    // Notify TableManager about transaction commit
    match table_manager.commit_transaction(txn4.as_ref()) {
        Ok(_) => println!("   TableManager notified of transaction commit"),
        Err(e) => println!("   Failed to notify TableManager: {}", e),
    }
    
    // Verify table exists after commit
    let tables = table_manager.list_tables();
    if tables.contains(&"test_table".to_string()) {
        println!("   Table 'test_table' exists after transaction commit");
    } else {
        println!("   Table 'test_table' does not exist after transaction commit");
    }
    
    // Test 5: Abort a transaction
    println!("\n5. Testing transaction abort...");
    
    let txn5 = txnm.begin(None);
    println!("   Transaction {} started for abort test", txn5.get_transaction_id_human_readable());
    
    // Try to create another table within transaction
    let columns2 = vec![
        ("id".to_string(), "INT".to_string()),
        ("value".to_string(), "TEXT".to_string()),
    ];
    
    match table_manager.create_table_with_txn("abort_table", columns2, Some(txn5.as_ref())) {
        Ok(_) => println!("   Table 'abort_table' created within transaction"),
        Err(e) => println!("   Failed to create table: {}", e),
    }
    
    // Abort the transaction
    match txnm.abort(txn5.clone()) {
        Ok(_) => println!("   Transaction aborted successfully"),
        Err(e) => println!("   Failed to abort transaction: {}", e),
    }
    
    // Notify TableManager about transaction abort (rollback)
    match table_manager.abort_transaction(txn5.as_ref()) {
        Ok(_) => println!("   TableManager notified of transaction abort (rollback initiated)"),
        Err(e) => println!("   Failed to notify TableManager: {}", e),
    }
    
    // Verify table does NOT exist after abort
    let tables_after_abort = table_manager.list_tables();
    if tables_after_abort.contains(&"abort_table".to_string()) {
        println!("   ERROR: Table 'abort_table' exists after transaction abort (should not)");
    } else {
        println!("   Table 'abort_table' does not exist after transaction abort (correct)");
    }
    
    // Test 6: Different isolation levels
    println!("\n6. Testing different isolation levels...");
    
    let isolation_levels = vec![
        IsolationLevel::ReadUncommitted,
        IsolationLevel::ReadCommitted,
        IsolationLevel::RepeatableRead,
        IsolationLevel::SnapshotIsolation,
        IsolationLevel::Serializable,
    ];
    
    for isolation_level in isolation_levels {
        let txn = txnm.begin(Some(isolation_level));
        println!("   Transaction {} started with isolation: {:?}", 
                 txn.get_transaction_id_human_readable(),
                 isolation_level);
        
        // Commit immediately
        let _ = txnm.commit(txn);
    }
    
    // Test 7: Final state check
    println!("\n7. Final state check...");
    println!("   Final active transaction count: {}", txnm.active_count());
    println!("   All tables: {:?}", table_manager.list_tables());
    
    println!("\n=== Transaction Support Test Complete ===");
    
    // Note: This test verifies the basic transaction lifecycle.
    // In a real implementation, we would also test:
    // 1. Lock acquisition and release
    // 2. Transaction isolation semantics
    // 3. Concurrent transaction conflicts
    // 4. Rollback of modifications on abort
    
    Ok(())
}