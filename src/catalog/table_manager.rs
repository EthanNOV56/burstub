//! Table storage using Buffer Pool

use std::sync::Arc;

use crate::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool};
use crate::catalog::catalog::{Catalog, DataType, TableMetadata};
use crate::common::config::PageId;

/// Table heap - stores table data
pub struct TableHeap {
    /// Buffer pool manager
    bpm: Arc<dyn ManageBufferPool>,
    /// First page of the table (header page)
    first_page_id: PageId,
    /// Table metadata
    metadata: TableMetadata,
    /// In-memory row storage (for now)
    rows: std::sync::Mutex<Vec<Vec<String>>>,
}

impl TableHeap {
    /// Create a new table heap
    pub fn new(bpm: Arc<dyn ManageBufferPool>, metadata: TableMetadata) -> Result<Self, String> {
        // Allocate first page for table header
        let first_page_id = bpm.new_page().map_err(|_e| "Buffer pool error")?;
        
        Ok(Self {
            bpm,
            first_page_id,
            metadata,
            rows: std::sync::Mutex::new(Vec::new()),
        })
    }

    /// Insert a tuple (row) into the table
    pub fn insert(&self, values: &[String]) -> Result<usize, String> {
        let mut rows = self.rows.lock().unwrap();
        let row_id = rows.len();
        rows.push(values.to_vec());
        
        // Also allocate a page in buffer pool
        let _page_id = self.bpm.new_page().map_err(|_e| "Buffer pool error")?;
        
        Ok(row_id)
    }

    /// Scan all tuples
    pub fn scan(&self) -> Result<Vec<Vec<String>>, String> {
        let rows = self.rows.lock().unwrap();
        Ok(rows.clone())
    }

    /// Get row count
    pub fn row_count(&self) -> usize {
        let rows = self.rows.lock().unwrap();
        rows.len()
    }

    /// Get first page ID
    pub fn get_first_page_id(&self) -> PageId {
        self.first_page_id
    }
    
    /// Get all rows (mutable)
    pub fn get_rows(&self) -> std::sync::MutexGuard<'_, Vec<Vec<String>>> {
        self.rows.lock().unwrap()
    }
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

        // Create table heap
        let metadata = self.catalog.get_table(name).unwrap();
        let heap = TableHeap::new(self.bpm.clone(), metadata)?;
        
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
        let heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get(table_name) {
            heap.insert(&values)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }

    /// Select all rows
    pub fn select(&self, table_name: &str) -> Result<Vec<Vec<String>>, String> {
        let heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get(table_name) {
            heap.scan()
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }
    
    /// Update rows
    pub fn update(&self, table_name: &str, column: &str, value: &str, where_clause: Option<&str>) -> Result<usize, String> {
        let mut heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get(table_name) {
            let mut rows = heap.get_rows();
            let mut updated = 0;
            
            // Find column index
            let col_idx = heap.metadata.schema.iter()
                .position(|c| c.name == column)
                .ok_or_else(|| format!("Column '{}' not found", column))?;
            
            for row in rows.iter_mut() {
                // Simple WHERE clause: column = value (only supports equality)
                if where_clause.is_none() {
                    // No WHERE clause - update all rows
                    if col_idx < row.len() {
                        row[col_idx] = value.to_string();
                        updated += 1;
                    }
                }
                // TODO: Parse WHERE clause properly
            }
            
            Ok(updated)
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }
    
    /// Delete rows
    pub fn delete(&self, table_name: &str, where_clause: Option<&str>) -> Result<usize, String> {
        let mut heaps = self.table_heaps.lock().unwrap();
        
        if let Some(heap) = heaps.get(table_name) {
            let mut rows = heap.get_rows();
            let original_len = rows.len();
            
            // For now, delete all rows if no WHERE clause
            if where_clause.is_none() {
                rows.clear();
            }
            // TODO: Parse WHERE clause
            
            Ok(original_len - rows.len())
        } else {
            Err(format!("Table '{}' not found", table_name))
        }
    }

    /// List all tables
    pub fn list_tables(&self) -> Vec<String> {
        self.catalog.list_tables()
    }
}
