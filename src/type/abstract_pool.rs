use anyhow::Result;

pub trait AbstractPool<T> {
    fn alloc(&self, bytes_size: usize) -> Result<&T>;
    fn free(&self, data: &T) -> Result<()>;
}
