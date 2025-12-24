use crate::{
    buffer::buffer_pool_manager::BufferPoolManager,
    catalog::catalog::Catalog,
    concurrency::{lock_manager::LockManager, transaction_manager::TransactionManager},
    execution::execution_engine::ExecutionEngine,
    recovery::{checkpoint_manager::CheckPointManager, log_manager::LogManager},
    storage::disk::disk_manager::DiskManager,
};

pub struct BursTubInstance {
    disk_manager: Box<dyn DiskManager>,
    buffer_pool_manager: Box<dyn BufferPoolManager>,
    lock_manager: Box<dyn LockManager>,
    transaction_manager: Box<dyn TransactionManager>,
    log_manager: Box<dyn LogManager>,
    checkpoint_manager: Box<dyn CheckPointManager>,
    catalog: Box<dyn Catalog>,
    execution_engine: Box<dyn ExecutionEngine>,
    // /** Coordination for catalog */
    // std::shared_mutex catalog_lock_;
}
