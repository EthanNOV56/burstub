//! Simple WAL test using in-memory log manager

use std::sync::Arc;
use burstub::{
    buffer::buffer_pool_manager::BufferPoolManager,
    recovery::log_manager_simple::SimpleLogManager,
    storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory,
    common::config::{TxnId, PageId},
};

fn main() -> Result<(), String> {
    println!("=== Simple WAL Test (In-Memory Log Manager) ===");
    
    // Create components
    let dm = Arc::new(DiskManagerUnlimitedMemory::new());
    let bpm = Arc::new(BufferPoolManager::new_with_arc(10, None, dm.clone(), None));
    let log_manager = Arc::new(SimpleLogManager::new());
    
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
    
    // Test 2: Check log records
    println!("\n2. Checking log records...");
    
    let records = log_manager.get_all_records();
    println!("   Total log records: {}", records.len());
    
    for (i, record) in records.iter().enumerate() {
        println!("   Record {}: LSN = {}, TxnID = {}, Type = {:?}", 
                i, record.lsn.0, record.txn_id.0, record.record_type);
    }
    
    // Test 3: Simple recovery simulation
    println!("\n3. Testing recovery simulation...");
    
    match log_manager.recover(bpm.clone()) {
        Ok(_) => println!("   Recovery simulation completed successfully"),
        Err(e) => println!("   Recovery failed: {}", e),
    }
    
    // Test 4: Multiple transactions
    println!("\n4. Testing multiple transactions...");
    
    let txn_id2 = TxnId(200);
    let page_id2 = PageId(2);
    
    let begin_lsn2 = log_manager.begin(txn_id2);
    println!("   Begin transaction {}: LSN = {}", txn_id2.0, begin_lsn2.0);
    
    let insert_data2 = vec![100, 101, 102];
    let insert_lsn2 = log_manager.write_insert(txn_id2, page_id2, insert_data2.clone());
    println!("   Insert record: LSN = {}, page_id = {}", insert_lsn2.0, page_id2.0);
    
    // Abort transaction 2
    let abort_lsn = log_manager.abort(txn_id2);
    println!("   Abort transaction {}: LSN = {}", txn_id2.0, abort_lsn.0);
    
    // Check final state
    let final_records = log_manager.get_all_records();
    println!("   Final total log records: {}", final_records.len());
    
    let committed_txns: Vec<i64> = final_records.iter()
        .filter(|r| r.record_type == burstub::recovery::log_manager_simple::LogRecordType::Commit)
        .map(|r| r.txn_id.0)
        .collect();
    
    let aborted_txns: Vec<i64> = final_records.iter()
        .filter(|r| r.record_type == burstub::recovery::log_manager_simple::LogRecordType::Abort)
        .map(|r| r.txn_id.0)
        .collect();
    
    println!("   Committed transactions: {:?}", committed_txns);
    println!("   Aborted transactions: {:?}", aborted_txns);
    
    println!("\n=== Simple WAL Test Completed ===");
    Ok(())
}