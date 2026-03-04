//! Frame structure for BurstUB buffer pool

use super::page::Page;
use crate::common::config::{FrameId, PageId};

/// Represents a frame in the buffer pool
/// A frame holds a page and its metadata
#[derive(Debug)]
pub struct Frame {
    /// Frame ID
    pub frame_id: FrameId,
    /// Page held by this frame (if any)
    page: Option<Page>,
    /// Pin count from the page
    pin_count: usize,
    /// Whether the page is dirty
    is_dirty: bool,
    /// Last access time (for LRU-K)
    last_access_time: u64,
    /// Access history for LRU-K (k most recent accesses)
    access_history: Vec<u64>,
}

impl Frame {
    /// Create a new empty frame
    pub fn new(frame_id: FrameId) -> Self {
        Self {
            frame_id,
            page: None,
            pin_count: 0,
            is_dirty: false,
            last_access_time: 0,
            access_history: Vec::new(),
        }
    }

    /// Check if frame is empty (no page)
    pub fn is_empty(&self) -> bool {
        self.page.is_none()
    }

    /// Check if frame is pinned
    pub fn is_pinned(&self) -> bool {
        self.pin_count > 0
    }

    /// Get the page ID if frame has a page
    pub fn get_page_id(&self) -> Option<PageId> {
        self.page.as_ref().map(|p| p.page_id)
    }

    /// Get pin count
    pub fn get_pin_count(&self) -> usize {
        self.pin_count
    }

    /// Pin the frame
    pub fn pin(&mut self) {
        self.pin_count += 1;
    }

    /// Unpin the frame
    pub fn unpin(&mut self) {
        if self.pin_count > 0 {
            self.pin_count -= 1;
        }
    }

    /// Check if dirty
    pub fn is_dirty(&self) -> bool {
        self.is_dirty
    }

    /// Mark as dirty
    pub fn mark_dirty(&mut self) {
        self.is_dirty = true;
    }

    /// Get the page
    pub fn get_page(&self) -> Option<&Page> {
        self.page.as_ref()
    }

    /// Get mutable page
    pub fn get_page_mut(&mut self) -> Option<&mut Page> {
        self.is_dirty = true;
        self.page.as_mut()
    }

    /// Set page to this frame
    pub fn set_page(&mut self, page: Page) {
        self.page = Some(page);
        self.pin_count = 1; // Initially pinned by the caller
        self.is_dirty = false;
    }

    /// Take page out of frame
    pub fn take_page(&mut self) -> Option<Page> {
        self.page.take()
    }

    /// Update last access time
    pub fn update_access(&mut self, timestamp: u64) {
        self.last_access_time = timestamp;
        self.access_history.push(timestamp);
    }

    /// Get last k access times
    pub fn get_k_accesses(&self, k: usize) -> Vec<u64> {
        self.access_history
            .iter()
            .rev()
            .take(k)
            .copied()
            .collect()
    }

    /// Reset the frame
    pub fn reset(&mut self) {
        self.page = None;
        self.pin_count = 0;
        self.is_dirty = false;
        self.last_access_time = 0;
        self.access_history.clear();
    }
}
