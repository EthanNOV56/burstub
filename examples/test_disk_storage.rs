//! Test disk storage integration

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    catalog::table_manager::TableManager,
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
};

fn main() -> Result<(), String> {
    println!("=== Testing Disk Storage Integration ===");
    
    // Create disk manager (in-memory for testing)
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    
    // Create buffer pool manager
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    
    // Create catalog
    let catalog = Arc::new(Catalog::new(bpm.clone(), None, None));
    
    // Create table manager
    let table_manager = TableManager::new(catalog.clone(), bpm.clone());
    
    // Create a table
    println!("Creating table 'users'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
        ("email".to_string(), "TEXT".to_string()),
    ];
    
    match table_manager.create_table("users", columns) {
        Ok(_) => println!("Table 'users' created successfully"),
        Err(e) => {
            eprintln!("Failed to create table: {}", e);
            return Err(e);
        }
    }
    
    // Insert some rows
    println!("\nInserting rows...");
    let rows = vec![
        vec!["1".to_string(), "Alice".to_string(), "alice@example.com".to_string()],
        vec!["2".to_string(), "Bob".to_string(), "bob@example.com".to_string()],
        vec!["3".to_string(), "Charlie".to_string(), "charlie@example.com".to_string()],
    ];
    
    for row in rows {
        match table_manager.insert("users", row) {
            Ok(row_id) => println!("Inserted row with ID: {}", row_id),
            Err(e) => eprintln!("Failed to insert row: {}", e),
        }
    }
    
    // Select all rows
    println!("\nSelecting all rows...");
    match table_manager.select("users") {
        Ok(rows) => {
            println!("Found {} rows:", rows.len());
            for (i, row) in rows.iter().enumerate() {
                println!("  Row {}: {:?}", i, row);
            }
        }
        Err(e) => eprintln!("Failed to select rows: {}", e),
    }
    
    // List tables
    println!("\nListing all tables...");
    let tables = table_manager.list_tables();
    println!("Tables: {:?}", tables);
    
    println!("\n=== Test Complete ===");
    Ok(())
}