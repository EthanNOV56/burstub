//! Plan node types for BurstUB

use std::any::Any;

use crate::execution::types::PlanType;

/// Abstract plan node trait
pub trait PlanNode: Send {
    /// Get plan type
    fn get_plan_type(&self) -> PlanType;
    
    /// Get output schema (as string for now)
    fn output_schema(&self) -> String;
    
    /// Get children plan nodes
    fn children(&self) -> Vec<&dyn PlanNode>;
    
    /// Downcast to Any for type checking
    fn as_any(&self) -> &dyn Any;
}

/// Simple plan node wrapper
pub struct AbstractPlanNode {
    plan_type: PlanType,
    output_schema: String,
    children: Vec<Box<dyn PlanNode>>,
}

impl AbstractPlanNode {
    pub fn new(plan_type: PlanType, output_schema: String) -> Self {
        Self {
            plan_type,
            output_schema,
            children: Vec::new(),
        }
    }
    
    pub fn with_children(mut self, children: Vec<Box<dyn PlanNode>>) -> Self {
        self.children = children;
        self
    }
}

impl PlanNode for AbstractPlanNode {
    fn get_plan_type(&self) -> PlanType {
        self.plan_type
    }
    
    fn output_schema(&self) -> String {
        self.output_schema.clone()
    }
    
    fn children(&self) -> Vec<&dyn PlanNode> {
        self.children.iter().map(|c| c.as_ref()).collect()
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
}
