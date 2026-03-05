//! Planner for BurstUB
//! 
//! Converts bound statements to execution plans.

use crate::binder::{BoundStatement, BoundSelect, BoundInsert, BoundUpdate, BoundDelete};
use crate::execution::plans::seq_scan_plan::SeqScanPlanNode;
use crate::execution::plans::index_scan_plan::IndexScanPlanNode;
use crate::execution::plans::filter_plan::FilterPlanNode;
use crate::execution::plans::dml_plan::{InsertPlanNode, UpdatePlanNode, DeletePlanNode};
use crate::execution::plans::plan_node::{PlanNode, AbstractPlanNode};

/// Plan node types for execution
pub enum Plan {
    SeqScan(SeqScanPlanNode),
    IndexScan(IndexScanPlanNode),
    Filter(FilterPlanNode),
    Insert(InsertPlanNode),
    Update(UpdatePlanNode),
    Delete(DeletePlanNode),
    CreateTable,
    DropTable,
    ShowTables,
}

impl Clone for Plan {
    fn clone(&self) -> Self {
        match self {
            Plan::SeqScan(s) => Plan::SeqScan(s.clone()),
            Plan::IndexScan(i) => Plan::IndexScan(i.clone()),
            Plan::Filter(_) => Plan::Filter(FilterPlanNode::new("".to_string())), // Simplified
            Plan::Insert(i) => Plan::Insert(i.clone()),
            Plan::Update(u) => Plan::Update(u.clone()),
            Plan::Delete(d) => Plan::Delete(d.clone()),
            Plan::CreateTable => Plan::CreateTable,
            Plan::DropTable => Plan::DropTable,
            Plan::ShowTables => Plan::ShowTables,
        }
    }
}

impl std::fmt::Debug for Plan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Plan::SeqScan(_) => write!(f, "Plan::SeqScan(...)"),
            Plan::IndexScan(_) => write!(f, "Plan::IndexScan(...)"),
            Plan::Filter(_) => write!(f, "Plan::Filter(...)"),
            Plan::Insert(_) => write!(f, "Plan::Insert(...)"),
            Plan::Update(_) => write!(f, "Plan::Update(...)"),
            Plan::Delete(_) => write!(f, "Plan::Delete(...)"),
            Plan::CreateTable => write!(f, "Plan::CreateTable"),
            Plan::DropTable => write!(f, "Plan::DropTable"),
            Plan::ShowTables => write!(f, "Plan::ShowTables"),
        }
    }
}

/// Planner error
#[derive(Debug)]
pub enum PlannerError {
    Unsupported(String),
    Other(String),
}

pub type PlannerResult<T> = Result<T, PlannerError>;

/// Query Planner
pub struct Planner;

impl Planner {
    pub fn new() -> Self {
        Self
    }

    /// Create a plan from a bound statement
    pub fn create_plan(&self, statement: BoundStatement) -> PlannerResult<Plan> {
        match statement {
            BoundStatement::Select(sel) => self.create_select_plan(sel),
            BoundStatement::Insert(ins) => self.create_insert_plan(ins),
            BoundStatement::Update(upd) => self.create_update_plan(upd),
            BoundStatement::Delete(del) => self.create_delete_plan(del),
            BoundStatement::CreateTable(_) => Ok(Plan::CreateTable),
            BoundStatement::DropTable(_) => Ok(Plan::DropTable),
            BoundStatement::ShowTables => Ok(Plan::ShowTables),
        }
    }

    fn create_select_plan(&self, sel: BoundSelect) -> PlannerResult<Plan> {
        // Create sequential scan plan
        let seq_scan = SeqScanPlanNode::new(sel.table_name.clone());

        // If there's a WHERE clause, wrap in filter
        if let Some(predicate) = sel.where_clause {
            let filter = FilterPlanNode::new(predicate)
                .with_child(Box::new(seq_scan));
            Ok(Plan::Filter(filter))
        } else {
            Ok(Plan::SeqScan(seq_scan))
        }
    }

    fn create_insert_plan(&self, ins: BoundInsert) -> PlannerResult<Plan> {
        let insert_plan = InsertPlanNode::new(ins.table_name, ins.values);
        Ok(Plan::Insert(insert_plan))
    }

    fn create_update_plan(&self, upd: BoundUpdate) -> PlannerResult<Plan> {
        let update_plan = UpdatePlanNode::new(upd.table_name, upd.set);
        Ok(Plan::Update(update_plan))
    }

    fn create_delete_plan(&self, del: BoundDelete) -> PlannerResult<Plan> {
        let delete_plan = DeletePlanNode::new(del.table_name);
        Ok(Plan::Delete(delete_plan))
    }
}

impl Default for Planner {
    fn default() -> Self {
        Self::new()
    }
}

impl Plan {
    /// Convert Plan to Box<dyn PlanNode> for execution
    pub fn to_plan_node(self) -> Box<dyn PlanNode> {
        match self {
            Plan::SeqScan(plan) => Box::new(plan),
            Plan::IndexScan(plan) => Box::new(plan),
            Plan::Filter(plan) => Box::new(plan),
            Plan::Insert(plan) => Box::new(plan),
            Plan::Update(plan) => Box::new(plan),
            Plan::Delete(plan) => Box::new(plan),
            Plan::CreateTable => {
                // Create a simple plan node for DDL operations
                Box::new(AbstractPlanNode::new(
                    crate::execution::types::PlanType::InitCheck,
                    "CREATE_TABLE".to_string()
                ))
            }
            Plan::DropTable => {
                Box::new(AbstractPlanNode::new(
                    crate::execution::types::PlanType::InitCheck,
                    "DROP_TABLE".to_string()
                ))
            }
            Plan::ShowTables => {
                Box::new(AbstractPlanNode::new(
                    crate::execution::types::PlanType::InitCheck,
                    "SHOW_TABLES".to_string()
                ))
            }
        }
    }
    
    /// Get the plan type
    pub fn plan_type(&self) -> crate::execution::types::PlanType {
        match self {
            Plan::SeqScan(_) => crate::execution::types::PlanType::SeqScan,
            Plan::IndexScan(_) => crate::execution::types::PlanType::IndexScan,
            Plan::Filter(_) => crate::execution::types::PlanType::Filter,
            Plan::Insert(_) => crate::execution::types::PlanType::Insert,
            Plan::Update(_) => crate::execution::types::PlanType::Update,
            Plan::Delete(_) => crate::execution::types::PlanType::Delete,
            Plan::CreateTable => crate::execution::types::PlanType::InitCheck,
            Plan::DropTable => crate::execution::types::PlanType::InitCheck,
            Plan::ShowTables => crate::execution::types::PlanType::InitCheck,
        }
    }
}
