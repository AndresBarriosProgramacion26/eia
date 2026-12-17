use super::{Entry, EvictionPolicy};
use bytes::Bytes;
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Default)]
pub struct LruPolicy {
    order: BTreeSet<(u128, Bytes)>,
    index: HashMap<Bytes, u128>,
}

impl LruPolicy {
    pub fn new() -> Self {
        Self::default()
    }
}

impl EvictionPolicy for LruPolicy {
    fn upsert(&mut self, entry: &Entry) {
        self.remove(&entry.key);
        self.order.insert((entry.seq_id, entry.key.clone()));
        self.index.insert(entry.key.clone(), entry.seq_id);
    }
    fn remove(&mut self, key: &[u8]) {
        if let Some((key, seq)) = self.index.remove_entry(key) {
            self.order.remove(&(seq, key));
        }
    }
    fn evict(&mut self) -> Option<Bytes> {
        let (_, key) = self.order.pop_first()?;
        self.index.remove(&key);
        Some(key)
    }
    fn clear(&mut self) {
        self.order.clear();
        self.index.clear();
    }
}
