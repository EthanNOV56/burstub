//! Table storage using Buffer Pool

use std::sync::Arc;

use crate::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool};
use crate::catalog::catalog::{Catalog, DataType, TableMetadata};
use crate::common::config::PageId;
use crate::storage::table::{TableHeap as StorageTableHeap, Tuple, TupleMeta};
use crate::common::rid::RID;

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
    /// Table heaps (table_name -> TableHeap)
    table_heaps: std::sync::Mutex<std::collections::HashMap<String, TableHeap>>,
}

impl TableManager {
    pub fn new(catalog: Arc<Catalog>, bpm: Arc<dyn ManageBufferPool>) -> Self {
        Self {
            catalog,
            bpm,
            table_heaps: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Create a new table
    pub fn create_table(&self, name: &str, columns: Vec<(String, String)>) -> Result<(), String> {
        // Check if table already exists
        if self.catalog.table_exists(name) {
            return Err(format!("Table '{}' already exists", name));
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
    
    /// Update rows (single column)
    pub fn update(&self, table_name: &str, column: &str, value: &str, where_clause: Option<&str>) -> Result<usize, String> {
        let updates = vec![(column.to_string(), value.to_string())];
        self.update_multiple(table_name, &updates, where_clause)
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

    /// List all tables
    pub fn list_tables(&self) -> Vec<String> {
        self.catalog.list_tables()
    }
}
