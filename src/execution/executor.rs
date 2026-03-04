//! Base executor trait for BurstUB

use super::types::Tuple;

/// Executor error
#[derive(Debug)]
pub enum ExecutorError {
    TableNotFound(String),
    PageNotFound(i32),
    TransactionError(String),
    Unsupported(String),
    Other(String),
}

pub type ExecutorResult<T> = Result<T, ExecutorError>;

/// Base executor trait
pub trait Executor: Send {
    /// Initialize the executor
    fn init(&mut self) -> ExecutorResult<()>;
    
    /// Execute and return the next tuple
    fn next(&mut self) -> ExecutorResult<Option<Tuple>>;
    
    /// Get the executor's output schema
    fn output_schema(&self) -> &str;
}
