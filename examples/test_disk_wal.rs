//! Test disk-based WAL (Write-Ahead Logging) with persistent storage

use burstub::recovery::disk_log_manager::DiskLogManager;
use burstub::common::config::{PageId, TxnId};
use burstub::storage::disk::disk_manager_memory::DiskManagerUnlimitedMemory;
use burstub::buffer::buffer_pool_manager::ManageBufferPool;
use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    println!("=== Disk-based WAL Test ===");
    
    // Create a memory disk manager that simulates disk persistence
    let disk_manager = DiskManagerUnlimitedMemory::new();
    
    // Create disk log manager
    let log_manager = Arc::new(DiskLogManager::new(disk_manager));
    
    // Simulate transaction 1 (committed)
    println!("[Test] Transaction 1: Begin -> Insert -> Commit");
    let txn1_id = TxnId(1);
    
    log_manager.log_begin(txn1_id);
    log_manager.log_insert(txn1_id, PageId(10), b"data_for_page_10".to_vec());
    log_manager.log_commit(txn1_id);
    
    // Simulate transaction 2 (aborted)
    println!("[Test] Transaction 2: Begin -> Update -> Abort");
    let txn2_id = TxnId(2);
    
    log_manager.log_begin(txn2_id);
    log_manager.log_update(txn2_id, PageId(20), b"old_data".to_vec(), b"new_data".to_vec());
    log_manager.log_abort(txn2_id);
    
    // Simulate transaction 3 (in progress - crash)
    println!("[Test] Transaction 3: Begin -> Delete -> (Crash)");
    let txn3_id = TxnId(3);
    
    log_manager.log_begin(txn3_id);
    log_manager.log_delete(txn3_id, PageId(30), b"data_to_delete".to_vec());
    // No commit or abort - simulating crash
    
    // Flush logs to "disk"
    println!("\n[Test] Flushing logs to disk...");
    log_manager.flush()?;
    
    // Print all logs in memory buffer
    println!("\n[Test] Logs in memory buffer:");
    for log in log_manager.get_logs() {
        println!("  LSN {}: Txn {} - {:?} (prev: {})", 
            log.lsn.0, log.txn_id.0, log.record_type, log.prev_lsn.0);
    }
    
    // Check transaction status
    println!("\n[Test] Transaction status:");
    for &txn_id in &[txn1_id, txn2_id, txn3_id] {
        let (committed, aborted) = log_manager.get_transaction_status(txn_id);
        println!("  Txn {}: committed={}, aborted={}", txn_id.0, committed, aborted);
    }
    
    // Create a dummy buffer pool manager for recovery
    struct DummyBufferPoolManager;
    
    impl ManageBufferPool for DummyBufferPoolManager {
        fn new_page(&self) -> Result<PageId, burstub::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(PageId(0))
        }
        
        fn fetch_page(&self, _page_id: PageId) -> Result<Option<burstub::buffer::page::Page>, burstub::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(None)
        }
        
        fn update_page(&self, _page_id: PageId, _page: burstub::buffer::page::Page) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(true)
        }
        
        fn unpin_page(&self, _page_id: PageId, _is_dirty: bool) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(true)
        }
        
        fn flush_page(&self, _page_id: PageId) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(true)
        }
        
        fn delete_page(&self, _page_id: PageId) -> Result<bool, burstub::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(true)
        }
        
        fn flush_all(&self) -> Result<(), burstub::buffer::buffer_pool_manager::BufferPoolError> {
            Ok(())
        }
        
        fn get_size(&self) -> usize {
            10
        }
    }
    
    let dummy_bpm: Arc<dyn ManageBufferPool> = Arc::new(DummyBufferPoolManager);
    
    // Run recovery algorithm (simulating crash recovery)
    println!("\n[Test] Simulating recovery after crash...");
    log_manager.recover(&dummy_bpm)?;
    
    // Clear logs and test fresh start
    println!("\n[Test] Clearing logs and testing fresh transactions...");
    log_manager.clear();
    
    assert_eq!(log_manager.get_logs().len(), 0);
    
    // Test simple transaction after clear
    let fresh_txn_id = TxnId(100);
    log_manager.log_begin(fresh_txn_id);
    log_manager.log_insert(fresh_txn_id, PageId(100), b"fresh_data".to_vec());
    log_manager.log_commit(fresh_txn_id);
    
    println!("[Test] After clear: {} logs", log_manager.get_logs().len());
    
    // Flush again
    log_manager.flush()?;
    
    println!("\n=== Disk WAL Test PASSED ===");
    Ok(())
}