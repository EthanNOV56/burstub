use crate::concurrency::transaction::Transaction;

pub trait TransactionManager {
    fn current_txn(&self) -> Option<&Box<dyn Transaction>>;
}
