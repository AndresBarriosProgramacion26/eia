# EZÃ cost model (Phases 1–2)

Costs used for eviction are integer micro-USD. `COST_MICROUSD` takes precedence over a named class, which takes precedence over `COST_MS` converted using an explicitly configured micro-USD per millisecond rate. Observed fill latency is the last fallback if that rate exists. Without a resolved financial input, cost is zero. Milliseconds remain telemetry when there is no conversion rate; observed fill latency includes scheduling and network time.

A class name is validated even when an explicit cost overrides its amount. Resolution produces a `CostResolution` that callers place into a cache entry using `PutOptions`. The entry stores the **snapshot** of micro-USD and class name. Updating a class affects subsequent writes only; it never mutates existing entries or GDSF priorities.

GDSF uses `L + floor(F × C × 2^24 / S)` with saturating integer arithmetic. `S` is the engine's already accounted size (`key + value + 64` bytes). The 64-byte overhead is an accounting estimate, not actual allocator RSS, and is never added again during scoring. `L` becomes the evicted entry's priority. Equal scores evict the oldest sequence first.
