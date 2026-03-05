//! Execution Engine for BurstUB
//! 
//! The execution engine is responsible for executing query plans and producing results.

use std::sync::Arc;

use crate::buffer::buffer_pool_manager::ManageBufferPool;
use crate::catalog::catalog::CatalogImpl;
use crate::catalog::table_manager::TableManager;
use crate::concurrency::transaction_manager::ManageTransaction;
use crate::optimizer::Optimizer;
use crate::planner::Plan;

use super::executor::Executor;
use super::types::{Tuple, PlanType};
use super::plans::plan_node::PlanNode;
use super::plans::seq_scan_plan::SeqScanPlanNode;
use super::plans::index_scan_plan::IndexScanPlanNode;
use super::plans::filter_plan::FilterPlanNode;
use super::plans::dml_plan::{InsertPlanNode, UpdatePlanNode, DeletePlanNode};
use super::executors::seq_scan_executor::SeqScanExecutor;
use super::executors::index_scan_executor::IndexScanExecutor;
use super::executors::insert_executor::InsertExecutor;
use super::executors::filter_executor::FilterExecutor;
use super::executors::delete_executor::DeleteExecutor;
use super::executors::update_executor::UpdateExecutor;

/// Execution engine for executing query plans
pub struct ExecutionEngine {
    // Buffer pool manager
    bpm: Arc<dyn ManageBufferPool>,
    // Transaction manager
    txnm: Arc<dyn ManageTransaction>,
    // Catalog
    catalog: Arc<dyn CatalogImpl>,
    // Table manager
    table_manager: Arc<TableManager>,
    // Query optimizer
    optimizer: Optimizer,
}

impl ExecutionEngine {
    /// Create a new execution engine
    pub fn new(
        bpm: Arc<dyn ManageBufferPool>,
        txnm: Arc<dyn ManageTransaction>,
        ctl: Arc<dyn CatalogImpl>,
        table_manager: Arc<TableManager>,
    ) -> Self {
        Self {
            bpm,
            txnm,
            catalog: ctl,
            table_manager,
            optimizer: Optimizer::new(),
        }
    }

    /// Execute a plan and return results
    pub fn execute(&self, plan: &dyn PlanNode) -> Result<Vec<Tuple>, String> {
        match plan.get_plan_type() {
            PlanType::SeqScan => {
                // Try to downcast to SeqScanPlanNode
                // Note: This is a workaround - in a real implementation,
                // we'd have better type handling
                self.execute_seq_scan(plan)
            }
            PlanType::IndexScan => {
                self.execute_index_scan(plan)
            }
            PlanType::Insert => {
                self.execute_insert(plan)
            }
            PlanType::Update => {
                self.execute_update(plan)
            }
            PlanType::Delete => {
                self.execute_delete(plan)
            }
            PlanType::Filter => {
                self.execute_filter(plan)
            }
            _ => {
                Err(format!("Unsupported plan type: {:?}", plan.get_plan_type()))
            }
        }
    }
    
    /// Execute a sequential scan plan
    fn execute_seq_scan(&self, plan: &dyn PlanNode) -> Result<Vec<Tuple>, String> {
        // Downcast to SeqScanPlanNode
        if let Some(seq_scan_plan) = plan.as_any().downcast_ref::<SeqScanPlanNode>() {
            let mut executor = SeqScanExecutor::new(
                seq_scan_plan.clone(),
                self.table_manager.clone(),
            );
            
            // Initialize executor
            if let Err(e) = executor.init() {
                return Err(format!("Failed to initialize SeqScanExecutor: {:?}", e));
            }
            
            // Collect all results
            let mut results = Vec::new();
            loop {
                match executor.next() {
                    Ok(Some(tuple)) => results.push(tuple),
                    Ok(None) => break, // No more tuples
                    Err(e) => return Err(format!("Error during sequential scan: {:?}", e)),
                }
            }
            
            Ok(results)
        } else {
            Err("Plan is not a SeqScanPlanNode".to_string())
        }
    }
    
