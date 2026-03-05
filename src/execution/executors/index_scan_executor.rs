//! Index Scan Executor

use std::sync::Arc;

use crate::catalog::catalog::CatalogImpl;
use crate::catalog::table_manager::TableManager;
use crate::execution::executor::{Executor, ExecutorError, ExecutorResult};
use crate::execution::plans::index_scan_plan::IndexScanPlanNode;
use crate::execution::types::Tuple;

/// Index scan executor
pub struct IndexScanExecutor {
    plan: IndexScanPlanNode,
    table_manager: Arc<TableManager>,
    catalog: Arc<dyn CatalogImpl>,
    // Rows retrieved during init()
    rows: Vec<Vec<String>>,
    // Current row index
    current_row: usize,
    initialized: bool,
}

impl IndexScanExecutor {
    pub fn new(
        plan: IndexScanPlanNode, 
        table_manager: Arc<TableManager>,
        catalog: Arc<dyn CatalogImpl>
    ) -> Self {
        Self {
            plan,
            table_manager,
            catalog,
            rows: Vec::new(),
            current_row: 0,
            initialized: false,
        }
    }
}

impl Executor for IndexScanExecutor {
    fn init(&mut self) -> ExecutorResult<()> {
        if self.initialized {
            return Ok(());
        }
        
        let table_name = self.plan.table_name();
        let index_name = self.plan.index_name();
        
        // Check if table exists
        let tables = self.table_manager.list_tables();
        if !tables.contains(&table_name.to_string()) {
            return Err(ExecutorError::TableNotFound(table_name.to_string()));
        }
        
        // TODO: Get index metadata from catalog
        // For now, we'll just do a sequential scan as a placeholder
        // This should be replaced with actual index lookup
        
        println!("[IndexScanExecutor] Using index '{}' on table '{}' (placeholder - using sequential scan)", 
                 index_name, table_name);
        
        // Placeholder: Get all rows from the table (sequential scan)
        match self.table_manager.select(table_name) {
            Ok(rows) => {
                self.rows = rows;
                self.current_row = 0;
                self.initialized = true;
                Ok(())
            }
            Err(e) => {
                Err(ExecutorError::Other(format!("Failed to scan table via index: {}", e)))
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
        let row_data = row.join(",");
        let tuple_data = row_data.into_bytes();
        
        Ok(Some(Tuple::new(tuple_data)))
    }

    fn output_schema(&self) -> &str {
        &self.plan.table_name()
    }
}