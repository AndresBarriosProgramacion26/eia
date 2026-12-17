use super::Entry;
use bytes::Bytes;

/// Index policy: the cache owns values and calls these methods on every change.
pub trait EvictionPolicy {
    fn upsert(&mut self, entry: &Entry);
    fn remove(&mut self, key: &[u8]);
    fn evict(&mut self) -> Option<Bytes>;
    fn clear(&mut self);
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
}
