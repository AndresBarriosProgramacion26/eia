# EZÃ

EZÃ is an economic in-memory cache under development. Batches A and B provide a storage engine with LRU and fixed-point GDSF eviction, integer micro-USD costs and named cost classes, a metadata-only Shadow LRU, and server-side lease coordination with fencing tokens. The RESP2 TCP server is available with the commands in Section 10 of [SPEC.md](SPEC.md). The metrics listener and benchmarks are assigned to later phases.

Build and test with `cargo test`. Run with `cargo run -- --host 127.0.0.1 --port 6379`; see `cargo run -- --help` for limits and policy flags. A RESP2 client such as `redis-cli` can use the implemented commands. The Rust library exposes `ServerState` for atomic cache, shadow, and lease operations. Share it through `Arc<Mutex<_>>`; release the guard before any future `.await`. Start periodic expiration cleanup with `start_sweeper`.
