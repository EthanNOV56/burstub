//! Simple SQL Parser for BurstUB
//! 
//! A basic SQL parser that handles common SQL statements.

use crate::common::config::PageId;

/// SQL statement types
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Select(SelectStatement),
    Insert(InsertStatement),
    Update(UpdateStatement),
    Delete(DeleteStatement),
    CreateTable(CreateTableStatement),
    DropTable(DropTableStatement),
    ShowTables,
    Unknown(String),
}

/// SELECT statement
#[derive(Debug, Clone, PartialEq)]
pub struct SelectStatement {
    pub columns: Vec<String>,
    pub table: String,
    pub where_clause: Option<String>,
}

/// INSERT statement
#[derive(Debug, Clone, PartialEq)]
pub struct InsertStatement {
    pub table: String,
    pub columns: Vec<String>,
    pub values: Vec<Vec<String>>,
}

/// UPDATE statement
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStatement {
    pub table: String,
    pub set: Vec<(String, String)>,  // (column, value)
    pub where_clause: Option<String>,
}

/// DELETE statement
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteStatement {
    pub table: String,
    pub where_clause: Option<String>,
}

/// CREATE TABLE statement
#[derive(Debug, Clone, PartialEq)]
pub struct CreateTableStatement {
    pub table_name: String,
    pub columns: Vec<(String, String)>,  // (name, type)
}

/// Column definition
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDefinition {
    pub name: String,
    pub data_type: String,
}

/// DROP TABLE statement
#[derive(Debug, Clone, PartialEq)]
pub struct DropTableStatement {
    pub table: String,
}

/// Simple SQL Parser
pub struct SqlParser {
    query: String,
    pos: usize,
}

impl SqlParser {
    pub fn new(query: &str) -> Self {
        Self {
            query: query.trim().to_string(),
            pos: 0,
        }
    }

    /// Parse the query and return a Statement
    pub fn parse(&mut self) -> Statement {
        let query_upper = self.query.to_uppercase();
        
        if query_upper.starts_with("SELECT") {
            return self.parse_select();
        } else if query_upper.starts_with("INSERT") {
            return self.parse_insert();
        } else if query_upper.starts_with("UPDATE") {
            return self.parse_update();
        } else if query_upper.starts_with("DELETE") {
            return self.parse_delete();
        } else if query_upper.starts_with("CREATE TABLE") {
            return self.parse_create_table();
        } else if query_upper.starts_with("DROP TABLE") {
            return self.parse_drop_table();
        } else if query_upper.starts_with("SHOW TABLES") {
            return Statement::ShowTables;
        } else if query_upper.starts_with("\\") {
            // This is a meta command, not SQL
            return Statement::Unknown(self.query.clone());
        }
        
        Statement::Unknown(self.query.clone())
    }

    fn parse_select(&mut self) -> Statement {
        // Simple SELECT parsing: SELECT columns FROM table [WHERE condition]
        let query = self.query.clone();
        
        // Extract columns
        let columns: Vec<String> = if query.to_uppercase().contains(" FROM ") {
            let from_pos = query.to_uppercase().find(" FROM ").unwrap();
            let cols = &query[7..from_pos]; // Skip "SELECT "
            if cols.trim() == "*" {
                vec!["*".to_string()]
            } else {
                cols.split(',').map(|s| s.trim().to_string()).collect()
            }
        } else {
            vec!["*".to_string()]
        };
        
        // Extract table
        let mut table = if query.to_uppercase().contains(" FROM ") {
            let from_pos = query.to_uppercase().find(" FROM ").unwrap();
            let rest = &query[from_pos + 6..];
            let where_pos = rest.to_uppercase().find(" WHERE ").unwrap_or(rest.len());
            rest[..where_pos].trim().to_string()
        } else {
            String::new()
        };
        // Remove trailing semicolon
        while table.ends_with(';') || table.ends_with(')') || table.ends_with(',') {
            table.pop();
        }
        table = table.trim().to_string();
        
        // Extract WHERE clause
        let where_clause = if query.to_uppercase().contains(" WHERE ") {
            let where_pos = query.to_uppercase().find(" WHERE ").unwrap();
            Some(query[where_pos + 7..].trim().to_string())
        } else {
            None
        };
        
        Statement::Select(SelectStatement {
            columns,
            table,
            where_clause,
        })
    }

    fn parse_insert(&mut self) -> Statement {
        let query = self.query.clone();
        
        // INSERT INTO table (columns) VALUES (values)
        let query_upper = query.to_uppercase();
        let into_pos = query_upper.find(" INTO ").unwrap_or(query_upper.find("INTO ").unwrap_or(999));
        let values_pos = query_upper.find(" VALUES ").unwrap_or(999);
        
        let table = if into_pos < values_pos {
            let after_into = &query[into_pos + 6..values_pos];
            after_into.trim().to_string()
        } else {
            String::new()
        };
        
        // Extract columns and values
        let columns: Vec<String> = vec![];
        let values_str = if values_pos < query.len() {
            let vals_start = query.find('(').unwrap_or(values_pos);
            let vals_end = query.rfind(')').unwrap_or(query.len());
            let vals = &query[vals_start+1..vals_end];
            // Split by comma and properly handle quoted strings
            let mut result = Vec::new();
            let mut current = String::new();
            let mut in_quotes = false;
            let mut paren_depth = 0;
            
            for c in vals.chars() {
                match c {
                    '\'' => {
                        in_quotes = !in_quotes;
                        current.push(c);
                    }
                    '(' => {
                        paren_depth += 1;
                        current.push(c);
                    }
                    ')' => {
                        if paren_depth > 0 {
                            paren_depth -= 1;
                            current.push(c);
                        }
                    }
                    ',' if !in_quotes && paren_depth == 0 => {
                        result.push(current.trim().trim_matches(|c| c == '\'' || c == ';').to_string());
                        current = String::new();
                    }
                    _ => current.push(c),
                }
            }
            // Push last value
            if !current.is_empty() {
                result.push(current.trim().trim_matches(|c| c == '\'' || c == ';').to_string());
            }
            result
        } else {
            vec![]
        };
        
        Statement::Insert(InsertStatement {
            table,
            columns,
            values: vec![values_str],
        })
    }