    /// Execute an index scan plan
    fn execute_index_scan(&self, plan: &dyn PlanNode) -> Result<Vec<Tuple>, String> {
        // Downcast to IndexScanPlanNode
        if let Some(index_scan_plan) = plan.as_any().downcast_ref::<IndexScanPlanNode>() {
            let mut executor = IndexScanExecutor::new(
                index_scan_plan.clone(),
                self.table_manager.clone(),
                self.catalog.clone(),
            );
            
            // Initialize executor
            if let Err(e) = executor.init() {
                return Err(format!("Failed to initialize IndexScanExecutor: {:?}", e));
            }
            
            // Collect all results
            let mut results = Vec::new();
            loop {
                match executor.next() {
                    Ok(Some(tuple)) => results.push(tuple),
                    Ok(None) => break, // No more tuples
                    Err(e) => return Err(format!("Error during index scan: {:?}", e)),
                }
            }
            
            Ok(results)
        } else {
            Err("Plan is not an IndexScanPlanNode".to_string())
        }
    }
    
    /// Execute an insert plan
    fn execute_insert(&self, plan: &dyn PlanNode) -> Result<Vec<Tuple>, String> {
        // Downcast to InsertPlanNode
        if let Some(insert_plan) = plan.as_any().downcast_ref::<InsertPlanNode>() {
            let mut executor = InsertExecutor::new(
                insert_plan.clone(),
                self.table_manager.clone(),
            );
            
            // Initialize executor
            if let Err(e) = executor.init() {
                return Err(format!("Failed to initialize InsertExecutor: {:?}", e));
            }
            
            // Collect all results (one per inserted row)
            let mut results = Vec::new();
            loop {
                match executor.next() {
                    Ok(Some(tuple)) => results.push(tuple),
                    Ok(None) => break, // No more rows to insert
                    Err(e) => return Err(format!("Error during insert: {:?}", e)),
                }
            }
            
            Ok(results)
        } else {
            Err("Plan is not an InsertPlanNode".to_string())
        }
    }
    
    /// Execute an update plan
    fn execute_update(&self, plan: &dyn PlanNode) -> Result<Vec<Tuple>, String> {
        // Downcast to UpdatePlanNode
        if let Some(update_plan) = plan.as_any().downcast_ref::<UpdatePlanNode>() {
            let mut executor = UpdateExecutor::new(
                update_plan.clone(),
                self.table_manager.clone(),
            );
            
            // Initialize executor
            if let Err(e) = executor.init() {
                return Err(format!("Failed to initialize UpdateExecutor: {:?}", e));
            }
            
            // Execute update (should return one result tuple)
            let mut results = Vec::new();
            loop {
                match executor.next() {
                    Ok(Some(tuple)) => results.push(tuple),
                    Ok(None) => break, // No more tuples
                    Err(e) => return Err(format!("Error during update execution: {:?}", e)),
                }
            }
            
            Ok(results)
        } else {
            Err("Plan is not an UpdatePlanNode".to_string())
        }
    }
    
    /// Execute a delete plan
    fn execute_delete(&self, plan: &dyn PlanNode) -> Result<Vec<Tuple>, String> {
        // Downcast to DeletePlanNode
        if let Some(delete_plan) = plan.as_any().downcast_ref::<DeletePlanNode>() {
            let mut executor = DeleteExecutor::new(
                delete_plan.clone(),
                self.table_manager.clone(),
            );
            
            // Initialize executor
            if let Err(e) = executor.init() {
                return Err(format!("Failed to initialize DeleteExecutor: {:?}", e));
            }
            
            // Execute delete (should return one result tuple)
            let mut results = Vec::new();
            loop {
                match executor.next() {
                    Ok(Some(tuple)) => results.push(tuple),
                    Ok(None) => break, // No more tuples
                    Err(e) => return Err(format!("Error during delete execution: {:?}", e)),
                }
            }
            
            Ok(results)
        } else {
            Err("Plan is not a DeletePlanNode".to_string())
        }
    }

