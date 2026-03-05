//! Test executors implementation

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    catalog::table_manager::TableManager,
    execution::{
        execution_engine::ExecutionEngine,
        plans::seq_scan_plan::SeqScanPlanNode,
        plans::dml_plan::InsertPlanNode,
    },
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
    concurrency::transaction_manager::TransactionManager,
};

fn main() -> Result<(), String> {
    println!("=== Testing Executors ===");
    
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
    println!("Creating table 'test_table'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
    ];
    
    match table_manager.create_table("test_table", columns) {
        Ok(_) => println!("Table 'test_table' created successfully"),
        Err(e) => {
            eprintln!("Failed to create table: {}", e);
            return Err(e);
        }
    }
    
    // Test InsertExecutor
    println!("\n--- Testing InsertExecutor ---");
    let insert_values = vec![
        vec!["1".to_string(), "Alice".to_string()],
        vec!["2".to_string(), "Bob".to_string()],
    ];
    
    let insert_plan = InsertPlanNode::new("test_table".to_string(), insert_values);
    
    println!("Executing INSERT plan...");
    match execution_engine.execute(&insert_plan) {
        Ok(results) => {
            println!("INSERT executed successfully");
            println!("Number of result tuples: {}", results.len());
            for (i, tuple) in results.iter().enumerate() {
                if let Ok(str_result) = String::from_utf8(tuple.data.clone()) {
                    println!("  Result {}: {}", i, str_result);
                }
            }
        }
        Err(e) => {
            eprintln!("INSERT execution failed: {}", e);
            return Err(e);
        }
    }
    
    // Test SeqScanExecutor
    println!("\n--- Testing SeqScanExecutor ---");
    let scan_plan = SeqScanPlanNode::new("test_table".to_string());
    
    println!("Executing SCAN plan...");
    match execution_engine.execute(&scan_plan) {
        Ok(results) => {
            println!("SCAN executed successfully");
            println!("Number of tuples retrieved: {}", results.len());
            for (i, tuple) in results.iter().enumerate() {
                if let Ok(str_result) = String::from_utf8(tuple.data.clone()) {
                    println!("  Tuple {}: {}", i, str_result);
                }
            }
        }
        Err(e) => {
            eprintln!("SCAN execution failed: {}", e);
            return Err(e);
        }
    }
    
    println!("\n=== Test Complete ===");
    Ok(())
}