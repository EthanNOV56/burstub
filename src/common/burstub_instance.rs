use crate::{
    buffer::buffer_pool_manager::BufferPoolManager,
    catalog::catalog::Catalog,
    concurrency::{lock_manager::LockManager, transaction_manager::TransactionManager},
    execution::execution_engine::ExecutionEngine,
    recovery::{checkpoint_manager::CheckPointManager, log_manager::LogManager},
    storage::disk::disk_manager::DiskManager,
};

pub struct BursTubInstance {
    pub disk_manager: Box<dyn DiskManager>,
    pub buffer_pool_manager: Box<dyn BufferPoolManager>,
    pub lock_manager: Box<dyn LockManager>,
    pub transaction_manager: Box<dyn TransactionManager>,
    pub log_manager: Box<dyn LogManager>,
    pub checkpoint_manager: Box<dyn CheckPointManager>,
    pub catalog: Box<dyn Catalog>,
    pub execution_engine: Box<dyn ExecutionEngine>,
    // /** Coordination for catalog */
    // std::shared_mutex catalog_lock_;
    // std::unordered_map<std::string, std::string> session_variables_;
    // Transaction *current_txn_{nullptr};
    // bool managed_txn_mode_{false};
}

impl BursTubInstance {
    pub fn new() -> Self {
        unimplemented!()
    }
}
