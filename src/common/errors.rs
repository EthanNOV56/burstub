use thiserror::Error;

#[derive(Error, Debug)]
pub enum BurstUBError {
    #[error("Invalid exception type: {0}")]
    Invalid(String),
    #[error("Value out of range: {0}")]
    OutOfRange(String),
    #[error("Conversion/casting error: {0}")]
    Conversion(String),
    #[error("Unknown type in the type subsystem: {0}")]
    UnknownType(String),
    #[error("Decimal-related error: {0}")]
    Decimal(String),
    #[error("Type mismatch: {0}")]
    TypeMismatch(String),
    #[error("Division by zero: {0}")]
    ZeroDivision(String),
    #[error("Incompatible type: {0}")]
    IncompatibleType(String),
    #[error("Out of memory {0}")]
    OutOfMemory(String),
    #[error("Method not implemented: {0}")]
    NotImplemented(String),
    #[error("Execution exception: {0}")]
    Execution(String),
}

mod tests {
    #[allow(unused)]
    use super::*;

    #[test]
    fn test_burstub_error() {
        assert_eq!(
            BurstUBError::Invalid("test".to_string()).to_string(),
            "Invalid exception type: test"
        );
        assert_eq!(
            BurstUBError::OutOfRange("test".to_string()).to_string(),
            "Value out of range: test"
        );
        assert_eq!(
            BurstUBError::Conversion("test".to_string()).to_string(),
            "Conversion/casting error: test"
        );
        assert_eq!(
            BurstUBError::UnknownType("test".to_string()).to_string(),
            "Unknown type in the type subsystem: test"
        );
        assert_eq!(
            BurstUBError::Decimal("test".to_string()).to_string(),
            "Decimal-related error: test"
        );
        assert_eq!(
            BurstUBError::TypeMismatch("test".to_string()).to_string(),
            "Type mismatch: test"
        );
        assert_eq!(
            BurstUBError::ZeroDivision("test".to_string()).to_string(),
            "Division by zero: test"
        );
        assert_eq!(
            BurstUBError::IncompatibleType("test".to_string()).to_string(),
            "Incompatible type: test"
        );
        assert_eq!(
            BurstUBError::OutOfMemory("test".to_string()).to_string(),
            "Out of memory test"
        );
        assert_eq!(
            BurstUBError::NotImplemented("test".to_string()).to_string(),
            "Method not implemented: test"
        );
        assert_eq!(
            BurstUBError::Execution("test".to_string()).to_string(),
            "Execution exception: test"
        );
    }
}
