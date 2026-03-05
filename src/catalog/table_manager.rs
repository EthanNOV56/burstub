//! Table storage using Buffer Pool

use std::collections::HashMap;
use std::sync::Arc;

use crate::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool};
use crate::catalog::catalog::{Catalog, DataType, TableMetadata};
use crate::common::config::{PageId, TxnId};
use crate::concurrency::transaction::TransactionImpl;
use crate::concurrency::lock_manager::ManageLock;
use crate::recovery::simple_log_manager::SimpleLogManager;
use crate::storage::table::{TableHeap as StorageTableHeap, Tuple, TupleMeta};
use crate::common::rid::RID;

/// Special table ID used for table creation locks
const TABLE_CREATION_LOCK_ID: i32 = -1;

// Re-export the actual TableHeap from storage module
pub type TableHeap = StorageTableHeap;

// Helper functions to convert between string values and tuple data
// For now, we'll use simple serialization: values joined by commas
fn values_to_tuple_data(values: &[String]) -> Vec<u8> {
    let joined = values.join(",");
    joined.into_bytes()
}

fn tuple_data_to_values(data: &[u8]) -> Vec<String> {
    if data.is_empty() {
        return Vec::new();
    }
    let s = String::from_utf8_lossy(data);
    s.split(',').map(|s| s.to_string()).collect()
}

/// Table manager - manages all tables
pub struct TableManager {
    pub catalog: Arc<Catalog>,
    bpm: Arc<dyn ManageBufferPool>,
    /// Lock manager (optional)
    lock_manager: Option<Arc<dyn ManageLock>>,
    /// Log manager for WAL (optional)
    log_manager: Option<Arc<SimpleLogManager>>,
    /// Table heaps (table_name -> TableHeap)
    table_heaps: std::sync::Mutex<HashMap<String, TableHeap>>,
    /// Tables created by each transaction (for rollback on abort)
    txn_created_tables: std::sync::Mutex<HashMap<TxnId, Vec<String>>>,
    /// Tables dropped by each transaction (for rollback on abort)
    txn_dropped_tables: std::sync::Mutex<HashMap<TxnId, Vec<String>>>,
}

impl TableManager {
    pub fn new(catalog: Arc<Catalog>, bpm: Arc<dyn ManageBufferPool>) -> Self {
        Self {
            catalog,
            bpm,
            lock_manager: None,
            log_manager: None,
            table_heaps: std::sync::Mutex::new(HashMap::new()),
            txn_created_tables: std::sync::Mutex::new(HashMap::new()),
            txn_dropped_tables: std::sync::Mutex::new(HashMap::new()),
        }
    }
    
    /// Set the log manager for WAL
    pub fn set_log_manager(&mut self, log_manager: Option<Arc<SimpleLogManager>>) {
        self.log_manager = log_manager;
    }
    
    /// Set the lock manager for this table manager
    pub fn set_lock_manager(&mut self, lock_manager: Arc<dyn ManageLock>) {
        self.lock_manager = Some(lock_manager);
    }

    /// Create a new table
    pub fn create_table(&self, name: &str, columns: Vec<(String, String)>) -> Result<(), String> {
        self.create_table_with_txn(name, columns, None)
    }
    
