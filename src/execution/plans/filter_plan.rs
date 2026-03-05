//! Filter Plan Node

use std::any::Any;

use crate::execution::types::PlanType;

use super::plan_node::PlanNode;

/// Filter plan node - applies a predicate to filter tuples
pub struct FilterPlanNode {
    predicate: String,
    child: Option<Box<dyn PlanNode>>,
}

impl FilterPlanNode {
    pub fn new(predicate: String) -> Self {
        Self {
            predicate,
            child: None,
        }
    }

    pub fn with_child(mut self, child: Box<dyn PlanNode>) -> Self {
        self.child = Some(child);
        self
    }

    pub fn predicate(&self) -> &str {
        &self.predicate
    }
}

impl PlanNode for FilterPlanNode {
    fn get_plan_type(&self) -> PlanType {
        PlanType::Filter
    }

    fn output_schema(&self) -> String {
        if let Some(ref child) = self.child {
            child.output_schema()
        } else {
            String::new()
        }
    }

    fn children(&self) -> Vec<&dyn PlanNode> {
        if let Some(ref child) = self.child {
            vec![child.as_ref()]
        } else {
            Vec::new()
        }
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
}
