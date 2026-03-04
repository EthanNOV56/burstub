//! Planner for BurstUB
//! 
//! Converts bound statements to execution plans.

use crate::binder::{BoundStatement, BoundSelect, BoundInsert, BoundUpdate, BoundDelete};
use crate::execution::plans::seq_scan_plan::SeqScanPlanNode;
use crate::execution::plans::filter_plan::FilterPlanNode;
use crate::execution::plans::dml_plan::{InsertPlanNode, UpdatePlanNode, DeletePlanNode};

/// Plan node types for execution
pub enum Plan {
    SeqScan(SeqScanPlanNode),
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
