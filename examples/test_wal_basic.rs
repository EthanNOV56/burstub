//! Basic WAL (Write-Ahead Logging) test

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::BufferPoolManager,
    recovery::log_manager::LogManager,
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
    common::config::{TxnId, PageId},
};

fn main() -> Result<(), String> {
    println!("=== Basic WAL Test ===");
    
    // Create components
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    let log_manager = Arc::new(LogManager::new(dm.clone()));
    
    // Test 1: Basic logging operations
    println!("\n1. Testing basic logging operations...");
    
    let txn_id = TxnId(100);
    let page_id = PageId(1);
    
    // Begin transaction
    let begin_lsn = log_manager.begin(txn_id);
    println!("   Begin transaction {}: LSN = {}", txn_id.0, begin_lsn.0);
    
    // Write some log records
    let insert_data = vec![1, 2, 3, 4, 5];
    let insert_lsn = log_manager.write_insert(txn_id, page_id, insert_data.clone());
    println!("   Insert record: LSN = {}, page_id = {}, data = {:?}", 
             insert_lsn.0, page_id.0, insert_data);
    
    let update_old_data = vec![1, 2, 3, 4, 5];
    let update_new_data = vec![6, 7, 8, 9, 10];
    let update_lsn = log_manager.write_update(txn_id, page_id, update_old_data.clone(), update_new_data.clone());
    println!("   Update record: LSN = {}, page_id = {}", update_lsn.0, page_id.0);
    
    // Commit transaction
    let commit_lsn = log_manager.commit(txn_id);
    println!("   Commit transaction {}: LSN = {}", txn_id.0, commit_lsn.0);
    
    // Test 2: Flush logs to disk
    println!("\n2. Testing log flush...");
    
    let flush_result = log_manager.flush();
    match flush_result {
        Ok(flushed_lsn) => println!("   Flush successful, LSN = {}", flushed_lsn.0),
        Err(e) => println!("   Flush failed: {}", e),
    }
    
    // Test 3: Read logs back (recovery simulation)
    println!("\n3. Testing log reading (recovery simulation)...");
    
    match log_manager.read_logs() {
        Ok(records) => {
            println!("   Read {} log records from disk", records.len());
            for (i, record) in records.iter().enumerate() {
                println!("   Record {}: LSN = {}, TxnID = {}, Type = {:?}", 
                        i, record.lsn.0, record.txn_id.0, record.record_type);
            }
        }
        Err(e) => println!("   Failed to read logs: {}", e),
    }
    
    // Test 4: Simple recovery
    println!("\n4. Testing simple recovery...");
    
    match log_manager.recover(bpm.clone()) {
        Ok(_) => println!("   Recovery completed successfully"),
        Err(e) => println!("   Recovery failed: {}", e),
    }
    
    // Test 5: Abort scenario
    println!("\n5. Testing abort scenario...");
    
    let txn_id2 = TxnId(200);
    let page_id2 = PageId(2);
    
    let begin_lsn2 = log_manager.begin(txn_id2);
    println!("   Begin transaction {}: LSN = {}", txn_id2.0, begin_lsn2.0);
    
    let insert_data2 = vec![100, 101, 102];
    let insert_lsn2 = log_manager.write_insert(txn_id2, page_id2, insert_data2.clone());
    println!("   Insert record (will be aborted): LSN = {}, page_id = {}", 
             insert_lsn2.0, page_id2.0);
    
    let abort_lsn = log_manager.abort(txn_id2);
    println!("   Abort transaction {}: LSN = {}", txn_id2.0, abort_lsn.0);
    
    // Flush again
    let _ = log_manager.flush();
    
    // Read logs again
    match log_manager.read_logs() {
        Ok(records) => {
            println!("   After abort - total records: {}", records.len());
            
            // Count records by transaction
            let mut txn_counts = std::collections::HashMap::new();
            for record in &records {
                *txn_counts.entry(record.txn_id.0).or_insert(0) += 1;
            }
            
            for (txn_id, count) in txn_counts {
                println!("     Transaction {}: {} records", txn_id, count);
            }
        }
        Err(e) => println!("   Failed to read logs: {}", e),
    }
    
    println!("\n=== WAL Basic Test Completed ===");
    Ok(())
}