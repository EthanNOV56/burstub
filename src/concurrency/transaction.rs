use std::fmt::Display;

pub trait Transaction {
    fn get_transaction_state(&self) -> TransactionState;
    fn get_transaction_id_human_readable(&self) -> String;
}

pub enum TransactionState {
    RUNNING = 0,
    TAINTED,
    COMMITTED = 100,
    ABORTED,
}

impl Display for TransactionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionState::RUNNING => write!(f, "RUNNING"),
            TransactionState::TAINTED => write!(f, "TAINTED"),
            TransactionState::COMMITTED => write!(f, "COMMITTED"),
            TransactionState::ABORTED => write!(f, "ABORTED"),
        }
    }
}
