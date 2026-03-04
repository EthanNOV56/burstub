use crate::common::config::{BURSTUB_PAGE_SIZE, DEFAULT_DB_IO_SIZE, PageId};

use anyhow::{Error, Result};
use tokio::sync::oneshot;

use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
    sync::Mutex,
};

struct FileHandle {
    file: std::fs::File,
}

impl FileHandle {
    fn new(path: impl AsRef<Path>) -> Result<Self> {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;

        Ok(Self { file })
    }
}

pub trait ManageDisk: Send + Sync {
    /// Shut down the disk manager and close all the file resources.
    // fn shutdown(&mut self);

    /// Increases the size of the database file.
    ///
    /// This function works like a dynamic array, where the capacity is doubled until all pages can fit.
    ///
    /// # Arguments
    /// * `pages` - The number of pages the caller wants the file used for storage to support.
    fn increase_disk_space(&mut self, pages: usize) -> Result<()>;

    /// Write a page to the database file.
    ///
    /// # Arguments
    /// * `page_id` - id of the page
    /// * `page_data` - raw page data
    fn write_page(&mut self, PageId: PageId, page_data: &[u8]) -> Result<()>;

    /// Read a page from the database file.
    ///
    /// # Arguments
    /// * `page_id` - id of the page
    /// * `page_data` - output buffer
    fn read_page(&mut self, page_id: PageId, page_data: &mut [u8]) -> Result<()>;

    /// Delete a page from the database file. Reclaim the disk space.
    ///
    /// # Arguments
    /// * `page_id` - id of the page
    fn delete_page(&mut self, page_id: PageId) -> Result<()>;

    /// Flush the entire log buffer into disk.
    ///
    /// # Arguments
    /// * `log_data` - raw log data
    /// * `size` - size of log entry
    fn write_log(&mut self, log_data: &[u8], size: usize) -> Result<()>;

    /// Read a log entry from the log file.
    ///
    /// # Arguments
    /// * `log_data` - output buffer
    /// * `size` - size of the log entry
    /// * `offset` - offset of the log entry in the file
    fn read_log(&mut self, log_data: &mut [u8], size: usize, offset: usize) -> Result<()>;

    fn get_num_flushes(&self) -> usize;

    /// #Returns
    /// true iff the in-memory content has not been flushed yet
    fn get_flush_state(&self) -> bool;

    fn get_num_writes(&self) -> usize;

    fn get_num_deletes(&self) -> usize;

    /// Sets the future which is used to check for non-blocking flushes.
    ///
    /// #Arguments
    /// * `f` - the non-blocking flush check
    fn set_flush_log_future(&mut self, f: oneshot::Sender<()>) {
        self.flush_log_f_mut().replace(f);
    }

    /// Checks if the non-blocking flush future was set.
    fn has_flush_log_future(&self) -> bool {
        self.flush_log_f().is_some()
    }

    /// returns the log file name
    fn get_log_file_name(&self) -> String;

    fn flush_log_f(&self) -> &Option<oneshot::Sender<()>>;

    fn flush_log_f_mut(&mut self) -> &mut Option<oneshot::Sender<()>>;
}

pub fn get_file_size<F: AsRef<Path>>(file_name: F) -> Result<u64> {
    let path = file_name.as_ref();
    let metadata = path.metadata()?;
    Ok(metadata.len())
}

pub struct DiskManager {
    // stream to write log file
    // std::fstream log_io_;
    log_name: String,
    // stream to write db file
    // std::fstream db_io_;
    file_name: String,
    num_flushes: usize,
    num_writes: usize,
    num_deletes: usize,
    flush_log: bool,
    flush_log_f: Option<oneshot::Sender<()>>,
    // With multiple buffer pool instances, need to protect file access
    db_io_latch: Mutex<()>,
    ///The number of pages allocated to the DBMS on disk. */
    pages: usize,
    ///The capacity of the file used for storage on disk. */
    page_capacity: usize,
}

