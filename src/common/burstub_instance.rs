use crate::{
    buffer::buffer_pool_manager::{BufferPoolManager, ManageBufferPool},
    catalog::{
        catalog::{Catalog, CatalogImpl, ColumnInfo, DataType},
        table_manager::TableManager,
    },
    common::config::BUFFER_POOL_SIZE,
    concurrency::{
        lock_manager::{LockManager, ManageLock},
        transaction::TransactionImpl,
        transaction_manager::{ManageTransaction, TransactionManager},
    },
    execution::{
        check_options::CheckOptions,
        executor::Executor,
        execution_engine::ExecutionEngine,
        sql_parser::{SqlParser, Statement},
    },
    recovery::{
        checkpoint_manager::{CheckPointManager, ManageCheckPoint},
        simple_log_manager::{SimpleLogManager, ManageLog},
    },
    storage::disk::{
        disk_manager::{DiskManager, ManageDisk},
        disk_manager_memory::DiskManagerUnlimitedMemory,
    },
};

use anyhow::Result;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
};

//TODO: initialize lock_manager, checkpoint_manager and log_manager
// with conditional compilation
// drop Arc if not needed
// After all tests pass, remove all dyn
pub struct BurstUBInstance {
    pub disk_manager: Arc<dyn ManageDisk>,
    pub buffer_pool_manager: Arc<dyn ManageBufferPool>,
    pub lock_manager: Option<Arc<dyn ManageLock>>,
    pub transaction_manager: Arc<dyn ManageTransaction>,
    pub log_manager: Option<Arc<dyn ManageLog>>,
    pub checkpoint_manager: Option<Arc<dyn ManageCheckPoint>>,
    pub catalog: Arc<Catalog>,
    pub table_manager: Arc<TableManager>,
    pub execution_engine: Box<dyn Executor>,
    // /** Coordination for catalog */
    // std::shared_mutex catalog_lock_;
    session_variables: Arc<Mutex<HashMap<String, String>>>,
    // Transaction *current_txn_{nullptr};
    // bool managed_txn_mode_{false};
}

pub struct BurstUBBuilder {
    path: Option<String>,
    bpm_size: usize,
}

impl BurstUBBuilder {
    #[must_use]
    fn build_disk_manager(&self) -> Arc<dyn ManageDisk> {
        if let Some(path) = &self.path {
            Arc::new(DiskManager::new(path))
        } else {
            Arc::new(DiskManagerUnlimitedMemory::new())
        }
    }

    #[must_use]
    fn build_buffer_pool_manager(
        &self,
        dm: Arc<dyn ManageDisk>,
        lgm: Option<Arc<dyn ManageLog>>,
    ) -> Arc<dyn ManageBufferPool> {
        Arc::new(BufferPoolManager::new_with_arc(self.bpm_size, None, dm, lgm))
    }

    #[must_use]
    fn build_log_manager(&self, _dm: Arc<dyn ManageDisk>) -> Option<Arc<dyn ManageLog>> {
        if cfg!(feature = "checkpoint_manager") {
            Some(Arc::new(SimpleLogManager::new()))
        } else {
            None
        }
    }

    #[must_use]
    fn build_lock_manager(&self) -> Option<Arc<dyn ManageLock>> {
        if cfg!(feature = "lock_manager") {
            Some(Arc::new(LockManager::new()))
        } else {
            None
        }
    }

    #[must_use]
    fn build_checkpoint_manager(
        &self,
        txnm: Arc<dyn ManageTransaction>,
        lgm: Option<Arc<dyn ManageLog>>,
        bpm: Arc<dyn ManageBufferPool>,
    ) -> Option<Arc<dyn ManageCheckPoint>> {
        if cfg!(feature = "checkpoint_manager") {
            Some(Arc::new(CheckPointManager::new(txnm, lgm.unwrap(), bpm)))
        } else {
            None
        }
    }

    #[must_use]
    fn build_catalog(
        &self,
        bpm: Arc<dyn ManageBufferPool>,
        lkm: Option<Arc<dyn ManageLock>>,
        lgm: Option<Arc<dyn ManageLog>>,
    ) -> Catalog {
        Catalog::new(bpm, lkm, lgm)
    }

    #[must_use]
    fn build_execution_engine(
        &self,
        bpm: Arc<dyn ManageBufferPool>,
        txnm: Arc<dyn ManageTransaction>,
        ctl: Arc<Catalog>,
        table_manager: Arc<TableManager>,
    ) -> Box<dyn Executor> {
        Box::new(ExecutionEngine::new(bpm, txnm, ctl, table_manager))
    }
}

