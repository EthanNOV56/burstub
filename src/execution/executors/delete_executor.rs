//! Delete Executor for BurstUB

use std::sync::Arc;

use crate::catalog::table_manager::TableManager;
use crate::execution::executor::{Executor, ExecutorError, ExecutorResult};
use crate::execution::plans::dml_plan::DeletePlanNode;
use crate::execution::types::Tuple;

/// Delete executor - deletes tuples from a table
pub struct DeleteExecutor {
    plan: DeletePlanNode,
    table_manager: Arc<TableManager>,
    // Track whether we've executed the delete
    executed: bool,
    // Number of rows deleted
    deleted_count: usize,
}

impl DeleteExecutor {
    pub fn new(plan: DeletePlanNode, table_manager: Arc<TableManager>) -> Self {
        Self {
            plan,
            table_manager,
            executed: false,
            deleted_count: 0,
        }
    }
    
    /// Get the number of rows deleted
    pub fn get_deleted_count(&self) -> usize {
        self.deleted_count
    }
}

impl Executor for DeleteExecutor {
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
        self.deleted_count = 0;
        self.executed = false;
        
        Ok(())
    }

    fn next(&mut self) -> ExecutorResult<Option<Tuple>> {
        if self.executed {
            return Ok(None);
        }
        
        let table_name = self.plan.table_name();
        
        // Execute delete (for now, delete all rows)
        // TODO: Support WHERE clause via child executor
        match self.table_manager.delete(table_name, None) {
            Ok(count) => {
                self.deleted_count = count;
                self.executed = true;
                
                // For DELETE, we return a simple tuple indicating success
                let result_data = format!("DELETED {} rows", count)
                    .into_bytes();
                Ok(Some(Tuple::new(result_data)))
            }
            Err(e) => {
                Err(ExecutorError::Other(format!("Failed to delete rows: {}", e)))
            }
        }
    }

    fn output_schema(&self) -> &str {
        "DELETE_RESULT"
    }
}