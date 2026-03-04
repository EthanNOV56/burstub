//! Sequential Scan Executor

use std::sync::Arc;

use crate::buffer::buffer_pool_manager::ManageBufferPool;
use crate::execution::types::Tuple;

use crate::execution::executor::{Executor, ExecutorError, ExecutorResult};
use crate::execution::plans::seq_scan_plan::SeqScanPlanNode;

/// Sequential scan executor
pub struct SeqScanExecutor {
    plan: SeqScanPlanNode,
    bpm: Arc<dyn ManageBufferPool>,
    // TODO: Add catalog reference for schema
    initialized: bool,
}

impl SeqScanExecutor {
    pub fn new(plan: SeqScanPlanNode, bpm: Arc<dyn ManageBufferPool>) -> Self {
        Self {
            plan,
            bpm,
            initialized: false,
        }
    }
}

impl Executor for SeqScanExecutor {
    fn init(&mut self) -> ExecutorResult<()> {
        self.initialized = true;
        Ok(())
    }

    fn next(&mut self) -> ExecutorResult<Option<Tuple>> {
        if !self.initialized {
            return Err(ExecutorError::Other("Executor not initialized".to_string()));
        }

        // TODO: Implement actual sequential scan
        // - Get table schema from catalog
        // - Iterate through pages
        // - Apply filter if present
        // - Return tuples

        Ok(None)
    }

    fn output_schema(&self) -> &str {
        &self.plan.table_name()
    }
}
