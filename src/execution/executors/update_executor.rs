//! Update Executor for BurstUB

use std::sync::Arc;

use crate::catalog::table_manager::TableManager;
use crate::execution::executor::{Executor, ExecutorError, ExecutorResult};
use crate::execution::plans::dml_plan::UpdatePlanNode;
use crate::execution::types::Tuple;

/// Update executor - updates tuples in a table
pub struct UpdateExecutor {
    plan: UpdatePlanNode,
    table_manager: Arc<TableManager>,
    // Track whether we've executed the update
    executed: bool,
    // Number of rows updated
    updated_count: usize,
}

impl UpdateExecutor {
    pub fn new(plan: UpdatePlanNode, table_manager: Arc<TableManager>) -> Self {
        Self {
            plan,
            table_manager,
            executed: false,
            updated_count: 0,
        }
    }
    
    /// Get the number of rows updated
    pub fn get_updated_count(&self) -> usize {
        self.updated_count
    }
}

impl Executor for UpdateExecutor {
    fn init(&mut self) -> ExecutorResult<()> {
        if self.executed {
            return Ok(());
        }
        
        let table_name = self.plan.table_name();
        
        // Check if table exists
        let tables = self.table_manager.list_tables();
        if !tables.contains(&table_name.to_string()) {
            return Err(ExecutorError::TableNotFound(table_name.to_string()));
        }
        
        // Reset state
        self.updated_count = 0;
        self.executed = false;
        
        Ok(())
    }

    fn next(&mut self) -> ExecutorResult<Option<Tuple>> {
        if self.executed {
            return Ok(None);
        }
        
        let table_name = self.plan.table_name();
        let updates = self.plan.updates();
        
        if updates.is_empty() {
            return Err(ExecutorError::Other("No columns to update".to_string()));
        }
        
        // Execute update with multiple columns and WHERE clause
        match self.table_manager.update_multiple(table_name, updates, self.plan.where_clause()) {
            Ok(count) => {
                self.updated_count = count;
                self.executed = true;
                
                // For UPDATE, we return a simple tuple indicating success
                let result_data = format!("UPDATED {} rows", count)
                    .into_bytes();
                Ok(Some(Tuple::new(result_data)))
            }
            Err(e) => {
                Err(ExecutorError::Other(format!("Failed to update rows: {}", e)))
            }
        }
    }

    fn output_schema(&self) -> &str {
        "UPDATE_RESULT"
    }
}