    /// Create a new table within a transaction
    pub fn create_table_with_txn(&self, name: &str, columns: Vec<(String, String)>, txn: Option<&dyn TransactionImpl>) -> Result<(), String> {
        // Check if table already exists
        if self.catalog.table_exists(name) {
            return Err(format!("Table '{}' already exists", name));
        }
        
        // If transaction is provided, check its state
        let txn_id = if let Some(txn) = txn {
            let state = txn.get_transaction_state();
            match state {
                crate::concurrency::transaction::TransactionState::Running => {
                    // Transaction is active, proceed
                }
                crate::concurrency::transaction::TransactionState::Committed => {
                    return Err(format!("Transaction {} already committed", txn.get_transaction_id_human_readable()));
                }
                crate::concurrency::transaction::TransactionState::Aborted => {
                    return Err(format!("Transaction {} already aborted", txn.get_transaction_id_human_readable()));
                }
                crate::concurrency::transaction::TransactionState::Tainted => {
                    // Tainted transactions may still proceed in some isolation levels
                    // For now, allow it
                }
            }
            Some(txn.get_transaction_id())
        } else {
            None
        };

        // If lock manager is available and we have a transaction, acquire table creation lock
        if let (Some(lock_manager), Some(txn_id_val)) = (&self.lock_manager, txn_id) {
            println!("[TableManager] Acquiring table creation lock for transaction {}", txn_id_val.0);
            let lock_acquired = lock_manager.lock_exclusive(txn_id_val, TABLE_CREATION_LOCK_ID, None);
            if !lock_acquired {
                return Err(format!("Failed to acquire table creation lock for transaction {}", txn_id_val.0));
            }
            println!("[TableManager] Table creation lock acquired for transaction {}", txn_id_val.0);
        }

        // Convert columns to ColumnInfo
        let column_infos: Vec<crate::catalog::catalog::ColumnInfo> = columns
            .into_iter()
            .map(|(name, data_type)| crate::catalog::catalog::ColumnInfo {
                name,
                data_type: DataType::from_str(&data_type),
            })
            .collect();

        // Create table in catalog
        let _table_id = self.catalog.create_table(name, column_infos)?;

        // Create table heap with disk storage
        // Note: We use default page size of 4096
        let heap = TableHeap::new(self.bpm.clone(), 4096)
            .map_err(|e| format!("Failed to create table heap: {}", e))?;
        
        let mut heaps = self.table_heaps.lock().unwrap();
        heaps.insert(name.to_string(), heap);
        
        // If transaction is provided, record this table creation for potential rollback
        if let Some(txn_id_val) = txn_id {
            let mut created_tables = self.txn_created_tables.lock().unwrap();
            created_tables.entry(txn_id_val).or_insert_with(Vec::new).push(name.to_string());
            println!("[TableManager] Recorded table '{}' creation for transaction {}", name, txn_id_val.0);
        }

        Ok(())
    }

    /// Drop a table
    pub fn drop_table(&self, name: &str) -> Result<(), String> {
        // Drop from catalog
        self.catalog.drop_table(name)?;

        // Remove from heaps
        let mut heaps = self.table_heaps.lock().unwrap();
        heaps.remove(name);

        Ok(())
    }
    
    /// Commit a transaction - make all changes permanent
    pub fn commit_transaction(&self, txn: &dyn TransactionImpl) -> Result<(), String> {
        let txn_id = txn.get_transaction_id();
        
        // Remove from created tables tracking
        let mut created_tables = self.txn_created_tables.lock().unwrap();
        created_tables.remove(&txn_id);
        
        // For dropped tables, we would also remove from tracking
        let mut dropped_tables = self.txn_dropped_tables.lock().unwrap();
        dropped_tables.remove(&txn_id);
        
        println!("[TableManager] Transaction {} committed, changes are now permanent", txn_id.0);
        Ok(())
    }
    
    /// Abort a transaction - rollback all changes
    pub fn abort_transaction(&self, txn: &dyn TransactionImpl) -> Result<(), String> {
        let txn_id = txn.get_transaction_id();
        
        // Rollback created tables
        let mut created_tables = self.txn_created_tables.lock().unwrap();
        if let Some(tables_to_drop) = created_tables.remove(&txn_id) {
            println!("[TableManager] Rolling back {} tables created by transaction {}: {:?}", 
                     tables_to_drop.len(), txn_id.0, tables_to_drop);
            
            for table_name in tables_to_drop {
                // Drop the table from catalog and heaps
                // Note: We ignore errors since the table might have been dropped by other operations
                let _ = self.catalog.drop_table(&table_name);
                let mut heaps = self.table_heaps.lock().unwrap();
                heaps.remove(&table_name);
                println!("[TableManager] Rolled back table '{}'", table_name);
            }
        }
        
        // For dropped tables, we would need to restore them
        // This is more complex and not implemented yet
        let mut dropped_tables = self.txn_dropped_tables.lock().unwrap();
        dropped_tables.remove(&txn_id);
        
        println!("[TableManager] Transaction {} aborted, changes rolled back", txn_id.0);
        Ok(())
    }