impl BurstUBBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
            path: None,
            bpm_size: BUFFER_POOL_SIZE,
        }
    }

    #[must_use]
    pub fn set_path(mut self, path: &str) -> Self {
        self.path = Some(path.to_string());
        self
    }

    #[must_use]
    pub fn set_buffer_pool_size(mut self, size: usize) -> Self {
        self.bpm_size = size;
        self
    }

    #[must_use]
    pub fn build(self) -> BurstUBInstance {
        let dm = self.build_disk_manager();
        let lgm = self.build_log_manager(dm.clone());
        let bpm = self
            .build_buffer_pool_manager(dm.clone(), lgm.clone().map(|a| a as Arc<dyn ManageLog>));
        let lkm = self.build_lock_manager();

        let txnm = Arc::new(TransactionManager::new(
            lkm.clone().map(|l| l as Arc<dyn ManageLock>),
        ));

        // if let Some(lkm_raw) = lkm.as_mut() {
        //     lkm_raw.set_transaction_manager(Arc::downgrade(
        //         &(txnm.clone() as Arc<dyn ManageTransaction>),
        //     ));
        // }
        // lkm.start_deadlock_detection();

        let ckptm = self.build_checkpoint_manager(txnm.clone(), lgm.clone(), bpm.clone());
        let ctl = Arc::new(self.build_catalog(bpm.clone(), lkm.clone(), lgm.clone()));
        let table_manager = Arc::new(TableManager::new(ctl.clone(), bpm.clone()));
        // txnm.set_catalog(ctl.clone());
        let ee = self.build_execution_engine(bpm.clone(), txnm.clone(), ctl.clone(), table_manager.clone());

        BurstUBInstance {
            disk_manager: dm,
            log_manager: lgm,
            buffer_pool_manager: bpm,
            lock_manager: lkm,
            transaction_manager: txnm,
            checkpoint_manager: ckptm,
            catalog: ctl,
            table_manager,
            execution_engine: ee,
            session_variables: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl BurstUBInstance {
    pub fn generate_mock_table(&mut self) {
        // The actual content generated by mock scan executors are described in `mock_scan_executor.cpp`.
        // auto txn = txn_manager_->Begin();
        let txn = self.transaction_manager.begin(None);
        // std::shared_lock<std::shared_mutex> l(catalog_lock_);
        // for (auto table_name = &mock_table_list[0]; *table_name != nullptr; table_name++) {
        //   catalog_->CreateTable(txn, *table_name, GetMockTableSchemaOf(*table_name), false);
        // }
        // l.unlock();

        // txn_manager_->Commit(txn);
        unimplemented!("generate_mock_table");
    }

    pub fn generate_test_table(&mut self) {
        unimplemented!("generate_test_table")
    }

    pub fn enable_managed_txn(&mut self) {
        unimplemented!("enable_managed_txn")
    }

    pub fn current_managed_txn(&self) -> Option<&Box<dyn TransactionImpl>> {
        self.transaction_manager.as_ref().current_txn()
    }

    pub fn execute_sql(
        &self,
        query: &str,
        writer: &dyn ResultWriter,
        check_options: Option<Arc<CheckOptions>>,
    ) -> Result<()> {
        let query = query.trim();
        
        // Handle meta commands
        if query.starts_with('\\') {
            return self.execute_meta_command(query, writer);
        }
        
        // Parse and execute SQL
        println!("Executing SQL query: {}", query);
        
        let mut parser = SqlParser::new(query);
        let statement = parser.parse();
        
        match statement {
            Statement::Select(ref sel) => {
                // Check if table exists
                if !self.table_manager.list_tables().contains(&sel.table) {
                    println!("[BurstUB] Error: Table '{}' does not exist", sel.table);
                    return Ok(());
                }
                
                // Execute SELECT
                match self.table_manager.select(&sel.table) {
                    Ok(rows) => {
                        // Get table metadata for column names
                        if let Some(table_meta) = self.table_manager.catalog.get_table(&sel.table) {
                            let columns: Vec<String> = if sel.columns.contains(&"*".to_string()) {
                                table_meta.schema.iter().map(|c| c.name.clone()).collect()
                            } else {
                                sel.columns.clone()
                            };
                            
                            println!("+{}+", columns.iter().map(|_| "---").collect::<Vec<_>>().join("+"));
                            println!("|{}|", columns.join("|"));
                            println!("+{}+", columns.iter().map(|_| "---").collect::<Vec<_>>().join("+"));
                            
                            for row in &rows {
                                println!("|{}|", row.join("|"));
                            }
                            println!("+{}+", columns.iter().map(|_| "---").collect::<Vec<_>>().join("+"));
                            println!("({} rows)", rows.len());
                        }
                    }
                    Err(e) => {
                        println!("[BurstUB] Error: {}", e);
                    }
                }
            }
            Statement::Insert(ref ins) => {
                // Check if table exists
                if !self.table_manager.list_tables().contains(&ins.table) {
                    println!("[BurstUB] Error: Table '{}' does not exist", ins.table);
                    return Ok(());
                }
                
                // Execute INSERT
                for values in &ins.values {
                    match self.table_manager.insert(&ins.table, values.clone()) {
                        Ok(_row_id) => {
                            println!("[BurstUB] 1 row inserted");
                        }
                        Err(e) => {
                            println!("[BurstUB] Error: {}", e);
                        }
                    }
                }
            }
            Statement::Update(ref upd) => {
                // Check if table exists
                if !self.table_manager.list_tables().contains(&upd.table) {
                    println!("[BurstUB] Error: Table '{}' does not exist", upd.table);
                    return Ok(());
                }
                
                // Execute UPDATE
                if upd.set.len() == 1 {
                    let (column, value) = &upd.set[0];
                    let where_str = upd.where_clause.as_deref();
                    match self.table_manager.update(&upd.table, column, value, where_str) {
                        Ok(count) => {
                            println!("[BurstUB] {} rows updated", count);
                        }
                        Err(e) => {
                            println!("[BurstUB] Error: {}", e);
                        }
                    }
                } else {
                    println!("[BurstUB] Error: Multiple SET not supported yet");
                }
            }
            Statement::Delete(ref del) => {
                // Check if table exists
                if !self.table_manager.list_tables().contains(&del.table) {
                    println!("[BurstUB] Error: Table '{}' does not exist", del.table);
                    return Ok(());
                }
                
                // Execute DELETE
                let where_str = del.where_clause.as_deref();
                match self.table_manager.delete(&del.table, where_str) {
                    Ok(count) => {
                        println!("[BurstUB] {} rows deleted", count);
                    }
                    Err(e) => {
                        println!("[BurstUB] Error: {}", e);
                    }
                }
            }
            Statement::CreateTable(ref ct) => {
                // Execute CREATE TABLE
                match self.table_manager.create_table(&ct.table_name, ct.columns.clone()) {
                    Ok(_) => {
                        println!("[BurstUB] Table '{}' created", ct.table_name);
                    }
                    Err(e) => {
                        println!("[BurstUB] Error: {}", e);
                    }
                }
            }
            Statement::DropTable(ref dt) => {
                // Execute DROP TABLE
                match self.table_manager.drop_table(&dt.table) {
                    Ok(_) => {
                        println!("[BurstUB] Table '{}' dropped", dt.table);
                    }
                    Err(e) => {
                        println!("[BurstUB] Error: {}", e);
                    }
                }
            }
            Statement::ShowTables => {
                let tables = self.table_manager.list_tables();
                if tables.is_empty() {
                    println!("Empty set");
                } else {
                    for table in tables {
                        println!("{}", table);
                    }
                }
            }
            Statement::Unknown(ref sql) => {
                println!("[BurstUB] Unknown SQL: {}", sql);
                println!("[BurstUB] Error: Unrecognized SQL statement");
            }
        }
        
        Ok(())
    }
    
    fn execute_meta_command(&self, query: &str, writer: &dyn ResultWriter) -> Result<()> {
        match query {
            "\\help" => {
                println!("BurstUB Shell Commands:");
                println!("  \\help     - Show this help message");
                println!("  \\quit     - Quit the shell");
                println!("  \\exit     - Exit the shell");
                println!("  \\tables   - List all tables");
                println!("  \\version  - Show version info");
                Ok(())
            }
            "\\quit" | "\\exit" => {
                std::process::exit(0);
            }
            "\\tables" => {
                println!("Tables: (none)");
                Ok(())
            }
            "\\version" => {
                println!("BurstUB v0.1.0");
                println!("A Rust implementation of CMU 15445");
                Ok(())
            }
            _ => {
                println!("Unknown command: {}", query);
                Ok(())
            }
        }
    }

    pub fn execute_sql_txn(
        &self,
        query: &str,
        writer: &dyn ResultWriter,
        txn: &dyn TransactionImpl,
        check_options: Option<Arc<CheckOptions>>,
    ) -> Result<()> {
        unimplemented!("execute_sql_txn")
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
        // Placeholder - just print a message
        println!("[Result written]");
    }
}

impl FortTableWriter {
    pub fn new() -> Self {
        Self {}
    }
}
