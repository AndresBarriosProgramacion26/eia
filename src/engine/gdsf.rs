use super::{Entry, EvictionPolicy};
use bytes::Bytes;
use std::collections::{BTreeSet, HashMap};

pub const PRIORITY_SCALE: u128 = 1 << 24;

pub fn gdsf_priority(
    inflation_l: u128,
    freq: u32,
    cost_micro_usd: u64,
    accounted_size_bytes: usize,
) -> u128 {
    let eff_size = accounted_size_bytes.max(1) as u128;
    let delta = (freq as u128)
        .saturating_mul(cost_micro_usd as u128)
        .saturating_mul(PRIORITY_SCALE)
        / eff_size;
    inflation_l.saturating_add(delta)
}

#[derive(Debug, Default)]
pub struct GdsfPolicy {
    order: BTreeSet<(u128, u128, Bytes)>,
    index: HashMap<Bytes, (u128, u128)>,
    inflation_l: u128,
}

impl GdsfPolicy {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn inflation_l(&self) -> u128 {
        self.inflation_l
    }
    pub fn priority(&self, key: &[u8]) -> Option<u128> {
        self.index.get(key).map(|(score, _)| *score)
    }
}

impl EvictionPolicy for GdsfPolicy {
    fn upsert(&mut self, entry: &Entry) {
        self.remove(&entry.key);
        let score = gdsf_priority(
            self.inflation_l,
            entry.access_count,
            entry.cost.micro_usd,
            entry.accounted_size_bytes,
        );
        self.order.insert((score, entry.seq_id, entry.key.clone()));
        self.index.insert(entry.key.clone(), (score, entry.seq_id));
    }
    fn remove(&mut self, key: &[u8]) {
        if let Some((key, (score, seq))) = self.index.remove_entry(key) {
            self.order.remove(&(score, seq, key));
        }
    }
    fn evict(&mut self) -> Option<Bytes> {
        let (score, _, key) = self.order.pop_first()?;
        self.index.remove(&key);
        self.inflation_l = score;
        Some(key)
    }
    fn clear(&mut self) {
        self.order.clear();
        self.index.clear();
        self.inflation_l = 0;
    }
}
