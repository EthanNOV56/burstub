use std::path::Path;

pub trait ManageDisk {}
pub struct DiskManager;

impl ManageDisk for DiskManager {}

impl DiskManager {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self
    }
}
