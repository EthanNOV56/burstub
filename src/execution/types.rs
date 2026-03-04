//! Execution engine types for BurstUB

use std::sync::Arc;

/// Plan node types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanType {
    SeqScan,
    IndexScan,
    Insert,
    Update,
    Delete,
    Aggregation,
    Limit,
    NestedLoopJoin,
    NestedIndexJoin,
    HashJoin,
    Filter,
    Values,
    Projection,
    Sort,
    TopN,
    TopNPerGroup,
    MockScan,
    InitCheck,
    Window,
}

/// Execution result
#[derive(Debug, Clone)]
pub struct Tuple {
    pub data: Vec<u8>,
}

impl Tuple {
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }
}

/// Tuple iterator for executor output
pub trait TupleIterator: Send {
    fn next(&mut self) -> Option<Tuple>;
    fn reset(&mut self);
}
