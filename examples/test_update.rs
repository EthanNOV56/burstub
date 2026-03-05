//! Test UpdateExecutor with multiple columns and WHERE clause

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    catalog::table_manager::TableManager,
    execution::{
        execution_engine::ExecutionEngine,
        plans::dml_plan::{UpdatePlanNode, DeletePlanNode},
        plans::seq_scan_plan::SeqScanPlanNode,
        plans::filter_plan::FilterPlanNode,
    },
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
    concurrency::transaction_manager::TransactionManager,
};

fn main() -> Result<(), String> {
    println!("=== Testing UpdateExecutor with enhanced features ===");
    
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
    println!("Creating table 'update_test'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
        ("age".to_string(), "INT".to_string()),
        ("salary".to_string(), "INT".to_string()),
    ];
    
    match table_manager.create_table("update_test", columns) {
        Ok(_) => println!("Table 'update_test' created successfully"),
        Err(e) => {
            eprintln!("Failed to create table: {}", e);
            return Err(e);
        }
    }
    
    // Insert test data
    println!("\nInserting test data...");
    let test_data = vec![
        vec!["1".to_string(), "Alice".to_string(), "25".to_string(), "50000".to_string()],
        vec!["2".to_string(), "Bob".to_string(), "30".to_string(), "60000".to_string()],
        vec!["3".to_string(), "Charlie".to_string(), "25".to_string(), "55000".to_string()],
        vec!["4".to_string(), "David".to_string(), "35".to_string(), "70000".to_string()],
    ];
    
    for row in test_data {
        match table_manager.insert("update_test", row) {
            Ok(row_id) => println!("  Inserted row with ID: {}", row_id),
            Err(e) => eprintln!("  Failed to insert row: {}", e),
        }
    }
    
    // First, scan to show all rows
    println!("\n--- Initial Data ---");
    let scan_plan = SeqScanPlanNode::new("update_test".to_string());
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
    
    // Test 1: Simple UPDATE - single column, no WHERE clause
    println!("\n--- Test 1: Simple UPDATE (age = 26 for all) ---");
    let update1 = UpdatePlanNode::new(
        "update_test".to_string(),
        vec![("age".to_string(), "26".to_string())],
    );
    
    match execution_engine.execute(&update1) {
        Ok(results) => {
            println!("UPDATE executed:");
            for tuple in results {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  {}", data);
            }
        }
        Err(e) => eprintln!("UPDATE failed: {}", e),
    }
    
    // Verify update
    println!("\n--- After Test 1 ---");
    match execution_engine.execute(&scan_plan) {
        Ok(results) => {
            println!("Found {} rows:", results.len());
            for (i, tuple) in results.iter().enumerate() {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  Row {}: {}", i, data);
                
                // Check if age is updated to 26
                let values: Vec<&str> = data.split(',').collect();
                if values.len() >= 3 && values[2] == "26" {
                    println!("    ✓ Age updated correctly");
                }
            }
        }
        Err(e) => eprintln!("Scan failed: {}", e),
    }
    
    // Test 2: UPDATE with WHERE clause (age = 26 -> 27)
    println!("\n--- Test 2: UPDATE with WHERE clause (name = 'Alice') ---");
    let update2 = UpdatePlanNode::new(
        "update_test".to_string(),
        vec![("age".to_string(), "27".to_string())],
    ).with_where_clause("name = 'Alice'".to_string());
    
    match execution_engine.execute(&update2) {
        Ok(results) => {
            println!("UPDATE executed:");
            for tuple in results {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  {}", data);
            }
        }
        Err(e) => eprintln!("UPDATE failed: {}", e),
    }
    
    // Verify only Alice's age updated
    println!("\n--- After Test 2 ---");
    match execution_engine.execute(&scan_plan) {
        Ok(results) => {
            println!("Found {} rows:", results.len());
            let mut alice_found = false;
            for tuple in results {
                let data = String::from_utf8_lossy(&tuple.data);
                let values: Vec<&str> = data.split(',').collect();
                if values.len() >= 3 {
                    if values[1] == "Alice" && values[2] == "27" {
                        println!("  Alice's age correctly updated to 27");
                        alice_found = true;
                    }
                }
            }
            if !alice_found {
                println!("  WARNING: Alice's age may not have been updated");
            }
        }
        Err(e) => eprintln!("Scan failed: {}", e),
    }
    
    // Test 3: Multi-column UPDATE
    println!("\n--- Test 3: Multi-column UPDATE (age and salary) ---");
    let update3 = UpdatePlanNode::new(
        "update_test".to_string(),
        vec![
            ("age".to_string(), "30".to_string()),
            ("salary".to_string(), "80000".to_string()),
        ],
    ).with_where_clause("name = 'Bob'".to_string());
    
    match execution_engine.execute(&update3) {
        Ok(results) => {
            println!("UPDATE executed:");
            for tuple in results {
                let data = String::from_utf8_lossy(&tuple.data);
                println!("  {}", data);
            }
        }
        Err(e) => eprintln!("UPDATE failed: {}", e),
    }
    
    // Test 4: Test enhanced filter predicates
    println!("\n--- Test 4: Enhanced Filter Predicates ---");
    
    // First, reset data by deleting and re-inserting
    println!("Resetting data for filter tests...");
    let delete_plan = DeletePlanNode::new("update_test".to_string());
    match execution_engine.execute(&delete_plan) {
        Ok(_) => println!("All rows deleted"),
        Err(e) => eprintln!("Delete failed: {}", e),
    }
    
    // Insert fresh data
    let filter_test_data = vec![
        vec!["1".to_string(), "Alice".to_string(), "25".to_string(), "50000".to_string()],
        vec!["2".to_string(), "Bob".to_string(), "30".to_string(), "60000".to_string()],
        vec!["3".to_string(), "Charlie".to_string(), "35".to_string(), "70000".to_string()],
        vec!["4".to_string(), "David".to_string(), "40".to_string(), "80000".to_string()],
    ];
    
    for row in filter_test_data {
        let _ = table_manager.insert("update_test", row);
    }
    
    // Test different filter predicates
    let predicates = vec![
        ("age > 30", "Should return Charlie(35) and David(40)"),
        ("age >= 30", "Should return Bob(30), Charlie(35), David(40)"),
        ("age < 30", "Should return Alice(25)"),
        ("age <= 30", "Should return Alice(25), Bob(30)"),
        ("age != 30", "Should return Alice(25), Charlie(35), David(40)"),
        ("name = 'Alice'", "Should return Alice only"),
        ("true", "Should return all rows"),
    ];
    
    for (predicate, description) in predicates {
        println!("\n  Testing predicate: '{}'", predicate);
        println!("  Expected: {}", description);
        
        let filter_plan = FilterPlanNode::new(predicate.to_string())
            .with_child(Box::new(scan_plan.clone()));
        
        match execution_engine.execute(&filter_plan) {
            Ok(results) => {
                println!("  Found {} rows:", results.len());
                for tuple in results {
                    let data = String::from_utf8_lossy(&tuple.data);
                    println!("    {}", data);
                }
            }
            Err(e) => eprintln!("  Filter failed: {}", e),
        }
    }
    
    println!("\n=== Test Complete ===");
    Ok(())
}