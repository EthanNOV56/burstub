use std::fmt::Display;

pub trait TransactionImpl {
    fn get_transaction_state(&self) -> TransactionState;
    fn get_transaction_id_human_readable(&self) -> String;
}

pub enum TransactionState {
    Running = 0,
    Tainted,
    Committed = 100,
    Aborted,
}

pub enum IsolationLevel {
    ReadUncommitted,
    SnapshotIsolation,
    Serializable,
}

impl Display for TransactionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionState::Running => write!(f, "RUNNING"),
            TransactionState::Tainted => write!(f, "TAINTED"),
            TransactionState::Committed => write!(f, "COMMITTED"),
            TransactionState::Aborted => write!(f, "ABORTED"),
        }
    }
}
