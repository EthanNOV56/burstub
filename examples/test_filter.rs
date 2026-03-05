//! Test FilterExecutor

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    catalog::table_manager::TableManager,
    execution::{
        execution_engine::ExecutionEngine,
        plans::seq_scan_plan::SeqScanPlanNode,
        plans::filter_plan::FilterPlanNode,
    },
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
    concurrency::transaction_manager::TransactionManager,
};

fn main() -> Result<(), String> {
    println!("=== Testing FilterExecutor ===");
    
    // Create components
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    let catalog = Arc::new(Catalog::new(bpm.clone(), None, None));
    let table_manager = Arc::new(TableManager::new(catalog.clone(), bpm.clone()));
    let txnm = Arc::new(TransactionManager::new(None));
    
    // Create execution engine
    let execution_engine = ExecutionEngine::new(
        bpm.clone(),
        txnm.clone(),
        catalog.clone(),
        table_manager.clone(),
    );
    
    // Create a table
    println!("Creating table 'filter_test'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
        ("age".to_string(), "INT".to_string()),
    ];
    
    match table_manager.create_table("filter_test", columns) {
        Ok(_) => println!("Table 'filter_test' created successfully"),
        Err(e) => {
            eprintln!("Failed to create table: {}", e);
            return Err(e);
        }
    }
    
    // Insert test data
    println!("\nInserting test data...");
    let test_data = vec![
        vec!["1".to_string(), "Alice".to_string(), "25".to_string()],
        vec!["2".to_string(), "Bob".to_string(), "30".to_string()],
        vec!["3".to_string(), "Charlie".to_string(), "25".to_string()],
        vec!["4".to_string(), "David".to_string(), "35".to_string()],
    ];
    
    for row in test_data {
        match table_manager.insert("filter_test", row) {
            Ok(row_id) => println!("  Inserted row with ID: {}", row_id),
            Err(e) => eprintln!("  Failed to insert row: {}", e),
        }
    }
    
    // Test 1: Sequential scan without filter
    println!("\n--- Test 1