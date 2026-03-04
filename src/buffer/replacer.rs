//! LRU-K Replacer for BurstUB buffer pool
//! 
//! The LRU-K replacer evicts the frame with the oldest backward k-distance.
//! A frame's backward k-distance is defined as the time difference between
//! the current timestamp and the frame's k-th most recent access.

use std::collections::{HashMap, VecDeque};

use crate::common::config::FrameId;

/// LRU-K Replacer implementation
#[derive(Debug)]
pub struct LRUReplacer {
    /// Maximum number of past accesses to track
    k: usize,
    /// Current timestamp
    current_time: u64,
    /// Frame history: frame_id -> access times (most recent first)
    access_history: HashMap<FrameId, VecDeque<u64>>,
    /// Frames that are currently pinned (cannot be evicted)
    pinned_frames: HashMap<FrameId, VecDeque<u64>>,
    /// Number of evictable frames
    evictable_count: usize,
}

impl LRUReplacer {
    /// Create a new LRU-K replacer
    pub fn new(k: usize) -> Self {
        Self {
            k,
            current_time: 0,
            access_history: HashMap::new(),
            pinned_frames: HashMap::new(),
            evictable_count: 0,
        }
    }

    /// Record an access to a frame
    pub fn record_access(&mut self, frame_id: FrameId) {
        self.current_time += 1;
        let timestamp = self.current_time;

        // Move from pinned to access_history if it was pinned
        if let Some(history) = self.pinned_frames.remove(&frame_id) {
            self.access_history.insert(frame_id, history);
            self.evictable_count += 1;
        }

        // Add to access history
        let history = self.access_history.entry(frame_id).or_insert_with(VecDeque::new);
        history.push_front(timestamp);
        
        // Keep only k most recent accesses
        while history.len() > self.k {
            history.pop_back();
        }
    }

    /// Pin a frame (should not be evicted)
    pub fn pin(&mut self, frame_id: FrameId) {
        // Remove from evictable count
        if self.access_history.contains_key(&frame_id) {
            self.evictable_count = self.evictable_count.saturating_sub(1);
        }

        // Move to pinned frames
        if let Some(history) = self.access_history.remove(&frame_id) {
            self.pinned_frames.insert(frame_id, history);
        }
    }

    /// Unpin a frame (can be evicted)
    pub fn unpin(&mut self, frame_id: FrameId) {
        // If it's in pinned frames, move to access history
        if let Some(history) = self.pinned_frames.remove(&frame_id) {
            self.access_history.insert(frame_id, history);
            self.evictable_count += 1;
        }
    }

    /// Select a victim frame to evict
    /// Returns None if no frame can be evicted
    pub fn victim(&mut self) -> Option<FrameId> {
        if self.evictable_count == 0 {
            return None;
        }

        let mut max_backward_k_dist: u64 = 0;
        let mut victim_frame: Option<FrameId> = None;

        for (frame_id, history) in &self.access_history {
            // Skip pinned frames
            if self.pinned_frames.contains_key(frame_id) {
                continue;
            }

            let backward_k_dist = self.calculate_backward_k_dist(history);

            if backward_k_dist > max_backward_k_dist {
                max_backward_k_dist = backward_k_dist;
                victim_frame = Some(*frame_id);
            }
        }

        if let Some(frame_id) = victim_frame {
            // Remove from access history
            self.access_history.remove(&frame_id);
            self.evictable_count = self.evictable_count.saturating_sub(1);
        }

        victim_frame
    }

    /// Calculate backward k-distance for a frame
    fn calculate_backward_k_dist(&self, history: &VecDeque<u64>) -> u64 {
        if history.len() < self.k {
            // If less than k accesses, backward k-distance is infinity
            return u64::MAX;
        }

        // Get k-th most recent access
        let kth_access = history.iter().nth(self.k - 1).copied().unwrap_or(0);
        self.current_time - kth_access
    }

    /// Get number of evictable frames
    pub fn size(&self) -> usize {
        self.evictable_count
    }

    /// Check if a frame is evictable
    pub fn is_evictable(&self, frame_id: FrameId) -> bool {
        !self.pinned_frames.contains_key(&frame_id) && self.access_history.contains_key(&frame_id)
    }
}

impl Default for LRUReplacer {
    fn default() -> Self {
        Self::new(10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lru_k_replacer() {
        let mut replacer = LRUReplacer::new(2);
        
        // Initially no victim
        assert!(replacer.victim().is_none());
        
        // Record accesses
        replacer.record_access(FrameId(0));
        replacer.record_access(FrameId(1));
        replacer.record_access(FrameId(0));
        
        // Pin frame 0
        replacer.pin(FrameId(0));
        
        // Should evict frame 1 (only evictable)
        let victim = replacer.victim();
        assert_eq!(victim, Some(FrameId(1)));
        
        // Unpin frame 0
        replacer.unpin(FrameId(0));
        
        // Now both should be candidates
        assert!(replacer.size() > 0);
    }
}
