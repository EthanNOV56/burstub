use crate::storage::disk::disk_manager::ManageDisk;

pub struct DiskManagerUnlimitedMemory;

impl ManageDisk for DiskManagerUnlimitedMemory {}

impl DiskManagerUnlimitedMemory {
    pub fn new() -> Self {
        Self
    }
}
