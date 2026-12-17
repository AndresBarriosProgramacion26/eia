use super::Entry;
use bytes::Bytes;

/// Index policy: the cache owns values and calls these methods on every change.
pub trait EvictionPolicy {
    fn upsert(&mut self, entry: &Entry);
    fn remove(&mut self, key: &[u8]);
    fn evict(&mut self) -> Option<Bytes>;
    fn clear(&mut self);
    fn adaptive_kind(&self) -> Option<super::PolicyKind> {
        None
    }
    fn switch_adaptive(&mut self, _kind: super::PolicyKind, _entries: &[Entry]) -> bool {
        false
    }
}

impl<T: EvictionPolicy + ?Sized> EvictionPolicy for Box<T> {
    fn upsert(&mut self, entry: &Entry) {
        (**self).upsert(entry);
    }
    fn remove(&mut self, key: &[u8]) {
        (**self).remove(key);
    }
    fn evict(&mut self) -> Option<Bytes> {
        (**self).evict()
    }
    fn clear(&mut self) {
        (**self).clear();
    }
    fn adaptive_kind(&self) -> Option<super::PolicyKind> {
        (**self).adaptive_kind()
    }
    fn switch_adaptive(&mut self, kind: super::PolicyKind, entries: &[Entry]) -> bool {
        (**self).switch_adaptive(kind, entries)
    }
}
