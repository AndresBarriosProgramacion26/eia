use super::{Entry, EvictionPolicy};
use bytes::Bytes;
use std::collections::{BTreeSet, HashMap};

/// LFU, with the least recent access breaking frequency ties.
#[derive(Debug, Default)]
pub struct LfuPolicy {
    order: BTreeSet<(u32, u128, Bytes)>,
    index: HashMap<Bytes, (u32, u128)>,
}

impl LfuPolicy {
    pub fn new() -> Self {
        Self::default()
    }
}

impl EvictionPolicy for LfuPolicy {
    fn upsert(&mut self, entry: &Entry) {
        self.remove(&entry.key);
        self.order
            .insert((entry.access_count, entry.seq_id, entry.key.clone()));
        self.index
            .insert(entry.key.clone(), (entry.access_count, entry.seq_id));
    }
    fn remove(&mut self, key: &[u8]) {
        if let Some((key, (frequency, seq))) = self.index.remove_entry(key) {
            self.order.remove(&(frequency, seq, key));
        }
    }
    fn evict(&mut self) -> Option<Bytes> {
        let (_, _, key) = self.order.pop_first()?;
        self.index.remove(&key);
        Some(key)
    }
    fn clear(&mut self) {
        self.order.clear();
        self.index.clear();
    }
}
