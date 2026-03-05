//! Test Query Optimizer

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
    planner::Plan,
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
    concurrency::transaction_manager::TransactionManager,
};

fn main() -> Result<(), String> {
    println!("=== Testing Query Optimizer ===");
    
    // Create components
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    let catalog = Arc::new(Catalog::new(bpm.clone(), None, None));
    let table_manager = Arc::new(TableManager::new(catalog.clone(), bpm.clone()));
    let txnm = Arc::new(TransactionManager::new(None));
    
    // Create execution engine (now includes optimizer)
    let execution_engine = ExecutionEngine::new(
        bpm.clone(),
        txnm.clone(),
        catalog.clone(),
        table_manager.clone(),
    );
    
    // Create a table
    println!("Creating table 'optimizer_test'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
        ("age".to_string(), "INT".to_string()),
    ];
    
    match table_manager.create_table("optimizer_test", columns) {
        Ok(_) => println!("Table 'optimizer_test' created successfully"),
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
        vec!["3".to_string(), "Charlie".to_string(), "35".to_string()],
    ];
    
    for row in test_data {
        match table_manager.insert("optimizer_test", row) {
            Ok(row_id) => println!("  Inserted row with ID: {}", row_id),
            Err(e) => eprintln!("  Failed to insert row: {}", e),
        }
    }
    
    // Test 1: Create a plan with Filter(SeqScan) where filter is "true"
    println!("\n--- Test 1: Filter with predicate 'true' (should trigger optimizer) ---");
    
    // Create plan: Filter(SeqScan)
    let seq_scan = SeqScanPlanNode::new("optimizer_test".to_string());
    let filter = FilterPlanNode::new("true".to_string())
        .with_child(Box::new(seq_scan));
    
    // Wrap in Plan enum
    let plan = Plan::Filter(filter);
    
    // Execute with optimization
    println!("Executing plan with optimizer...");
    match execution_engine.execute_plan(plan) {
        Ok(results) => {
            println!("Query executed successfully");
            println!("Found {} rows:", results.len());
            for (i, tuple) in results.iter().enumerate() {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  Row {}: {}", i, data);
            }
        }
        Err(e) => eprintln!("Execution failed: {}", e),
    }
    
    // Test 2: Create a plan with Filter(SeqScan) where filter is "age > 30"
    println!("\n--- Test 2: Filter with predicate 'age > 30' ---");
    
    let seq_scan2 = SeqScanPlanNode::new("optimizer_test".to_string());
    let filter2 = FilterPlanNode::new("age > 30".to_string())
        .with_child(Box::new(seq_scan2));
    
    let plan2 = Plan::Filter(filter2);
    
    println!("Executing plan with optimizer...");
    match execution_engine.execute_plan(plan2) {
        Ok(results) => {
            println!("Query executed successfully");
            println!("Found {} rows:", results.len());
            for (i, tuple) in results.iter().enumerate() {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  Row {}: {}", i, data);
            }
        }
        Err(e) => eprintln!("Execution failed: {}", e),
    }
    
    // Test 3: Simple SeqScan (no filter)
    println!("\n--- Test 3: Simple SeqScan without filter ---");
    
    let seq_scan3 = SeqScanPlanNode::new("optimizer_test".to_string());
    let plan3 = Plan::SeqScan(seq_scan3);
    
    println!("Executing plan with optimizer...");
    match execution_engine.execute_plan(plan3) {
        Ok(results) => {
            println!("Query executed successfully");
            println!("Found {} rows:", results.len());
            for (i, tuple) in results.iter().enumerate() {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  Row {}: {}", i, data);
            }
        }
        Err(e) => eprintln!("Execution failed: {}", e),
    }
    
    println!("\n=== Optimizer Test Complete ===");
    Ok(())
}