//! Table storage for BurstUB

pub mod table_page;
pub mod table_heap;
pub mod tuple;

// Re-exports for convenience
pub use table_heap::TableHeap;
pub use table_page::TablePage;
pub use tuple::{Tuple, TupleMeta};