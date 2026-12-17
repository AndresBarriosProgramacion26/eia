# EZÃ cost model (Phases 1–2)

Costs used for eviction are integer micro-USD. `COST_MICROUSD` takes precedence over a named class, which takes precedence over `COST_MS` converted using an explicitly configured micro-USD per millisecond rate. Observed fill latency is the last fallback if that rate exists. Without a resolved financial input, cost is zero. Milliseconds remain telemetry when there is no conversion rate; observed fill latency includes scheduling and network time.

A class name is validated even when an explicit cost overrides its amount. Resolution produces a `CostResolution` that callers place into a cache entry using `PutOptions`. The entry stores the **snapshot** of micro-USD and class name. Updating a class affects subsequent writes only; it never mutates existing entries or GDSF priorities.

GDSF uses `L + floor(F × C × 2^24 / S)` with saturating integer arithmetic. `S` is the engine's already accounted size (`key + value + 64` bytes). The 64-byte overhead is an accounting estimate, not actual allocator RSS, and is never added again during scoring. `L` becomes the evicted entry's priority. Equal scores evict the oldest sequence first.

## Shadow attribution and leases (Phases 3–4)

Shadow LRU stores keys, logical entry sizes, recency, and expirations; no value bytes. Its metadata estimate is `key.len() + 64` per key and is outside the simulated cache capacity. Both caches enforce the same logical entry and byte limits, while their eviction choices may differ.

A production hit paired with a shadow miss charges the known production entry cost to shadow immediately. A production miss paired with a shadow hit charges production only when a later fill resolves the pending miss. A miss in both charges both on fill. Pending misses are bounded by `max_entries` (minimum one) and expire after 30 seconds by default, or at the lease deadline. A successful lease commit alone adds `coalesced_waits × committed_cost` to stampede avoidance. That amount never enters eviction savings.

`coalesced_waits` counts WAIT replies, not guaranteed unique clients. Shadow savings estimate a counterfactual policy and are not guaranteed realized cash savings. Observed fill latency includes scheduling and network delays; it is saved as telemetry even without a conversion rate.
