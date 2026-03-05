//! Filter Executor for BurstUB

use std::sync::Arc;

use crate::execution::executor::{Executor, ExecutorError, ExecutorResult};
use crate::execution::plans::filter_plan::FilterPlanNode;
use crate::execution::types::Tuple;

/// Filter executor - filters tuples based on a predicate
pub struct FilterExecutor {
    plan: FilterPlanNode,
    // Child executor (e.g., SeqScanExecutor)
    child_executor: Option<Box<dyn Executor>>,
    initialized: bool,
}

impl FilterExecutor {
    pub fn new(plan: FilterPlanNode, child_executor: Box<dyn Executor>) -> Self {
        Self {
            plan,
            child_executor: Some(child_executor),
            initialized: false,
        }
    }
    
    /// Evaluate predicate on a tuple
    /// Supports comparison operators: =, !=, >, <, >=, <=
    fn evaluate_predicate(tuple: &Tuple, predicate: &str) -> bool {
        let pred = predicate.trim();
        
        // If predicate is "true", accept all tuples
        if pred == "true" {
            return true;
        }
        
        // Try to parse comparison operators: !=, >=, <= should be checked before =, >, <
        // Format: column operator value
        let operators = ["!=", ">=", "<=", "=", ">", "<"];
        let mut found_operator = None;
        let mut operator_pos = 0;
        
        for op in &operators {
            if let Some(pos) = pred.find(op) {
                // Ensure it's not part of another operator (e.g., ">" in ">=")
                let after = &pred[pos..];
                if after.starts_with(op) {
                    found_operator = Some(*op);
                    operator_pos = pos;
                    break;
                }
            }
        }
        
        if let Some(op) = found_operator {
            let column = pred[..operator_pos].trim();
            let value_str = pred[operator_pos + op.len()..].trim();
            
            // Remove quotes if present
            let value = if value_str.starts_with('\'') && value_str.ends_with('\'') {
                &value_str[1..value_str.len()-1]
            } else {
                value_str
            };
            
            // Get tuple data as string
            let tuple_data = match String::from_utf8(tuple.data.clone()) {
                Ok(s) => s,
                Err(_) => return false,
            };
            
            // Split tuple data by commas to get column values
            let values: Vec<&str> = tuple_data.split(',').collect();
            
            // Simple check: we need to know which column index to check
            // For now, just check if any column matches the value
            // This is a naive implementation - in real system would use schema
            match op {
                "=" => {
                    // Check if any column contains the value
                    for v in &values {
                        if *v == value {
                            return true;
                        }
                    }
                    return false;
                }
                "!=" => {
                    // Check if no column equals the value
                    for v in &values {
                        if *v == value {
                            return false;
                        }
                    }
                    return true;
                }
                ">" | "<" | ">=" | "<=" => {
                    // For numeric comparisons, try to parse as numbers
                    // Try each value to see if it's a number
                    // We need to parse value once
                    let val_num = match value.parse::<i64>() {
                        Ok(num) => num,
                        Err(_) => return false, // Value is not a number
                    };
                    
                    // Check each column value
                    for v in &values {
                        if let Ok(v_num) = v.parse::<i64>() {
                            let condition_met = match op {
                                ">" => v_num > val_num,
                                "<" => v_num < val_num,
                                ">=" => v_num >= val_num,
                                "<=" => v_num <= val_num,
                                _ => false,
                            };
                            if condition_met {
                                return true;
                            }
                        }
                    }
                    return false;
                }
                _ => return false,
            }
        }
        
        // Default: reject if we can't parse
        false
    }
}

impl Executor for FilterExecutor {
    fn init(&mut self) -> ExecutorResult<()> {
        if self.initialized {
            return Ok(());
        }
        
        // Initialize child executor
        if let Some(ref mut child) = self.child_executor {
            child.init()?;
        } else {
            return Err(ExecutorError::Other("FilterExecutor has no child executor".to_string()));
        }
        
        self.initialized = true;
        Ok(())
    }

    fn next(&mut self) -> ExecutorResult<Option<Tuple>> {
        if !self.initialized {
            return Err(ExecutorError::Other("Executor not initialized".to_string()));
        }
        
        // Get predicate before borrowing child
        let predicate = self.plan.predicate();
        
        // Get next tuple from child executor
        let child = self.child_executor.as_mut().unwrap();
        
        loop {
            match child.next() {
                Ok(Some(tuple)) => {
                    // Apply filter predicate
                    if FilterExecutor::evaluate_predicate(&tuple, predicate) {
                        return Ok(Some(tuple));
                    }
                    // Tuple filtered out, continue to next
                }
                Ok(None) => {
                    // No more tuples from child
                    return Ok(None);
                }
                Err(e) => return Err(e),
            }
        }
    }

    fn output_schema(&self) -> &str {
        // Return child's output schema
        if let Some(ref child) = self.child_executor {
            child.output_schema()
        } else {
            "FILTER_RESULT"
        }
    }
}