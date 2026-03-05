//! Index Scan Plan Node

use std::any::Any;

use crate::execution::types::PlanType;

use super::plan_node::PlanNode;

/// Index scan plan node
#[derive(Debug, Clone)]
pub struct IndexScanPlanNode {
    table_name: String,
    index_name: String,
    /// Optional range predicate: "column > value", "column >= value", etc.
    /// If None, scan all entries in the index
    range_predicate: Option<String>,
    /// Whether to scan in ascending order (true) or descending order (false)
    ascending: bool,
}

impl IndexScanPlanNode {
    pub fn new(table_name: String, index_name: String) -> Self {
        Self {
            table_name,
            index_name,
            range_predicate: None,
            ascending: true,
        }
    }

    pub fn with_range_predicate(mut self, predicate: String) -> Self {
        self.range_predicate = Some(predicate);
        self
    }

    pub fn with_ascending(mut self, ascending: bool) -> Self {
        self.ascending = ascending;
        self
    }

    pub fn table_name(&self) -> &str {
        &self.table_name
    }

    pub fn index_name(&self) -> &str {
        &self.index_name
    }

    pub fn range_predicate(&self) -> Option<&String> {
        self.range_predicate.as_ref()
    }

    pub fn is_ascending(&self) -> bool {
        self.ascending
    }
}

impl PlanNode for IndexScanPlanNode {
    fn get_plan_type(&self) -> PlanType {
        PlanType::IndexScan
    }

    fn output_schema(&self) -> String {
        // Return table name as schema for now
        self.table_name.clone()
    }

    fn children(&self) -> Vec<&dyn PlanNode> {
        Vec::new()
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
}