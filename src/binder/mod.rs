//! Binder for BurstUB
//! 
//! Binds SQL parse trees to semantic objects (tables, columns, etc.)

use crate::catalog::catalog::Catalog;
use crate::execution::sql_parser::{Statement, SelectStatement, InsertStatement, UpdateStatement, DeleteStatement, CreateTableStatement, DropTableStatement};

/// Bound statement types
#[derive(Debug, Clone)]
pub enum BoundStatement {
    Select(BoundSelect),
    Insert(BoundInsert),
    Update(BoundUpdate),
    Delete(BoundDelete),
    CreateTable(BoundCreateTable),
    DropTable(BoundDropTable),
    ShowTables,
}

/// Bound SELECT statement
#[derive(Debug, Clone)]
pub struct BoundSelect {
    pub table_name: String,
    pub columns: Vec<String>,
    pub where_clause: Option<String>,
}

/// Bound INSERT statement
#[derive(Debug, Clone)]
pub struct BoundInsert {
    pub table_name: String,
    pub values: Vec<Vec<String>>,
}

/// Bound UPDATE statement
#[derive(Debug, Clone)]
pub struct BoundUpdate {
    pub table_name: String,
    pub set: Vec<(String, String)>,
    pub where_clause: Option<String>,
}

/// Bound DELETE statement
#[derive(Debug, Clone)]
pub struct BoundDelete {
    pub table_name: String,
    pub where_clause: Option<String>,
}

/// Bound CREATE TABLE statement
#[derive(Debug, Clone)]
pub struct BoundCreateTable {
    pub table_name: String,
    pub columns: Vec<(String, String)>,  // (name, type)
}

/// Bound DROP TABLE statement
#[derive(Debug, Clone)]
pub struct BoundDropTable {
    pub table_name: String,
}

/// Binder error
#[derive(Debug)]
pub enum BinderError {
    TableNotFound(String),
    ColumnNotFound(String),
    AmbiguousColumn(String),
    TypeMismatch(String),
    Other(String),
}

pub type BinderResult<T> = Result<T, BinderError>;

/// SQL Binder - binds parsed SQL to semantic objects
pub struct Binder {
    catalog: Catalog,
}

impl Binder {
    pub fn new(catalog: Catalog) -> Self {
        Self { catalog }
    }

    /// Bind a parsed statement to a bound statement
    pub fn bind(&self, statement: Statement) -> BinderResult<BoundStatement> {
        match statement {
            Statement::Select(sel) => self.bind_select(sel),
            Statement::Insert(ins) => self.bind_insert(ins),
            Statement::Update(upd) => self.bind_update(upd),
            Statement::Delete(del) => self.bind_delete(del),
            Statement::CreateTable(ct) => self.bind_create_table(ct),
            Statement::DropTable(dt) => self.bind_drop_table(dt),
            Statement::ShowTables => Ok(BoundStatement::ShowTables),
            Statement::Unknown(_) => Err(BinderError::Other("Unknown statement".to_string())),
        }
    }

    fn bind_select(&self, sel: SelectStatement) -> BinderResult<BoundStatement> {
        // Check if table exists
        if !self.catalog.table_exists(&sel.table) {
            return Err(BinderError::TableNotFound(sel.table));
        }

        // Get table schema
        let table_meta = self.catalog.get_table(&sel.table)
            .ok_or_else(|| BinderError::TableNotFound(sel.table.clone()))?;

        // Validate columns
        let columns = if sel.columns.contains(&"*".to_string()) {
            table_meta.schema.iter().map(|c| c.name.clone()).collect()
        } else {
            // Validate each column exists
            for col in &sel.columns {
                if !table_meta.schema.iter().any(|c| &c.name == col) {
                    return Err(BinderError::ColumnNotFound(col.clone()));
                }
            }
            sel.columns
        };

        Ok(BoundStatement::Select(BoundSelect {
            table_name: sel.table,
            columns,
            where_clause: sel.where_clause,
        }))
    }

    fn bind_insert(&self, ins: InsertStatement) -> BinderResult<BoundStatement> {
        // Check if table exists
        if !self.catalog.table_exists(&ins.table) {
            return Err(BinderError::TableNotFound(ins.table));
        }

        // TODO: Validate values against table schema

        Ok(BoundStatement::Insert(BoundInsert {
            table_name: ins.table,
            values: ins.values,
        }))
    }

    fn bind_update(&self, upd: UpdateStatement) -> BinderResult<BoundStatement> {
        // Check if table exists
        if !self.catalog.table_exists(&upd.table) {
            return Err(BinderError::TableNotFound(upd.table));
        }

        // Get table schema
        let table_meta = self.catalog.get_table(&upd.table)
            .ok_or_else(|| BinderError::TableNotFound(upd.table.clone()))?;

        // Validate columns in SET clause
        for (col, _) in &upd.set {
            if !table_meta.schema.iter().any(|c| &c.name == col) {
                return Err(BinderError::ColumnNotFound(col.clone()));
            }
        }

        Ok(BoundStatement::Update(BoundUpdate {
            table_name: upd.table,
            set: upd.set,
            where_clause: upd.where_clause,
        }))
    }

    fn bind_delete(&self, del: DeleteStatement) -> BinderResult<BoundStatement> {
        // Check if table exists
        if !self.catalog.table_exists(&del.table) {
            return Err(BinderError::TableNotFound(del.table));
        }

        Ok(BoundStatement::Delete(BoundDelete {
            table_name: del.table,
            where_clause: del.where_clause,
        }))
    }

    fn bind_create_table(&self, ct: CreateTableStatement) -> BinderResult<BoundStatement> {
        // Check if table already exists
        if self.catalog.table_exists(&ct.table_name) {
            return Err(BinderError::Other(format!("Table '{}' already exists", ct.table_name)));
        }

        Ok(BoundStatement::CreateTable(BoundCreateTable {
            table_name: ct.table_name,
            columns: ct.columns,
        }))
    }

    fn bind_drop_table(&self, dt: DropTableStatement) -> BinderResult<BoundStatement> {
        // Check if table exists
        if !self.catalog.table_exists(&dt.table) {
            return Err(BinderError::TableNotFound(dt.table));
        }

        Ok(BoundStatement::DropTable(BoundDropTable {
            table_name: dt.table,
        }))
    }
}
