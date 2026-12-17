mod admission;
mod cache;
mod entry;
mod eviction;
mod gdsf;
mod lru;

pub use admission::{AdmissionError, CacheConfig};
pub use cache::{Cache, PutOptions, RemovalReason};
pub use entry::{ENTRY_OVERHEAD, Entry, entry_size};
pub use eviction::EvictionPolicy;
pub use gdsf::{GdsfPolicy, PRIORITY_SCALE, gdsf_priority};
pub use lru::LruPolicy;
