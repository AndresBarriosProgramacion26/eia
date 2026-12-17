# EZÃ design decisions (Phases 1–2)

The cache owns byte values and capacity accounting; eviction policies own indexes only. `put` validates admission before replacing any existing entry and returns evicted entries directly. Sequence IDs use checked `u128` increments; exhaustion rejects writes and does not wrap.

The 64-byte entry overhead is a logical accounting estimate, not allocator RSS. It is counted once by the engine and supplied unchanged to GDSF. Cost classes use write-time snapshots: class updates do not retroactively alter cached cost or policy order. `initial_freq` is either 0 or 1, defaulting to 1.

A later batch will wrap cache and related state in a single mutex for atomic lease and shadow operations. This batch provides storage, eviction, cost resolution, and class registry only. The crate name `eza` is ASCII while the product name is EZÃ.

## Batch B

`ServerState` groups production storage, Shadow LRU, class registry, lease coordinator, pending misses, and counters. Callers share one `Arc<Mutex<ServerState<_>>>`; methods are synchronous so no guard crosses an await. The sweep worker briefly locks state on an interval and stops when dropped.

Shadow stores no value bytes. Its metadata estimate is reported separately from logical cache capacity. Pending attribution uses a bounded map with oldest-entry removal when full; expiration and lease release clear the relevant record. The single global token counter is seeded from checked Unix epoch milliseconds and uses checked increments. It has no per-key tombstones and fails closed on exhaustion. WAIT replies avoid blocking queues. Direct writes validate before invalidating a lease; memory eviction and TTL expiration do not invalidate unrelated leases.

## Batch C

The RESP2 parser bounds array length (1024), bulk length (16 MiB), and nesting (16). It processes partial and pipelined frames incrementally; malformed frames receive `-ERR` and the connection closes. The command dispatcher uses `ServerState` methods and does not access eviction indexes. The Tokio listener runs a 100 ms expiration sweep alongside connection acceptance. Each command locks shared state only for synchronous dispatch and writes the response after releasing the guard. The `--metrics-port` CLI flag is accepted for the Phase 6 listener.
