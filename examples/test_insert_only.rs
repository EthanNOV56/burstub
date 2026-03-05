//! Test insert without scan

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    catalog::table_manager::TableManager,
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
};

fn main() -> Result<(), String> {
    println!("=== Testing Insert Only (No Scan) ===");
    
    // Create components
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    let catalog = Arc::new(Catalog::new(bpm.clone(), None, None));
    let table_manager = Arc::new(TableManager::new(catalog.clone(), bpm.clone()));
    
    // Create a table
    println!("Creating table 'test_simple'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
    ];
    
    match table_manager.create_table("test_simple", columns) {
        Ok(_) => println!("Table 'test_simple' created successfully"),
        Err(e) => {
            eprintln!("Failed to create table: {}", e);
            return Err(e);
        }
    }
    
    // Test insert directly via TableManager
    println!("\n--- Testing direct insert ---");
    
    for i in 1..=3 {
        let values = vec![i.to_string(), format!("User{}", i)];
        println!("Inserting row {}...", i);
        match table_manager.insert("test_simple", values) {
            Ok(row_id) => println!("  Inserted with row_id: {}", row_id),
            Err(e) => {
                eprintln!("  Failed to insert: {}", e);
                return Err(e);
            }
        }
    }
    
    println!("\n=== Test Complete ===");
    Ok(())
}