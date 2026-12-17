# EZÃ

EZÃ is an economic in-memory cache under development. Phases 1–2 provide a storage engine with LRU and fixed-point GDSF eviction, integer micro-USD cost resolution, and named cost classes. The server, leases, Shadow LRU, metrics, and benchmarks are assigned to later phases in [SPEC.md](SPEC.md).

Build and test with `cargo test`. Use the `eza` library from Rust code; there is no network server yet.
