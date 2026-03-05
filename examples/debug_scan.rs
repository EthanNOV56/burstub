//! Debug scan issue

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    catalog::table_manager::TableManager,
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
};

fn main() -> Result<(), String> {
    println!("=== Debugging Scan Issue ===");
    
    // Create components
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    let catalog = Arc::new(Catalog::new(bpm.clone(), None, None));
    let table_manager = Arc::new(TableManager::new(catalog.clone(), bpm.clone()));
    
    // Create a table
    println!("Creating table 'debug_table'...");
    let columns = vec![
        ("id".to_string(), "INT".to_string()),
        ("name".to_string(), "TEXT".to_string()),
    ];
    
    match table_manager.create_table("debug_table", columns) {
        Ok(_) => println!("Table 'debug_table' created successfully"),
        Err(e) => {
            eprintln!("Failed to create table: {}", e);
            return Err(e);
        }
    }
    
    // Insert a single row
    println!("\nInserting a row...");
    let values = vec!["1".to_string(), "Test".to_string()];
    match table_manager.insert("debug_table", values) {
        Ok(row_id) => println!("Inserted with row_id: {}", row_id),
        Err(e) => {
            eprintln!("Failed to insert: {}", e);
            return Err(e);
        }
    }
    
    // Try to scan - this might hang
    println!("\nAttempting to scan table...");
    println!("(If this hangs, scan has infinite loop)");
    
    // Add a timeout by spawning a thread
    use std::thread;
    use std::sync::mpsc;
    use std::time::Duration;
    
    let (tx, rx) = mpsc::channel();
    let table_manager_clone = table_manager.clone();
    
    let handle = thread::spawn(move || {
        match table_manager_clone.select("debug_table") {
            Ok(rows) => {
                println!("Scan completed successfully!");
                println!("Found {} rows:", rows.len());
                for (i, row) in rows.iter().enumerate() {
                    println!("  Row {}: {:?}", i, row);
                }
                tx.send(Ok(())).unwrap();
            }
            Err(e) => {
                eprintln!("Scan failed: {}", e);
                tx.send(Err(e)).unwrap();
            }
        }
    });
    
    // Wait for scan with timeout
    match rx.recv_timeout(Duration::from_secs(2)) {
        Ok(result) => {
            handle.join().unwrap();
            result?;
        }
        Err(_) => {
            println!("Scan timed out after 2 seconds - likely infinite loop");
            println!("Killing thread...");
            // Thread will be killed when handle goes out of scope
            return Err("Scan timed out - infinite loop suspected".to_string());
        }
    }
    
    println!("\n=== Debug Complete ===");
    Ok(())
}