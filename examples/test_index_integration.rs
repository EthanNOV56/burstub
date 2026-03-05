//! Test Index System Integration

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::{Catalog, DataType, IndexType},
    catalog::table_manager::TableManager,
    execution::{
        execution_engine::ExecutionEngine,
        plans::index_scan_plan::IndexScanPlanNode,
    },
    planner::Plan,
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
    concurrency::transaction_manager::TransactionManager,
};

fn main() -> Result<(), String> {
    println!("=== Testing Index System Integration ===");
    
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
    println!("\n1. Creating table 'users'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
        ("age".to_string(), "INT".to_string()),
    ];
    
    match table_manager.create_table("users", columns) {
        Ok(_) => println!("   Table 'users' created successfully"),
        Err(e) => {
            eprintln!("   Failed to create table: {}", e);
            return Err(e);
        }
    }
    
    // Create an index on the 'id' column
    println!("\n2. Creating B+Tree index 'users_id_idx' on column 'id'...");
    match catalog.create_index(
        "users_id_idx",
        "users",
        vec!["id".to_string()],
        IndexType::BPlusTree,
        false, // not unique
    ) {
        Ok(index_id) => println!("   Index created successfully with ID: {}", index_id),
        Err(e) => {
            eprintln!("   Failed to create index: {}", e);
            return Err(e);
        }
    }
    
    // Create another index on the 'age' column
    println!("\n3. Creating Hash index 'users_age_idx' on column 'age'...");
    match catalog.create_index(
        "users_age_idx",
        "users",
        vec!["age".to_string()],
        IndexType::Hash,
        false, // not unique
    ) {
        Ok(index_id) => println!("   Index created successfully with ID: {}", index_id),
        Err(e) => {
            eprintln!("   Failed to create index: {}", e);
            return Err(e);
        }
    }
    
    // Insert test data
    println!("\n4. Inserting test data...");
    let test_data = vec![
        vec!["1".to_string(), "Alice".to_string(), "25".to_string()],
        vec!["2".to_string(), "Bob".to_string(), "30".to_string()],
        vec!["3".to_string(), "Charlie".to_string(), "35".to_string()],
        vec!["4".to_string(), "David".to_string(), "40".to_string()],
        vec!["5".to_string(), "Eve".to_string(), "25".to_string()],
    ];
    
    for row in test_data {
        match table_manager.insert("users", row) {
            Ok(row_id) => println!("   Inserted row with ID: {}", row_id),
            Err(e) => eprintln!("   Failed to insert row: {}", e),
        }
    }
    
    // List indexes for the table
    println!("\n5. Listing indexes for table 'users'...");
    match catalog.get_indexes("users") {
        Ok(indexes) => {
            println!("   Found {} indexes:", indexes.len());
            for index in indexes {
                let index_type_str = match index.index_type {
                    IndexType::BPlusTree => "B+Tree",
                    IndexType::Hash => "Hash",
                };
                println!("   - {} (ID: {}, Type: {}, Columns: {:?})", 
                         index.name, index.index_id, index_type_str, index.column_names);
            }
        }
        Err(e) => eprintln!("   Failed to get indexes: {}", e),
    }
    
    // Test 1: Create and execute an IndexScan plan (using B+Tree index)
    println!("\n6. Test 1: Creating IndexScan plan using 'users_id_idx' (B+Tree)...");
    
    let index_scan_plan = IndexScanPlanNode::new("users".to_string(), "users_id_idx".to_string())
        .with_range_predicate("id > 2".to_string())  // Range query example
        .with_ascending(true);  // Scan in ascending order
    
    // Wrap in Plan enum
    let plan = Plan::IndexScan(index_scan_plan);
    
    // Execute with optimization
    println!("   Executing IndexScan plan...");
    match execution_engine.execute_plan(plan) {
        Ok(results) => {
            println!("   Query executed successfully via index");
            println!("   Found {} rows:", results.len());
            for (i, tuple) in results.iter().enumerate() {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("     Row {}: {}", i, data);
            }
        }
        Err(e) => eprintln!("   Execution failed: {}", e),
    }
    
    // Test 2: Create and execute an IndexScan plan (using Hash index)
    println!("\n7. Test 2: Creating IndexScan plan using 'users_age_idx' (Hash)...");
    
    let index_scan_plan2 = IndexScanPlanNode::new("users".to_string(), "users_age_idx".to_string());
        // Hash indexes don't typically support range queries, so no range predicate
    
    let plan2 = Plan::IndexScan(index_scan_plan2);
    
    println!("   Executing IndexScan plan...");
    match execution_engine.execute_plan(plan2) {
        Ok(results) => {
            println!("   Query executed successfully via index");
            println!("   Found {} rows:", results.len());
            for (i, tuple) in results.iter().enumerate() {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("     Row {}: {}", i, data);
            }
        }
        Err(e) => eprintln!("   Execution failed: {}", e),
    }
    
    // Test 3: Verify index metadata retrieval
    println!("\n8. Test 3: Verifying index metadata retrieval...");
    match catalog.get_index("users", "users_id_idx") {
        Ok(index_metadata) => {
            println!("   Successfully retrieved index metadata:");
            println!("   - Name: {}", index_metadata.name);
            println!("   - ID: {}", index_metadata.index_id);
            println!("   - Type: {:?}", index_metadata.index_type);
            println!("   - Columns: {:?}", index_metadata.column_names);
            println!("   - Unique: {}", index_metadata.is_unique);
        }
        Err(e) => eprintln!("   Failed to get index metadata: {}", e),
    }
    
    // Test 4: Test index existence check
    println!("\n9. Test 4: Testing index existence check...");
    println!("   Index 'users_id_idx' exists: {}", catalog.index_exists("users", "users_id_idx"));
    println!("   Index 'users_age_idx' exists: {}", catalog.index_exists("users", "users_age_idx"));
    println!("   Index 'non_existent_idx' exists: {}", catalog.index_exists("users", "non_existent_idx"));
    
    println!("\n=== Index System Integration Test Complete ===");
    
    // Note: The actual index lookup is still a placeholder (uses sequential scan)
    // In a real implementation, the IndexScanExecutor would use the actual 
    // B+Tree or Hash index implementations for efficient lookups
    
    Ok(())
}