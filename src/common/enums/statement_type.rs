use std::fmt;

#[allow(non_camel_case_types)]
pub enum StatementType {
    INVALID,
    SELECT,
    INSERT,
    UPDATE,
    CREATE,
    DELETE,
    EXPLAIN,
    DROP,
    INDEX,
    VARIABLE_SET,
    VARIABLE_SHOW,
    TRANSACTION,
}

impl fmt::Display for StatementType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            StatementType::INVALID => "Invalid",
            StatementType::SELECT => "Select",
            StatementType::INSERT => "Insert",
            StatementType::UPDATE => "Update",
            StatementType::CREATE => "Create",
            StatementType::DELETE => "Delete",
            StatementType::EXPLAIN => "Explain",
            StatementType::DROP => "Drop",
            StatementType::INDEX => "Index",
            StatementType::VARIABLE_SET => "VariableSet",
            StatementType::VARIABLE_SHOW => "VariableShow",
            StatementType::TRANSACTION => "Transaction",
        };
        write!(f, "{}", name)
    }
}
