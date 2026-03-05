//! Seq Scan Plan Node

use std::any::Any;

use crate::execution::types::PlanType;

use super::plan_node::PlanNode;

/// Sequential scan plan node
#[derive(Debug, Clone)]
pub struct SeqScanPlanNode {
    table_name: String,
    filter_predicate: Option<String>,
}

impl SeqScanPlanNode {
    pub fn new(table_name: String) -> Self {
        Self {
            table_name,
            filter_predicate: None,
        }
    }

    pub fn with_filter(mut self, predicate: String) -> Self {
        self.filter_predicate = Some(predicate);
        self
    }

    pub fn table_name(&self) -> &str {
        &self.table_name
    }

    pub fn filter(&self) -> Option<&String> {
        self.filter_predicate.as_ref()
    }
}

impl PlanNode for SeqScanPlanNode {
    fn get_plan_type(&self) -> PlanType {
        PlanType::SeqScan
    }

    fn output_schema(&self) -> String {
        // Simplified: return table name as schema for now
        self.table_name.clone()
    }

    fn children(&self) -> Vec<&dyn PlanNode> {
        Vec::new()
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
}
