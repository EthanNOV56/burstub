//! Table storage using Buffer Pool

use std::sync::Arc;

use crate::buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool};
use crate::catalog::catalog::{Catalog, DataType, TableMetadata};
use crate::common::config::PageId;

/// Table heap - stores table data in buffer pool pages
pub struct TableHeap {
    /// Buffer pool manager
    bpm: Arc<dyn ManageBufferPool>,
    /// First page of the table (header page)
    first_page_id: PageId,
    /// Table metadata
    metadata: TableMetadata,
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
        })
    }

    /// Insert a tuple (row) into the table
    pub fn insert(&self, values: &[String]) -> Result<usize, String> {
        // For simplicity, we'll just allocate a new page for each insert
        // In a real implementation, this would use page slots
        let page_id = self.bpm.new_page().map_err(|_e| "Buffer pool error")?;
        
        Ok(page_id.0 as usize)
    }

    /// Scan all tuples
    pub fn scan(&self) -> Result<Vec<Vec<String>>, String> {
        // Placeholder: return empty result
        Ok(Vec::new())
    }

    /// Get first page ID
    pub fn get_first_page_id(&self) -> PageId {
        self.first_page_id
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

    /// List all tables
    pub fn list_tables(&self) -> Vec<String> {
        self.catalog.list_tables()
    }
}
