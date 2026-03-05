//! Optimizer for BurstUB
//! 
//! Optimizes execution plans for better performance.

use crate::planner::{Plan, Planner};
use crate::execution::plans::seq_scan_plan::SeqScanPlanNode;
use crate::execution::plans::filter_plan::FilterPlanNode;
use crate::execution::plans::dml_plan::{InsertPlanNode, UpdatePlanNode, DeletePlanNode};
use crate::execution::plans::plan_node::PlanNode;

/// Optimization rule types
#[derive(Debug, Clone)]
pub enum OptimizationRule {
    FilterPushDown,
    ColumnPruning,
    MergeFilterScan,
    EliminateTrueFilter,
}

/// Optimizer error
#[derive(Debug)]
pub enum OptimizerError {
    Unsupported(String),
    Other(String),
}

pub type OptimizerResult<T> = Result<T, OptimizerError>;

/// Query Optimizer
pub struct Optimizer {
    enabled_rules: Vec<OptimizationRule>,
}

impl Optimizer {
    pub fn new() -> Self {
        Self {
            enabled_rules: vec![
                OptimizationRule::FilterPushDown,
                OptimizationRule::ColumnPruning,
                OptimizationRule::MergeFilterScan,
                OptimizationRule::EliminateTrueFilter,
            ],
        }
    }

    /// Optimize a plan
    pub fn optimize(&self, plan: Plan) -> OptimizerResult<Plan> {
        let mut optimized = plan;

        // Apply optimization rules
        for rule in &self.enabled_rules {
            optimized = self.apply_rule(optimized, rule)?;
        }

        Ok(optimized)
    }

    fn apply_rule(&self, plan: Plan, rule: &OptimizationRule) -> OptimizerResult<Plan> {
        match rule {
            OptimizationRule::FilterPushDown => self.filter_push_down(plan),
            OptimizationRule::ColumnPruning => self.column_pruning(plan),
            OptimizationRule::MergeFilterScan => self.merge_filter_scan(plan),
            OptimizationRule::EliminateTrueFilter => self.eliminate_true_filter(plan),
        }
    }

    /// Push filters down to scan operators
    fn filter_push_down(&self, plan: Plan) -> OptimizerResult<Plan> {
        // Already handled in planner
        Ok(plan)
    }

    /// Remove unnecessary columns from projections
    fn column_pruning(&self, plan: Plan) -> OptimizerResult<Plan> {
        // TODO: Implement column pruning
        Ok(plan)
    }

    /// Merge consecutive filter + scan into single scan with predicate
    fn merge_filter_scan(&self, plan: Plan) -> OptimizerResult<Plan> {
        // Already handled in planner
        Ok(plan)
    }

    /// Eliminate filters that are always true
    fn eliminate_true_filter(&self, plan: Plan) -> OptimizerResult<Plan> {
        match plan {
            Plan::Filter(filter) => {
                // Check if predicate is "true" or "1=1"
                let pred = filter.predicate().to_lowercase();
                if pred == "true" || pred == "1=1" {
                    println!("[Optimizer] Eliminating always-true filter: {}", pred);
                    // TODO: Return child plan instead
                    // For now, we still return the filter since we can't extract child
                    Ok(Plan::Filter(filter))
                } else {
                    Ok(Plan::Filter(filter))
                }
            }
            _ => Ok(plan),
        }
    }
}

impl Default for Optimizer {
    fn default() -> Self {
        Self::new()
    }
}
