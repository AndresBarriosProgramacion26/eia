# EIA design decisions

- **Single atomic boundary.** One `Arc<std::sync::Mutex<ServerState<_>>>` covers cache, policy, Shadow LRU, leases, pending misses, classes, and accounting. Synchronous dispatch finishes before socket writes or any `.await`. This favors correctness and clear fencing semantics over maximum multicore write throughput.
- **Logical sizing.** The engine computes key + value + 64 bytes; the 64-byte `ENTRY_OVERHEAD` is an estimate, not allocator RSS. GDSF consumes that already accounted size without adding overhead again. Shadow metadata is reported separately from logical cache capacity.
- **Checked fencing.** Lease tokens use one global `u64` counter with checked epoch-millisecond seed and checked increments. Exhaustion rejects new leases. There are no permanent per-key token tombstones, so memory does not grow with historical keys.
- **WAIT replies.** A competing acquisition receives a retry interval. The server maintains no blocking wait queue. Repeated retries can increment `coalesced_waits` more than once for one client.
- **Snapshot cost classes.** Updating a class does not mutate cached entries or GDSF priorities. Financial values stay integer micro-USD; any millisecond conversion needs an explicit rate. Observed fill latency includes network and scheduling delay.
- **Bounded attribution.** Pending misses are limited by `max_entries` (minimum one), oldest entries drop when full, and expiration prevents late charges. The 100 ms Tokio sweep plus lazy key expiration keeps caches and leases bounded.
- **RESP2 and HTTP scope.** RESP2 framing is bounded by array count, bulk size, and nesting. Bad frames receive `-ERR` and a closed connection. Metrics use a small Tokio HTTP listener with bounded headers instead of axum or hyper.
- **Project rename.** EZÃ/eza was renamed EIA/eia because `eza` is already the name of a widely used `ls` replacement. The working directory can be renamed separately. `SPEC.md` stays at the repository root, untouched, as the original v1 specification artifact.
- **ASCII identifiers.** The display name, Cargo package, Rust crate, and Prometheus metrics use EIA/eia consistently.
- **Measured benchmark scope.** Direct-cache baselines compare LRU and GDSF under identical traces. The full-state variant measures Shadow LRU plus accounting overhead, which is explicitly labeled in benchmark results.

Deferred v2 ideas in the specification include io_uring, NUMA pinning, hugepages, WASM, replication, distributed clustering, WAL, persistence, Lua scripting, full Redis compatibility, machine-learning eviction, and complex admission. None are implemented here.

A future v2 might offer optional `--shadow off` or sampled Shadow LRU mode for deployments that prefer less in-process counterfactual overhead. Neither mode is implemented in v1; the current server always maintains Shadow LRU. Such an option would need explicit semantics for disabled or sampled savings estimates.