    /// Insert a row
    pub fn insert(&self, table_name: &str, values: Vec<String>) -> Result<usize, String> {
        let mut heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get_mut(table_name) {
            // Convert string values to tuple data
            let data = values_to_tuple_data(&values);
            let mut tuple = Tuple::new_without_rid(data);
            
            // Insert tuple into table heap
            let rid = heap.insert_tuple(&mut tuple)
                .map_err(|e| format!("Failed to insert tuple: {}", e))?;
            
            // Return RID as row identifier (page_id * 1000 + slot_id)
            Ok((rid.get_page_id().0 as usize * 1000) + rid.get_slot_id() as usize)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }
    
    /// Insert a row with transaction context (MVCC-aware)
    pub fn insert_with_txn(&self, table_name: &str, values: Vec<String>, txn_id: i64) -> Result<usize, String> {
        let mut heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get_mut(table_name) {
            // Convert string values to tuple data
            let data = values_to_tuple_data(&values);
            let mut tuple = Tuple::new_without_rid(data);
            
            // Insert tuple into table heap with transaction ID
            let rid = heap.insert_tuple_with_txn(&mut tuple, txn_id)
                .map_err(|e| format!("Failed to insert tuple with transaction {}: {}", txn_id, e))?;
            
            println!("[TableManager] insert_with_txn: transaction {} inserted row with RID {:?} in table '{}'", 
                     txn_id, rid, table_name);
            
            // Log insert to WAL if log manager is available
            if let Some(log_manager) = &self.log_manager {
                // Convert values to bytes for logging
                let data = values_to_tuple_data(&values);
                log_manager.log_insert(crate::common::config::TxnId(txn_id), rid.get_page_id(), data);
                println!("[TableManager] Logged INSERT to WAL for transaction {} on page {}", 
                         txn_id, rid.get_page_id().0);
            }
            
            // Return RID as row identifier (page_id * 1000 + slot_id)
            Ok((rid.get_page_id().0 as usize * 1000) + rid.get_slot_id() as usize)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }

    /// Select all rows
    pub fn select(&self, table_name: &str) -> Result<Vec<Vec<String>>, String> {
        let heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get(table_name) {
            // Scan tuples from table heap
            let tuples = heap.scan()
                .map_err(|e| format!("Failed to scan table: {}", e))?;
            
            // Convert tuples to string vectors
            let rows: Vec<Vec<String>> = tuples
                .into_iter()
                .map(|tuple| tuple_data_to_values(tuple.get_data()))
                .collect();
            
            Ok(rows)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }
    
    /// Select all rows with transaction context (MVCC-aware)
    pub fn select_with_txn(&self, table_name: &str, txn_id: i64, snapshot: &[i64]) -> Result<Vec<Vec<String>>, String> {
        let heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get(table_name) {
            // Scan tuples from table heap with MVCC visibility check
            let tuples = heap.scan_with_txn(txn_id, snapshot)
                .map_err(|e| format!("Failed to scan table with transaction {}: {}", txn_id, e))?;
            
            // Convert tuples to string vectors
            let rows: Vec<Vec<String>> = tuples
                .into_iter()
                .map(|tuple| tuple_data_to_values(tuple.get_data()))
                .collect();
            
            println!("[TableManager] select_with_txn: transaction {} found {} visible rows in table '{}'", 
                     txn_id, rows.len(), table_name);
            Ok(rows)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }
    
    /// Update rows (single column)
    pub fn update(&self, table_name: &str, column: &str, value: &str, where_clause: Option<&str>) -> Result<usize, String> {
        let updates = vec![(column.to_string(), value.to_string())];
        self.update_multiple(table_name, &updates, where_clause)
    }
    
    /// Update rows (single column) with transaction context
    pub fn update_with_txn(&self, table_name: &str, column: &str, value: &str, where_clause: Option<&str>, 
                          txn_id: i64, snapshot: &[i64]) -> Result<usize, String> {
        let updates = vec![(column.to_string(), value.to_string())];
        self.update_multiple_with_txn(table_name, &updates, where_clause, txn_id, snapshot)
    }
    
    /// Update rows with multiple columns
    pub fn update_multiple(&self, table_name: &str, updates: &[(String, String)], where_clause: Option<&str>) -> Result<usize, String> {
        let mut heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get_mut(table_name) {
            // Get table metadata to find column indices
            let table_meta = self.catalog.get_table(table_name)
                .ok_or_else(|| format!("Table '{}' metadata not found", table_name))?;
            
            // Map column names to indices
            let column_indices: Vec<usize> = updates.iter()
                .map(|(col, _)| {
                    table_meta.schema.iter()
                        .position(|c| c.name == *col)
                        .ok_or_else(|| format!("Column '{}' not found in table '{}'", col, table_name))
                })
                .collect::<Result<Vec<_>, _>>()?;
            
            // Scan all tuples
            let tuples = heap.scan()
                .map_err(|e| format!("Failed to scan table for update: {}", e))?;
            
            let mut updated_count = 0;
            
            for tuple in tuples {
                // Check where clause if provided
                let should_update = match where_clause {
                    Some(predicate) => self.evaluate_predicate_with_schema(tuple.get_data(), predicate, table_name),
                    None => true, // Update all rows if no where clause
                };
                
                if should_update {
                    let rid = tuple.get_rid();
                    
                    // Parse current values
                    let mut current_values = tuple_data_to_values(tuple.get_data());
                    
                    // Update specified columns
                    for (i, (_, value)) in updates.iter().enumerate() {
                        let col_idx = column_indices[i];
                        if col_idx < current_values.len() {
                            current_values[col_idx] = value.to_string();
                        }
                    }
                    
                    // Delete old tuple
                    if heap.mark_tuple_deleted(rid)
                        .map_err(|e| format!("Failed to mark tuple deleted for update: {}", e))? {
                        
                        // Insert new tuple with updated values
                        let data = values_to_tuple_data(&current_values);
                        let mut new_tuple = Tuple::new_without_rid(data);
                        
                        // Insert new tuple
                        let _ = heap.insert_tuple(&mut new_tuple)
                            .map_err(|e| format!("Failed to insert updated tuple: {}", e))?;
                        
                        updated_count += 1;
                    }
                }
            }
            
            Ok(updated_count)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }
    
    /// Update rows with multiple columns with transaction context (MVCC-aware)
    pub fn update_multiple_with_txn(&self, table_name: &str, updates: &[(String, String)], where_clause: Option<&str>, 
                                   txn_id: i64, snapshot: &[i64]) -> Result<usize, String> {
        let mut heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get_mut(table_name) {
            // Get table metadata to find column indices
            let table_meta = self.catalog.get_table(table_name)
                .ok_or_else(|| format!("Table '{}' metadata not found", table_name))?;
            
            // Map column names to indices
            let column_indices: Vec<usize> = updates.iter()
                .map(|(col, _)| {
                    table_meta.schema.iter()
                        .position(|c| c.name == *col)
                        .ok_or_else(|| format!("Column '{}' not found in table '{}'", col, table_name))
                })
                .collect::<Result<Vec<_>, _>>()?;
            
            // Scan all tuples with MVCC visibility check
            let tuples = heap.scan_with_txn(txn_id, snapshot)
                .map_err(|e| format!("Failed to scan table for update with transaction {}: {}", txn_id, e))?;
            
            let mut updated_count = 0;
            
            for tuple in tuples {
                // Check where clause if provided
                let should_update = match where_clause {
                    Some(predicate) => self.evaluate_predicate_with_schema(tuple.get_data(), predicate, table_name),
                    None => true, // Update all rows if no where clause
                };
                
                if should_update {
                    let rid = tuple.get_rid();
                    
                    // Parse current values
                    let mut current_values = tuple_data_to_values(tuple.get_data());
                    
                    // Update specified columns
                    for (i, (_, value)) in updates.iter().enumerate() {
                        let col_idx = column_indices[i];
                        if col_idx < current_values.len() {
                            current_values[col_idx] = value.to_string();
                        }
                    }
                    
                    // Delete old tuple with transaction ID
                    if heap.mark_tuple_deleted_with_txn(rid, txn_id)
                        .map_err(|e| format!("Failed to mark tuple deleted for update with transaction {}: {}", txn_id, e))? {
                        
                        // Insert new tuple with updated values and transaction ID
                        let data = values_to_tuple_data(&current_values);
                        let mut new_tuple = Tuple::new_without_rid(data);
                        
                        // Insert new tuple with transaction ID
                        let new_rid = heap.insert_tuple_with_txn(&mut new_tuple, txn_id)
                            .map_err(|e| format!("Failed to insert updated tuple with transaction {}: {}", txn_id, e))?;
                        
                        println!("[TableManager] update_multiple_with_txn: transaction {} updated row RID {:?} -> {:?} in table '{}'", 
                                 txn_id, rid, new_rid, table_name);
                        
                        // Log update to WAL if log manager is available
                        if let Some(log_manager) = &self.log_manager {
                            // Record old data (from original tuple)
                            let old_data = tuple.get_data().to_vec();
                            // Record new data (updated values)
                            let new_data = values_to_tuple_data(&current_values);
                            log_manager.log_update(crate::common::config::TxnId(txn_id), rid.get_page_id(), old_data, new_data);
                            println!("[TableManager] Logged UPDATE to WAL for transaction {} on page {}", 
                                     txn_id, rid.get_page_id().0);
                        }
                        
                        updated_count += 1;
                    }
                }
            }
            
            Ok(updated_count)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }
    
    /// Helper function to evaluate predicates using table schema
    pub fn evaluate_predicate_with_schema(&self, tuple_data: &[u8], predicate: &str, table_name: &str) -> bool {
        let pred = predicate.trim();
        
        // If predicate is "true", accept all tuples
        if pred == "true" {
            return true;
        }
        
        // Get table metadata
        let table_meta = match self.catalog.get_table(table_name) {
            Some(meta) => meta,
            None => return false,
        };
        
        // Try to parse comparison operators: !=, >=, <= should be checked before =, >, <
        // Format: column operator value
        let operators = ["!=", ">=", "<=", "=", ">", "<"];
        let mut found_operator = None;
        let mut operator_pos = 0;
        
        for op in &operators {
            if let Some(pos) = pred.find(op) {
                // Ensure it's not part of another operator (e.g., ">" in ">=")
                let after = &pred[pos..];
                if after.starts_with(op) {
                    found_operator = Some(*op);
                    operator_pos = pos;
                    break;
                }
            }
        }
        
        if let Some(op) = found_operator {
            let column_name = pred[..operator_pos].trim();
            let value_str = pred[operator_pos + op.len()..].trim();
            
            // Remove quotes if present
            let value = if value_str.starts_with('\'') && value_str.ends_with('\'') {
                &value_str[1..value_str.len()-1]
            } else {
                value_str
            };
            
            // Find column index in schema
            let column_index = match table_meta.schema.iter().position(|col| col.name == column_name) {
                Some(idx) => idx,
                None => return false, // Column not found
            };
            
            // Get tuple data as string
            let tuple_data_str = match String::from_utf8(tuple_data.to_vec()) {
                Ok(s) => s,
                Err(_) => return false,
            };
            
            // Split tuple data by commas to get column values
            let values: Vec<&str> = tuple_data_str.split(',').collect();
            
            // Check if column index is valid
            if column_index >= values.len() {
                return false;
            }
            
            let column_value = values[column_index];
            
            // Evaluate based on operator
            match op {
                "=" => {
                    return column_value == value;
                }
                "!=" => {
                    return column_value != value;
                }
                ">" | "<" | ">=" | "<=" => {
                    // Try to parse as numbers for numeric comparisons
                    let col_num = column_value.parse::<i64>();
                    let val_num = value.parse::<i64>();
                    
                    if let (Ok(c), Ok(v)) = (col_num, val_num) {
                        return match op {
                            ">" => c > v,
                            "<" => c < v,
                            ">=" => c >= v,
                            "<=" => c <= v,
                            _ => false,
                        };
                    } else {
                        // If not numbers, try as strings (lexicographic comparison)
                        return match op {
                            ">" => column_value > value,
                            "<" => column_value < value,
                            ">=" => column_value >= value,
                            "<=" => column_value <= value,
                            _ => false,
                        };
                    }
                }
                _ => return false,
            }
        }
        
        // Default: reject if we can't parse
        false
    }
    
    /// Delete rows
    pub fn delete(&self, table_name: &str, where_clause: Option<&str>) -> Result<usize, String> {
        let mut heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get_mut(table_name) {
            // Scan all tuples
            let tuples = heap.scan()
                .map_err(|e| format!("Failed to scan table for delete: {}", e))?;
            
            let mut deleted_count = 0;
            
            for tuple in tuples {
                // Check where clause if provided
                let should_delete = match where_clause {
                    Some(predicate) => {
                        // Use schema-aware predicate evaluation
                        self.evaluate_predicate_with_schema(tuple.get_data(), predicate, table_name)
                    }
                    None => true, // Delete all rows if no where clause
                };
                
                if should_delete {
                    let rid = tuple.get_rid();
                    if heap.mark_tuple_deleted(rid)
                        .map_err(|e| format!("Failed to mark tuple deleted: {}", e))? {
                        deleted_count += 1;
                    }
                }
            }
            
            Ok(deleted_count)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }
    
    /// Delete rows with transaction context (MVCC-aware)
    pub fn delete_with_txn(&self, table_name: &str, where_clause: Option<&str>, txn_id: i64, snapshot: &[i64]) -> Result<usize, String> {
        let mut heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get_mut(table_name) {
            // Scan all tuples with MVCC visibility check
            let tuples = heap.scan_with_txn(txn_id, snapshot)
                .map_err(|e| format!("Failed to scan table for delete with transaction {}: {}", txn_id, e))?;
            
            let mut deleted_count = 0;
            
            for tuple in tuples {
                // Check where clause if provided
                let should_delete = match where_clause {
                    Some(predicate) => {
                        // Use schema-aware predicate evaluation
                        self.evaluate_predicate_with_schema(tuple.get_data(), predicate, table_name)
                    }
                    None => true, // Delete all rows if no where clause
                };
                
                if should_delete {
                    let rid = tuple.get_rid();
                    if heap.mark_tuple_deleted_with_txn(rid, txn_id)
                        .map_err(|e| format!("Failed to mark tuple deleted with transaction {}: {}", txn_id, e))? {
                        deleted_count += 1;
                        println!("[TableManager] delete_with_txn: transaction {} deleted row with RID {:?} in table '{}'", 
                                 txn_id, rid, table_name);
                        
                        // Log delete to WAL if log manager is available
                        if let Some(log_manager) = &self.log_manager {
                            // For now, use empty old_data. In a real implementation, we would fetch the tuple data
                            let old_data = Vec::new(); // Placeholder
                            log_manager.log_delete(crate::common::config::TxnId(txn_id), rid.get_page_id(), old_data);
                            println!("[TableManager] Logged DELETE to WAL for transaction {} on page {}", 
                                     txn_id, rid.get_page_id().0);
                        }
                    }
                }
            }
            
            Ok(deleted_count)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }

    /// List all tables
    pub fn list_tables(&self) -> Vec<String> {
        self.catalog.list_tables()
    }
}