    fn parse_update(&mut self) -> Statement {
        let query = self.query.clone();
        let query_upper = query.to_uppercase();
        
        // UPDATE table SET column=value[, ...] [WHERE condition]
        let set_pos = query_upper.find(" SET ").unwrap_or(0);
        let where_pos = query_upper.find(" WHERE ").unwrap_or(query.len());
        
        let table = query[7..set_pos].trim().to_string();
        
        let set_str = &query[set_pos + 5..where_pos];
        // Properly parse values with quotes
        let mut set = Vec::new();
        let mut current = String::new();
        let mut in_quotes = false;
        
        for s in set_str.split(',') {
            let part = s.trim();
            let parts: Vec<&str> = part.split('=').collect();
            if parts.len() == 2 {
                let col = parts[0].trim().to_string();
                let mut val = parts[1].trim().to_string();
                // Remove leading/trailing quotes and semicolons
                while val.starts_with('\'') || val.starts_with('"') {
                    val = val[1..].to_string();
                }
                while val.ends_with('\'') || val.ends_with('"') || val.ends_with(';') {
                    val = val[..val.len()-1].to_string();
                }
                set.push((col, val));
            }
        }
        
        let where_clause = if where_pos < query.len() {
            Some(query[where_pos + 7..].trim().to_string())
        } else {
            None
        };
        
        Statement::Update(UpdateStatement {
            table,
            set,
            where_clause,
        })
    }

    fn parse_delete(&mut self) -> Statement {
        let query = self.query.clone();
        let query_upper = query.to_uppercase();
        
        // DELETE FROM table [WHERE condition]
        let from_pos = query_upper.find(" FROM ").unwrap_or(0);
        let where_pos = query_upper.find(" WHERE ").unwrap_or(query.len());
        
        let mut table = query[from_pos + 6..where_pos].trim().to_string();
        // Remove trailing semicolon
        while table.ends_with(';') || table.ends_with(')') {
            table.pop();
        }
        table = table.trim().to_string();
        
        let where_clause = if where_pos < query.len() {
            Some(query[where_pos + 7..].trim().to_string())
        } else {
            None
        };
        
        Statement::Delete(DeleteStatement {
            table,
            where_clause,
        })
    }

    fn parse_create_table(&mut self) -> Statement {
        let query = self.query.clone();
        
        // CREATE TABLE name (columns)
        let name_start = query.to_uppercase().find("TABLE ").unwrap() + 6;
        let paren_start = query.find('(').unwrap_or(query.len());
        
        let mut table_name = query[name_start..paren_start].trim().to_string();
        // Remove trailing semicolon and other punctuation
        while table_name.ends_with(';') || table_name.ends_with(')') {
            table_name.pop();
        }
        table_name = table_name.trim().to_string();
        
        // Parse columns if present
        let mut columns = vec![];
        if paren_start < query.len() {
            let paren_end = query.rfind(')').unwrap_or(query.len());
            let cols_str = &query[paren_start + 1..paren_end];
            
            for col_def in cols_str.split(',') {
                let col_def = col_def.trim();
                if !col_def.is_empty() {
                    // Parse "name TYPE" format
                    let parts: Vec<&str> = col_def.split_whitespace().collect();
                    if parts.len() >= 2 {
                        let col_name = parts[0].to_string();
                        let col_type = parts[1..].join(" ");
                        columns.push((col_name, col_type));
                    } else if parts.len() == 1 {
                        columns.push((parts[0].to_string(), "VARCHAR".to_string()));
                    }
                }
            }
        }
        
        Statement::CreateTable(CreateTableStatement {
            table_name,
            columns,
        })
    }

    fn parse_drop_table(&mut self) -> Statement {
        let query = self.query.clone();
        
        // DROP TABLE name
        let name_start = query.to_uppercase().find("TABLE ").unwrap() + 5;
        
        let mut table = query[name_start..].trim().to_string();
        // Remove trailing semicolon
        while table.ends_with(';') || table.ends_with(')') {
            table.pop();
        }
        table = table.trim().to_string();
        
        Statement::DropTable(DropTableStatement { table })
    }
}

/// Format a SELECT result for display
pub fn format_select_result(columns: &[String], rows: &[Vec<String>]) -> String {
    if rows.is_empty() {
        return "(0 rows)".to_string();
    }
    
    let mut result = String::new();
    
    // Header
    result.push_str(&columns.join(" | "));
    result.push('\n');
    result.push_str(&columns.iter().map(|_| "---").collect::<Vec<_>>().join(" | "));
    result.push('\n');
    
    // Rows
    for row in rows {
        result.push_str(&row.join(" | "));
        result.push('\n');
    }
    
    result.push_str(&format!("({} rows)", rows.len()));
    result
}
