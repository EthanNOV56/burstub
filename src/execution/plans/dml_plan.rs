//! DML Plan Nodes (Insert, Update, Delete)

use std::any::Any;

use crate::execution::types::PlanType;

use super::plan_node::PlanNode;

/// Insert plan node - inserts tuples into a table
#[derive(Clone)]
pub struct InsertPlanNode {
    table_name: String,
    values: Vec<Vec<String>>,  // Values to insert (multiple rows)
}

impl InsertPlanNode {
    pub fn new(table_name: String, values: Vec<Vec<String>>) -> Self {
        Self {
            table_name,
            values,
        }
    }

    pub fn table_name(&self) -> &str {
        &self.table_name
    }

    pub fn values(&self) -> &[Vec<String>] {
        &self.values
    }
}

impl PlanNode for InsertPlanNode {
    fn get_plan_type(&self) -> PlanType {
        PlanType::Insert
    }

    fn output_schema(&self) -> String {
        "INSERT".to_string()
    }

    fn children(&self) -> Vec<&dyn PlanNode> {
        Vec::new()
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Update plan node - updates tuples in a table
#[derive(Clone)]
pub struct UpdatePlanNode {
    table_name: String,
    updates: Vec<(String, String)>,  // (column, value) pairs
    where_clause: Option<String>,     // Optional WHERE clause
}

impl UpdatePlanNode {
    pub fn new(table_name: String, updates: Vec<(String, String)>) -> Self {
        Self {
            table_name,
            updates,
            where_clause: None,
        }
    }
    
    pub fn with_where_clause(mut self, where_clause: String) -> Self {
        self.where_clause = Some(where_clause);
        self
    }

    pub fn table_name(&self) -> &str {
        &self.table_name
    }

    pub fn updates(&self) -> &[(String, String)] {
        &self.updates
    }
    
    pub fn where_clause(&self) -> Option<&str> {
        self.where_clause.as_deref()
    }
}

impl PlanNode for UpdatePlanNode {
    fn get_plan_type(&self) -> PlanType {
        PlanType::Update
    }

    fn output_schema(&self) -> String {
        "UPDATE".to_string()
    }

    fn children(&self) -> Vec<&dyn PlanNode> {
        Vec::new()
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Delete plan node - deletes tuples from a table
#[derive(Clone)]
pub struct DeletePlanNode {
    table_name: String,
}

impl DeletePlanNode {
    pub fn new(table_name: String) -> Self {
        Self { table_name }
    }

    pub fn table_name(&self) -> &str {
        &self.table_name
    }
}

impl PlanNode for DeletePlanNode {
    fn get_plan_type(&self) -> PlanType {
        PlanType::Delete
    }

    fn output_schema(&self) -> String {
        "DELETE".to_string()
    }

    fn children(&self) -> Vec<&dyn PlanNode> {
        Vec::new()
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
}
