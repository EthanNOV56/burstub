//! Sequential Scan Executor

use std::sync::Arc;

use crate::catalog::table_manager::TableManager;
use crate::execution::executor::{Executor, ExecutorError, ExecutorResult};
use crate::execution::plans::seq_scan_plan::SeqScanPlanNode;
use crate::execution::types::Tuple;

/// Sequential scan executor
pub struct SeqScanExecutor {
    plan: SeqScanPlanNode,
    table_manager: Arc<TableManager>,
    // Rows retrieved during init()
    rows: Vec<Vec<String>>,
    // Current row index
    current_row: usize,
    initialized: bool,
}

impl SeqScanExecutor {
    pub fn new(plan: SeqScanPlanNode, table_manager: Arc<TableManager>) -> Self {
        Self {
            plan,
            table_manager,
            rows: Vec::new(),
            current_row: 0,
            initialized: false,
        }
    }
}

impl Executor for SeqScanExecutor {
    fn init(&mut self) -> ExecutorResult<()> {
        if self.initialized {
            return Ok(());
        }
        
        let table_name = self.plan.table_name();
        
        // Check if table exists
        let tables = self.table_manager.list_tables();
        if !tables.contains(&table_name.to_string()) {
            return Err(ExecutorError::TableNotFound(table_name.to_string()));
        }
        
        // Get all rows from the table
        match self.table_manager.select(table_name) {
            Ok(rows) => {
                self.rows = rows;
                self.current_row = 0;
                self.initialized = true;
                Ok(())
            }
            Err(e) => {
                Err(ExecutorError::Other(format!("Failed to scan table: {}", e)))
            }
        }
    }

    fn next(&mut self) -> ExecutorResult<Option<Tuple>> {
        if !self.initialized {
            return Err(ExecutorError::Other("Executor not initialized".to_string()));
        }

        // Check if we have more rows
        if self.current_row >= self.rows.len() {
            return Ok(None);
        }
        
        // Get the current row
        let row = &self.rows[self.current_row];
        self.current_row += 1;
        
        // Convert row to tuple data
        // For now, we'll join values with commas as a simple serialization
        // In a real implementation, this would use proper serialization based on schema
        let row_data = row.join(",");
        let tuple_data = row_data.into_bytes();
        
        Ok(Some(Tuple::new(tuple_data)))
    }

    fn output_schema(&self) -> &str {
        &self.plan.table_name()
    }
}
