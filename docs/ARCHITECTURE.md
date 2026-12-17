# EIA architecture

EIA has two Tokio TCP listeners. The RESP2 listener accepts cache commands; the lightweight HTTP listener serves Prometheus text at `/metrics`. Each RESP2 connection buffers partial frames and processes pipelined frames in order. The parser enforces 1,024 array elements, 16 MiB bulk strings, and 16 levels of nesting. Command dispatch calls the synchronous `ServerState` API and does not inspect eviction indexes.

`ServerState` holds Production Cache, Shadow LRU, cost classes, leases, bounded pending-miss attribution, and counters. Connections share one `Arc<std::sync::Mutex<ServerState<_>>>`. The lock covers each command mutation and snapshot, then is released before any socket write or other `.await`. A Tokio interval sweeps expired production entries, shadow entries, leases, and pending misses every 100 ms. Lazy expiration also occurs on relevant key operations.

Production Cache owns `Bytes` keys and values, expiration timestamps, resolved cost snapshots, accounted sizes, access frequencies, and sequence IDs. Its policy index is either sequence-ordered LRU or a GDSF `BTreeSet` ordered by fixed-point priority and sequence ID. Both entry and byte limits apply. Admission validates an entry before replacing a value or evicting a victim. Memory eviction and expiration have separate counters.

Shadow LRU stores key, logical size, recency, and expiration only. It never stores value bytes or changes Production decisions. It simulates the same logical limits and maintains its own sequence-ordered LRU. Its metadata footprint estimate is reported outside simulated cache capacity. Pending misses are bounded by `max_entries` (minimum one) and expire after 30 seconds by default or at a lease deadline. Known costs are charged when a production hit is a shadow miss, or when a later write resolves a production miss.

The lease coordinator keeps a single global `u64` counter seeded from checked Unix epoch milliseconds. Each active lease records acquisition and expiration instants plus WAIT count. A valid commit checks token, expiration, size, cost class, and TTL before it stores a value. DEL, direct SET, `EXPIRE <= 0`, and FLUSHDB invalidate matching leases. No per-key token tombstones are retained.

COST.STATS and `/metrics` read the same live state. Financial totals remain integer micro-USD. JSON adds decimal USD strings and presentation ratios; Prometheus exposes the exact integer totals and a signed savings gauge. The server does not persist data or replicate it.
