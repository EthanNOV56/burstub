use crate::{
    buffer::buffer_pool_manager::ManageBufferPool, concurrency::lock_manager::ManageLock,
    recovery::simple_log_manager::ManageLog,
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
    /// Indexes defined on this table
    pub indexes: Vec<IndexMetadata>,
}

/// Column information
#[derive(Debug, Clone)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: DataType,
}

/// Index metadata
#[derive(Debug, Clone)]
pub struct IndexMetadata {
    pub name: String,
    pub index_id: i32,
    pub table_name: String,
    pub column_names: Vec<String>,
    pub index_type: IndexType,
    pub is_unique: bool,
}

/// Index type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexType {
    BPlusTree,
    Hash,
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
    next_index_id: Mutex<i32>,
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
            next_index_id: Mutex::new(0),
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
            indexes: Vec::new(),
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

    /// Create a new index
    pub fn create_index(
        &self, 
        name: &str, 
        table_name: &str, 
        column_names: Vec<String>, 
        index_type: IndexType,
        is_unique: bool
    ) -> Result<i32, String> {
        let mut tables = self.tables.lock().unwrap();
        
        // Check if table exists
        let table_metadata = tables.get_mut(table_name)
            .ok_or_else(|| format!("Table '{}' does not exist", table_name))?;
        
        // Check if column names exist in table schema
        for column_name in &column_names {
            if !table_metadata.schema.iter().any(|col| &col.name == column_name) {
                return Err(format!("Column '{}' does not exist in table '{}'", column_name, table_name));
            }
        }
        
        // Check if index name already exists for this table
        if table_metadata.indexes.iter().any(|idx| idx.name == name) {
            return Err(format!("Index '{}' already exists on table '{}'", name, table_name));
        }
        
        let index_id = {
            let mut next_id = self.next_index_id.lock().unwrap();
            let id = *next_id;
            *next_id += 1;
            id
        };
        
        let index_metadata = IndexMetadata {
            name: name.to_string(),
            index_id,
            table_name: table_name.to_string(),
            column_names,
            index_type,
            is_unique,
        };
        
        table_metadata.indexes.push(index_metadata);
        
        Ok(index_id)
    }

    /// Drop an index
    pub fn drop_index(&self, table_name: &str, index_name: &str) -> Result<(), String> {
        let mut tables = self.tables.lock().unwrap();
        
        let table_metadata = tables.get_mut(table_name)
            .ok_or_else(|| format!("Table '{}' does not exist", table_name))?;
        
        let original_len = table_metadata.indexes.len();
        table_metadata.indexes.retain(|idx| idx.name != index_name);
        
        if table_metadata.indexes.len() == original_len {
            return Err(format!("Index '{}' does not exist on table '{}'", index_name, table_name));
        }
        
        Ok(())
    }

    /// Get indexes for a table
    pub fn get_indexes(&self, table_name: &str) -> Result<Vec<IndexMetadata>, String> {
        let tables = self.tables.lock().unwrap();
        
        let table_metadata = tables.get(table_name)
            .ok_or_else(|| format!("Table '{}' does not exist", table_name))?;
        
        Ok(table_metadata.indexes.clone())
    }

    /// Get a specific index by name
    pub fn get_index(&self, table_name: &str, index_name: &str) -> Result<IndexMetadata, String> {
        let tables = self.tables.lock().unwrap();
        
        let table_metadata = tables.get(table_name)
            .ok_or_else(|| format!("Table '{}' does not exist", table_name))?;
        
        table_metadata.indexes.iter()
            .find(|idx| idx.name == index_name)
            .cloned()
            .ok_or_else(|| format!("Index '{}' does not exist on table '{}'", index_name, table_name))
    }

    /// Check if an index exists
    pub fn index_exists(&self, table_name: &str, index_name: &str) -> bool {
        let tables = self.tables.lock().unwrap();
        
        tables.get(table_name)
            .map_or(false, |table| 
                table.indexes.iter().any(|idx| idx.name == index_name))
    }
}
