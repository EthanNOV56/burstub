use std::sync::atomic::AtomicBool;

// Cycle detection is performed every CYCLE_DETECTION_INTERVAL milliseconds.
pub const CYCLE_DETECTION_INTERVAL: std::time::Duration = std::time::Duration::from_millis(50);

// True if logging should be enabled, false otherwise.
pub const ENABLE_LOGGING: AtomicBool = AtomicBool::new(false);

// If ENABLE_LOGGING is true, the log should be flushed to disk every LOG_TIMEOUT.
pub const LOG_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(1);

pub const GLOBAL_DISABLE_EXECUTION_EXCEPTION_PRINT: AtomicBool = AtomicBool::new(false);

pub const INVALID_FRAME_ID: isize = -1; // invalid frame id
pub const INVALID_PAGE_ID: isize = -1; // invalid page id
pub const INVALID_TXN_ID: isize = -1; // invalid transaction id
pub const INVALID_LSN: isize = -1; // invalid log sequence number

pub const BURSTUB_PAGE_SIZE: u64 = 4096; // size of a data page in byte
pub const BUFFER_POOL_SIZE: usize = 128; // size of buffer pool
pub const DEFAULT_DB_IO_SIZE: usize = 16; // starting size of file on disk
pub const LOG_BUFFER_SIZE: usize = (BUFFER_POOL_SIZE + 1) * BURSTUB_PAGE_SIZE as usize; // size of a log buffer in byte
pub const BUCKET_SIZE: usize = 50; // size of extendible hash bucket
pub const LRUK_REPLACER_K: usize = 10; // backward k-distance for lru-k

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct FrameId(pub i32); // frame id type
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct PageId(pub i32); // page id type
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct TxnId(pub i64); // transaction id type
#[derive(Clone, Copy, Debug)]
pub struct Lsn(pub i32); // log sequence number type
#[derive(Clone, Copy, Debug)]
pub struct SlotOffset(pub usize); // slot offset type
#[derive(Clone, Copy, Debug)]
pub struct ObjId(pub u16); // object id type

pub const TXN_START_ID: TxnId = TxnId(1 << 62); // first txn id

pub const VARCHAR_DEFAULT_LENGTH: usize = 128; // default length for varchar when constructing the column
