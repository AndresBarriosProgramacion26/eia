# EZÃ

EZÃ is an economic in-memory cache under development. Batches A and B provide a storage engine with LRU and fixed-point GDSF eviction, integer micro-USD costs and named cost classes, a metadata-only Shadow LRU, and server-side lease coordination with fencing tokens. The RESP2 server, metrics endpoint, and benchmarks are assigned to later phases in [SPEC.md](SPEC.md).

Build and test with `cargo test`. The Rust library exposes `ServerState` for atomic cache, shadow, and lease operations. Share it through `Arc<Mutex<_>>`; release the guard before any future `.await`. Start periodic expiration cleanup with `start_sweeper`.
