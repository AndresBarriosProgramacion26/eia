use super::{Entry, EvictionPolicy, GdsfPolicy, LfuPolicy, LruPolicy};
use bytes::Bytes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyKind {
    Lru,
    Lfu,
    Gdsf,
}

impl PolicyKind {
    pub const ALL: [Self; 3] = [Self::Lru, Self::Lfu, Self::Gdsf];
    pub fn index(self) -> usize {
        match self {
            Self::Lru => 0,
            Self::Lfu => 1,
            Self::Gdsf => 2,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Lru => "LRU",
            Self::Lfu => "LFU",
            Self::Gdsf => "GDSF-f1",
        }
    }
    pub fn new_policy(self) -> Box<dyn EvictionPolicy + Send> {
        match self {
            Self::Lru => Box::new(LruPolicy::new()),
            Self::Lfu => Box::new(LfuPolicy::new()),
            Self::Gdsf => Box::new(GdsfPolicy::new()),
        }
    }
}

pub struct AdaptivePolicy {
    kind: PolicyKind,
    active: Box<dyn EvictionPolicy + Send>,
}

impl Default for AdaptivePolicy {
    fn default() -> Self {
        Self::new()
    }
}

impl AdaptivePolicy {
    pub fn new() -> Self {
        Self {
            kind: PolicyKind::Lru,
            active: PolicyKind::Lru.new_policy(),
        }
    }
    pub fn kind(&self) -> PolicyKind {
        self.kind
    }
}

impl EvictionPolicy for AdaptivePolicy {
    fn upsert(&mut self, entry: &Entry) {
        self.active.upsert(entry);
    }
    fn remove(&mut self, key: &[u8]) {
        self.active.remove(key);
    }
    fn evict(&mut self) -> Option<Bytes> {
        self.active.evict()
    }
    fn clear(&mut self) {
        self.active.clear();
    }
    fn adaptive_kind(&self) -> Option<PolicyKind> {
        Some(self.kind)
    }
    fn switch_adaptive(&mut self, kind: PolicyKind, entries: &[Entry]) -> bool {
        if kind == self.kind {
            return false;
        }
        let mut replacement = kind.new_policy();
        let mut ordered: Vec<_> = entries.iter().collect();
        ordered.sort_by_key(|entry| (entry.seq_id, entry.key.clone()));
        for entry in ordered {
            replacement.upsert(entry);
        }
        self.active = replacement;
        self.kind = kind;
        true
    }
}
