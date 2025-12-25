use crate::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::catalog::Catalog,
    common::config::BUFFER_POOL_SIZE,
    concurrency::{
        lock_manager::{LockManager, ManageLock},
        transaction::Transaction,
        transaction_manager::{ManageTransaction, TransactionManager},
    },
    execution::execution_engine::ExecutionEngine,
    recovery::{
        checkpoint_manager::{CheckPointManager, ManageCheckPoint},
        log_manager::{LogManager, ManageLog},
    },
    storage::disk::{
        disk_manager::{DiskManager, ManageDisk},
        disk_manager_memory::DiskManagerUnlimitedMemory,
    },
};

use anyhow::Result;

use std::{path::Path, sync::Arc};

pub struct BurstUBInstance {
    pub disk_manager: Option<Arc<dyn ManageDisk>>,
    pub buffer_pool_manager: Option<Arc<dyn ManageBufferPool>>,
    pub lock_manager: Option<Arc<dyn ManageLock>>,
    pub transaction_manager: Option<Arc<dyn ManageTransaction>>,
    pub log_manager: Option<Arc<dyn ManageLog>>,
    pub checkpoint_manager: Option<Box<dyn ManageCheckPoint>>,
    pub catalog: Option<Box<dyn Catalog>>,
    pub execution_engine: Option<Box<dyn ExecutionEngine>>,
    // /** Coordination for catalog */
    // std::shared_mutex catalog_lock_;
    // std::unordered_map<std::string, std::string> session_variables_;
    // Transaction *current_txn_{nullptr};
    // bool managed_txn_mode_{false};
}

impl Default for BurstUBInstance {
    fn default() -> Self {
        Self {
            disk_manager: None,
            buffer_pool_manager: None,
            lock_manager: None,
            transaction_manager: None,
            log_manager: None,
            checkpoint_manager: None,
            catalog: None,
            execution_engine: None,
        }
    }
}

pub struct BurstUBBuilder<P: AsRef<Path>> {
    i: BurstUBInstance,
    path: Option<P>,
    bpm_size: usize,
}

impl<P: AsRef<Path>> BurstUBBuilder<P> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            i: BurstUBInstance::default(),
            path: None,
            bpm_size: BUFFER_POOL_SIZE,
        }
    }

    #[must_use]
    pub fn set_path(mut self, path: P) -> Self {
        self.path = Some(path);
        self
    }

    #[must_use]
    pub fn set_buffer_pool_size(mut self, size: usize) -> Self {
        self.bpm_size = size;
        self
    }

    #[must_use]
    pub fn build(mut self) -> BurstUBInstance {
        let dm: Arc<dyn ManageDisk> = if let Some(path) = self.path {
            Arc::new(DiskManager::new(path))
        } else {
            Arc::new(DiskManagerUnlimitedMemory::new())
        };
        self.i.disk_manager = Some(dm.clone());
        let lgm = Some(Arc::new(LogManager::new(dm.clone())));
        self.i.log_manager = lgm.clone().map(|a| a as Arc<dyn ManageLog>);
        self.i.buffer_pool_manager = Some(Arc::new(BufferPoolManager::new(
            self.bpm_size,
            None,
            dm,
            self.i.log_manager.clone(),
        )));

        if cfg!(feature = "lock_manager") {
            let lkm = Arc::new(LockManager::new());
            self.i.lock_manager = Some(lkm.clone());
            self.i.transaction_manager = Some(Arc::new(TransactionManager::new(lkm)));
            // self.i.lock_manager.txn_manager = self.i.transaction_manager.clone();
        } else {
            self.i.transaction_manager = None;
        }

        if cfg!(feature = "checkpoint_manager") {
            self.i.checkpoint_manager = Some(Box::new(CheckPointManager::new(
                self.i.transaction_manager.clone(),
                lgm,
                self.i.buffer_pool_manager.clone(),
            )))
        }
        // // Catalog related.
        // catalog_ = std::make_unique<Catalog>(buffer_pool_manager_.get(), lock_manager_.get(), log_manager_.get());

        // txn_manager_->catalog_ = catalog_.get();

        // // Execution engine related.
        // execution_engine_ = std::make_unique<ExecutionEngine>(buffer_pool_manager_.get(), txn_manager_.get(), catalog_.get());

        self.i
    }
}

impl BurstUBInstance {
    pub fn generate_mock_table(&mut self) {}

    pub fn generate_test_table(&mut self) {}

    pub fn enable_managed_txn(&mut self) {}

    pub fn current_managed_txn(&self) -> Option<&Box<dyn Transaction>> {
        self.transaction_manager
            .as_ref()
            .and_then(|tm| tm.current_txn())
    }

    pub fn execute_sql(&self, query: &str, writer: &dyn ResultWriter) -> Result<()> {
        // self.execution_engine.as_ref().unwrap().execute_sql(query, writer)
        unimplemented!()
    }
}

mod seal {
    pub trait Seal {}
}

pub trait ResultWriter: seal::Seal {
    fn write_result(&self);
}

pub struct FortTableWriter;

impl seal::Seal for FortTableWriter {}

impl ResultWriter for FortTableWriter {
    fn write_result(&self) {
        unimplemented!()
    }
}

impl FortTableWriter {
    pub fn new() -> Self {
        Self {}
    }
}
