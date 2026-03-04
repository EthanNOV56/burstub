use crate::{
    buffer::buffer_pool_manager::ManageBufferPool, concurrency::lock_manager::ManageLock,
    recovery::log_manager::ManageLog,
};

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub trait CatalogImpl: Send + Sync {}

/// Table metadata
#[derive(Debug, Clone)]
pub struct TableMetadata {
    pub name: String,
    pub schema: Vec<ColumnInfo>,
    pub table_id: i32,
}

/// Column information
#[derive(Debug, Clone)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: DataType,
}

/// Data types supported
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    Int,
    Varchar,
    Float,
    Double,
    Boolean,
    Date,
    Timestamp,
}

impl DataType {
    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "INT" | "INTEGER" => DataType::Int,
            "VARCHAR" | "TEXT" | "STRING" => DataType::Varchar,
            "FLOAT" | "REAL" => DataType::Float,
            "DOUBLE" | "DECIMAL" => DataType::Double,
            "BOOL" | "BOOLEAN" => DataType::Boolean,
            "DATE" => DataType::Date,
            "TIMESTAMP" => DataType::Timestamp,
            _ => DataType::Varchar, // Default
        }
    }
}

pub struct Catalog {
    tables: Mutex<HashMap<String, TableMetadata>>,
    next_table_id: Mutex<i32>,
}

impl CatalogImpl for Catalog {}

impl Catalog {
    pub fn new(
        _bpm: Arc<dyn ManageBufferPool>,
        _lkm: Option<Arc<dyn ManageLock>>,
        _lgm: Option<Arc<dyn ManageLog>>,
    ) -> Self {
        Self {
            tables: Mutex::new(HashMap::new()),
            next_table_id: Mutex::new(0),
        }
    }

    /// Create a new table
    pub fn create_table(&self, name: &str, columns: Vec<ColumnInfo>) -> Result<i32, String> {
        let mut tables = self.tables.lock().unwrap();
        
        if tables.contains_key(name) {
            return Err(format!("Table '{}' already exists", name));
        }
        
        let table_id = {
            let mut next_id = self.next_table_id.lock().unwrap();
            let id = *next_id;
            *next_id += 1;
            id
        };
        
        let metadata = TableMetadata {
            name: name.to_string(),
            schema: columns,
            table_id,
        };
        
        tables.insert(name.to_string(), metadata);
        
        Ok(table_id)
    }

    /// Drop a table
    pub fn drop_table(&self, name: &str) -> Result<(), String> {
        let mut tables = self.tables.lock().unwrap();
        
        if tables.remove(name).is_none() {
            return Err(format!("Table '{}' does not exist", name));
        }
        
        Ok(())
    }

    /// Get table metadata
    pub fn get_table(&self, name: &str) -> Option<TableMetadata> {
        let tables = self.tables.lock().unwrap();
        tables.get(name).cloned()
    }

    /// List all tables
    pub fn list_tables(&self) -> Vec<String> {
        let tables = self.tables.lock().unwrap();
        tables.keys().cloned().collect()
    }

    /// Check if table exists
    pub fn table_exists(&self, name: &str) -> bool {
        let tables = self.tables.lock().unwrap();
        tables.contains_key(name)
    }

    /// Get table ID
    pub fn get_table_id(&self, name: &str) -> Option<i32> {
        let tables = self.tables.lock().unwrap();
        tables.get(name).map(|t| t.table_id)
    }
}