impl ManageDisk for DiskManager {
    fn increase_disk_space(&mut self, pages: usize) -> Result<()> {
        let _g = self.db_io_latch.lock().unwrap();
        if pages < self.pages {
            return Err(Error::msg(
                "pages must be greater than or equal to the current number of pages",
            ));
        }
        self.pages = pages;
        while self.page_capacity < self.pages {
            self.page_capacity *= 2;
        }

        // std::filesystem::resize_file(file_name_, (page_capacity_ + 1) * BUSTUB_PAGE_SIZE);
        // assert(static_cast<size_t>(GetFileSize(file_name_)) >= page_capacity_ * BUSTUB_PAGE_SIZE);
        Ok(())
    }

    fn write_page(&mut self, page_id: PageId, page_data: &[u8]) -> Result<()> {
        let _g = self.db_io_latch.lock().unwrap();
        let mut db = File::options()
            .read(true)
            .write(true)
            .create(true)
            .open(&self.file_name)?;
        let offset = page_id.0 as u64 * BURSTUB_PAGE_SIZE;
        self.num_writes += 1;
        db.seek(SeekFrom::Start(offset))?;
        db.write_all(page_data)?;
        db.flush()?;
        Ok(())
    }

    fn read_page(&mut self, page_id: PageId, page_data: &mut [u8]) -> Result<()> {
        let _g = self.db_io_latch.lock().unwrap();
        let mut db = File::options()
            .read(true)
            .write(true)
            .create(true)
            .open(&self.file_name)?;
        let offset = page_id.0 as u64 * BURSTUB_PAGE_SIZE;
        if offset > get_file_size(&self.file_name)? {
            return Err(Error::msg(format!(
                "I/O error: Read past the end of file at offset {}",
                offset
            )));
        }
        db.seek(SeekFrom::Start(offset))?;
        db.read_exact(page_data)?;
        // Check if the file ended before we could read a full page.
        // int read_count = db_io_.gcount();
        // if (read_count < BUSTUB_PAGE_SIZE) {
        //   LOG_DEBUG("I/O error: Read hit the end of file at offset %d, missing %d bytes", offset,
        //             BUSTUB_PAGE_SIZE - read_count);
        //   db_io_.clear();
        //   memset(page_data + read_count, 0, BUSTUB_PAGE_SIZE - read_count);
        // }
        Ok(())
    }

    /// This is a no-op for now without a more complex data structure to
    /// track deallocated pages.
    fn delete_page(&mut self, page_id: PageId) -> Result<()> {
        self.num_deletes += 1;
        Ok(())
    }

    /// Write the contents of the log into disk file
    /// Only return when sync is done, and only perform sequence write
    fn write_log(&mut self, log_data: &[u8], size: usize) -> Result<()> {
        Ok(())
    }

    fn read_log(&mut self, log_data: &mut [u8], size: usize, offset: usize) -> Result<()> {
        Ok(())
    }

    fn get_num_flushes(&self) -> usize {
        self.num_flushes
    }

    fn get_num_deletes(&self) -> usize {
        self.num_deletes
    }

    fn get_num_writes(&self) -> usize {
        self.num_writes
    }

    fn get_flush_state(&self) -> bool {
        self.flush_log
    }

    fn flush_log_f(&self) -> &Option<oneshot::Sender<()>> {
        &self.flush_log_f
    }

    fn flush_log_f_mut(&mut self) -> &mut Option<oneshot::Sender<()>> {
        &mut self.flush_log_f
    }

    fn get_log_file_name(&self) -> String {
        self.log_name.clone()
    }
}

impl Default for DiskManager {
    fn default() -> Self {
        Self {
            log_name: String::new(),
            file_name: String::new(),
            num_flushes: 0,
            num_writes: 0,
            num_deletes: 0,
            flush_log: false,
            flush_log_f: None,
            db_io_latch: Mutex::new(()),
            pages: 0,
            page_capacity: DEFAULT_DB_IO_SIZE,
        }
    }
}

impl DiskManager {
    pub fn new(file_name: &str) -> Self {
        Self {
            log_name: format!("{}.log", file_name),
            file_name: file_name.to_string(),
            ..Default::default()
        }
    }
}
