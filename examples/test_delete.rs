//! Test DeleteExecutor

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    catalog::table_manager::TableManager,
    execution::{
        execution_engine::ExecutionEngine,
        plans::dml_plan::DeletePlanNode,
        plans::seq_scan_plan::SeqScanPlanNode,
    },
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
    concurrency::transaction_manager::TransactionManager,
};

fn main() -> Result<(), String> {
    println!("=== Testing DeleteExecutor ===");
    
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
    println!("Creating table 'delete_test'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
        ("age".to_string(), "INT".to_string()),
    ];
    
    match table_manager.create_table("delete_test", columns) {
        Ok(_) => println!("Table 'delete_test' created successfully"),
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
        match table_manager.insert("delete_test", row) {
            Ok(row_id) => println!("  Inserted row with ID: {}", row_id),
            Err(e) => eprintln!("  Failed to insert row: {}", e),
        }
    }
    
    // First, scan to show all rows
    println!("\n--- Before DELETE ---");
    let scan_plan = SeqScanPlanNode::new("delete_test".to_string());
    match execution_engine.execute(&scan_plan) {
        Ok(results) => {
            println!("Found {} rows:", results.len());
            for (i, tuple) in results.iter().enumerate() {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  Row {}: {}", i, data);
            }
        }
        Err(e) => eprintln!("Scan failed: {}", e),
    }
    
    // Execute DELETE (all rows)
    println!("\n--- Executing DELETE ---");
    let delete_plan = DeletePlanNode::new("delete_test".to_string());
    match execution_engine.execute(&delete_plan) {
        Ok(results) => {
            println!("DELETE executed, results:");
            for tuple in results {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  {}", data);
            }
        }
        Err(e) => eprintln!("DELETE failed: {}", e),
    }
    
    // Scan again to verify deletion
    println!("\n--- After DELETE ---");
    match execution_engine.execute(&scan_plan) {
        Ok(results) => {
            println!("Found {} rows:", results.len());
            for (i, tuple) in results.iter().enumerate() {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  Row {}: {}", i, data);
            }
            
            if results.is_empty() {
                println!("✓ All rows deleted successfully!");
            } else {
                println!("✗ Some rows still remain!");
            }
        }
        Err(e) => eprintln!("Scan failed: {}", e),
    }
    
    println!("\n=== Test Complete ===");
    Ok(())
}