    /// Execute a filter plan
    fn execute_filter(&self, plan: &dyn PlanNode) -> Result<Vec<Tuple>, String> {
        // Downcast to FilterPlanNode
        if let Some(filter_plan) = plan.as_any().downcast_ref::<FilterPlanNode>() {
            // Filter plan should have a child
            let children = filter_plan.children();
            if children.is_empty() {
                return Err("FilterPlanNode has no child".to_string());
            }
            
            // For now, assume child is SeqScanPlanNode
            // In a real implementation, we'd recursively execute the child plan
            let child_plan = children[0];
            
            // Get table name from child plan (assume it's SeqScanPlanNode)
            let table_name = if let Some(seq_scan_plan) = child_plan.as_any().downcast_ref::<SeqScanPlanNode>() {
                seq_scan_plan.table_name().to_string()
            } else {
                // If not SeqScan, we can't get table name, use simplified evaluation
                return self.execute_filter_simple(filter_plan, child_plan);
            };
            
            // Execute child plan
            let child_results = self.execute_seq_scan(child_plan)?;
            
            // Filter with schema awareness
            let predicate = filter_plan.predicate();
            let mut filtered_results = Vec::new();
            
            for tuple in child_results {
                if self.evaluate_filter_predicate_with_schema(&tuple, predicate, &table_name) {
                    filtered_results.push(tuple);
                }
            }
            
            Ok(filtered_results)
        } else {
            Err("Plan is not a FilterPlanNode".to_string())
        }
    }
    
    /// Simple filter execution without schema (fallback)
    fn execute_filter_simple(&self, filter_plan: &FilterPlanNode, child_plan: &dyn PlanNode) -> Result<Vec<Tuple>, String> {
        // Execute child plan
        let child_results = self.execute_seq_scan(child_plan)?;
        
        // Simple filtering without schema
        let predicate = filter_plan.predicate();
        let mut filtered_results = Vec::new();
        
        for tuple in child_results {
            if self.evaluate_filter_predicate(&tuple, predicate) {
                filtered_results.push(tuple);
            }
        }
        
        Ok(filtered_results)
    }
    
    /// Helper to evaluate filter predicate (simple, without schema)
    fn evaluate_filter_predicate(&self, tuple: &Tuple, predicate: &str) -> bool {
        // Simple predicate evaluation
        let pred = predicate.trim();
        
        // If predicate is "true", accept all tuples
        if pred == "true" {
            return true;
        }
        
        // Try to parse "column = value"
        if let Some(pos) = pred.find('=') {
            let column = pred[..pos].trim();
            let value = pred[pos+1..].trim().trim_matches('\'');
            
            // Get tuple data as string
            let tuple_data = match String::from_utf8(tuple.data.clone()) {
                Ok(s) => s,
                Err(_) => return false,
            };
            
            // Simple check: if tuple data contains the value
            // This is a naive implementation
            return tuple_data.contains(value);
        }
        
        // Default: reject if we can't parse
        false
    }
    
    /// Helper to evaluate filter predicate with schema awareness
    fn evaluate_filter_predicate_with_schema(&self, tuple: &Tuple, predicate: &str, table_name: &str) -> bool {
        // Use TableManager's predicate evaluation method
        self.table_manager.evaluate_predicate_with_schema(&tuple.data, predicate, table_name)
    }

    /// Get buffer pool manager
    pub fn get_buffer_pool(&self) -> Arc<dyn ManageBufferPool> {
        self.bpm.clone()
    }

    /// Get catalog
    pub fn get_catalog(&self) -> Arc<dyn CatalogImpl> {
        self.catalog.clone()
    }
    
    /// Execute a plan with optimization
    pub fn execute_plan(&self, plan: Plan) -> Result<Vec<Tuple>, String> {
        println!("[Optimizer] Optimizing plan...");
        
        // Optimize the plan
        let optimized_plan = match self.optimizer.optimize(plan) {
            Ok(plan) => {
                println!("[Optimizer] Plan optimized successfully");
                plan
            }
            Err(e) => {
                println!("[Optimizer] Optimization failed: {:?}", e);
                // If optimization fails, use original plan
                return Err(format!("Optimization failed: {:?}", e));
            }
        };
        
        // Convert to PlanNode and execute
        let plan_node = optimized_plan.to_plan_node();
        self.execute(plan_node.as_ref())
    }
}

impl Executor for ExecutionEngine {
    fn init(&mut self) -> super::executor::ExecutorResult<()> {
        Ok(())
    }

    fn next(&mut self) -> super::executor::ExecutorResult<Option<Tuple>> {
        Ok(None)
    }

    fn output_schema(&self) -> &str {
        ""
    }
}
