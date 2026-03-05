//! Insert Executor for BurstUB

use std::sync::Arc;

use crate::catalog::table_manager::TableManager;
use crate::execution::executor::{Executor, ExecutorError, ExecutorResult};
use crate::execution::plans::dml_plan::InsertPlanNode;
use crate::execution::types::Tuple;

/// Insert executor - inserts tuples into a table
pub struct InsertExecutor {
    plan: InsertPlanNode,
    table_manager: Arc<TableManager>,
    // Track which rows have been inserted
    current_row: usize,
    // Store the inserted row IDs
    inserted_rows: Vec<usize>,
    initialized: bool,
}

impl InsertExecutor {
    pub fn new(plan: InsertPlanNode, table_manager: Arc<TableManager>) -> Self {
        Self {
            plan,
            table_manager,
            current_row: 0,
            inserted_rows: Vec::new(),
            initialized: false,
        }
    }
    
    /// Get the number of rows inserted
    pub fn get_inserted_count(&self) -> usize {
        self.inserted_rows.len()
    }
    
    /// Get the row IDs of inserted rows
    pub fn get_inserted_row_ids(&self) -> &[usize] {
        &self.inserted_rows
    }
}

impl Executor for InsertExecutor {
    fn init(&mut self) -> ExecutorResult<()> {
        if self.initialized {
            return Ok(());
        }
        
        let table_name = self.plan.table_name();
        let values = self.plan.values();
        
        // Check if table exists
        let tables = self.table_manager.list_tables();
        if !tables.contains(&table_name.to_string()) {
            return Err(ExecutorError::TableNotFound(table_name.to_string()));
        }
        
        // Initialize - we'll insert rows in the next() method
        self.current_row = 0;
        self.inserted_rows.clear();
        self.initialized = true;
        
        Ok(())
    }

    fn next(&mut self) -> ExecutorResult<Option<Tuple>> {
        if !self.initialized {
            return Err(ExecutorError::Other("Executor not initialized".to_string()));
        }
        
        // If we've already processed all rows, return None
        if self.current_row >= self.plan.values().len() {
            return Ok(None);
        }
        
        let table_name = self.plan.table_name();
        let values = &self.plan.values()[self.current_row];
        
        // Insert the row
        match self.table_manager.insert(table_name, values.clone()) {
            Ok(row_id) => {
                self.inserted_rows.push(row_id);
                self.current_row += 1;
                
                // For INSERT, we return a simple tuple indicating success
                // In a real implementation, this might return the inserted row
                let result_data = format!("INSERTED row {} with ID: {}", self.current_row, row_id)
                    .into_bytes();
                Ok(Some(Tuple::new(result_data)))
            }
            Err(e) => {
                Err(ExecutorError::Other(format!("Failed to insert row: {}", e)))
            }
        }
    }

    fn output_schema(&self) -> &str {
        "INSERT_RESULT"
    }
}