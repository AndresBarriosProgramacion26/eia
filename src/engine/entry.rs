use crate::economics::Cost;
use bytes::Bytes;
use std::time::Instant;

/// Logical accounting estimate, not actual allocator RSS.
pub const ENTRY_OVERHEAD: usize = 64;

pub fn entry_size(key: &[u8], value: &[u8]) -> usize {
    key.len()
        .saturating_add(value.len())
        .saturating_add(ENTRY_OVERHEAD)
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub key: Bytes,
    pub value: Bytes,
    pub accounted_size_bytes: usize,
    pub cost: Cost,
    pub class: Option<String>,
    pub supplied_ms: Option<u64>,
    /// Observed fill latency, including scheduling and network delays.
    pub observed_fill_ms: Option<u64>,
    pub expires_at: Option<Instant>,
    pub access_count: u32,
    pub seq_id: u128,
}

impl Entry {
    pub fn is_expired(&self, now: Instant) -> bool {
        self.expires_at.is_some_and(|deadline| now >= deadline)
    }
}
