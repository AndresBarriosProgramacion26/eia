PROJECT: EZÃ
Rust Economic Cache Server — Complete Implementation Specification (v1)

You are a senior Rust systems engineer. Your task is to build a production-oriented, Redis-compatible economic caching server called EZÃ.

Work directly inside the existing project folder:
~/Coding/ezã  (shown in file manager as: antony / Coding / ezã)

This folder already contains `SPEC.md`. Preserve `SPEC.md`—do NOT delete or overwrite it.
Place `Cargo.toml` directly inside `ezã/` (do NOT create a nested `eza/` directory). Set Cargo package name = "eza" (Cargo package names must be ASCII alphanumeric, `-`, or `_` and cannot contain `ã`) and set `repository = "https://github.com/shayen71421/eza"`. Use "EZÃ" as the display/product name in docs, logs, and CLI help. Use MIT for LICENSE.

GitHub remote for this repository:
- Remote `origin`: `git@github.com:shayen71421/eza.git`
- Default branch: `main`

Do not stop after creating a scaffold within an assigned phase. Write actual working code, tests, documentation, and benchmarks strictly for the phases assigned in the current turn, verify them, commit and push per Section 23, then stop at the phase gate.

--------------------------------------------------------------------------------
1. PRODUCT VISION
--------------------------------------------------------------------------------
EZÃ is an economically optimized, Redis-compatible in-memory cache server written in Rust.

Traditional caches optimize:
- Recency.
- Frequency.
- Hit ratio.
- Memory utilization.

EZÃ optimizes:
The monetary cost of recomputing cached data relative to the memory required to retain it.

It has four defining capabilities operating together inside one Rust server (never as independent client-side libraries):
1. Redis-compatible RESP2 cache server.
2. Cost-aware GDSF-inspired eviction using explicit compute/USD cost, object size, and access frequency.
3. Native server-side single-flight through lease-based coordination and monotonically increasing fencing tokens.
4. Metadata-only Shadow LRU that continuously estimates how much money the production eviction policy saves compared with conventional LRU.

--------------------------------------------------------------------------------
2. STRICT V1 SCOPE
--------------------------------------------------------------------------------
Implement:
- Rust asynchronous server (Tokio).
- RESP2 protocol server.
- Standard commands: PING, GET, SET, DEL, EXISTS, TTL, EXPIRE, FLUSHDB, INFO.
- Custom economic & lease commands (defined exactly in Section 10).
- In-memory storage enforcing both max_entries and max_bytes.
- LRU and GDSF-inspired eviction behind a shared policy trait.
- Explicit integer micro-USD cost metadata and named cost classes.
- Native server-side cache leases with monotonically increasing fencing tokens.
- Lease invalidation on DEL, direct SET overwrite, EXPIRE <= 0, and FLUSHDB.
- Metadata-only Shadow LRU with exact read/fill cost attribution.
- Separate eviction savings and stampede-avoidance accounting.
- COST.STATS command suite (current, RESET, CLASSES, TOPKEYS).
- Prometheus-compatible plain-text /metrics HTTP endpoint.
- Reproducible benchmark workloads comparing LRU, GDSF (freq=0 and freq=1), and Shadow LRU.
- Unit, integration, and concurrency tests.

Do NOT implement in v1:
- io_uring.
- NUMA pinning.
- Hugepages.
- WASM.
- Replication.
- Distributed clustering.
- Write-ahead logging (WAL).
- Persistence.
- Lua scripting.
- Full Redis command compatibility.
- Machine-learning eviction.
- Complex admission algorithms.

Keep the code modular so these can be added later. Do not add unnecessary dependencies or features.

--------------------------------------------------------------------------------
3. PROJECT STRUCTURE
--------------------------------------------------------------------------------
Create the following layout directly inside `~/Coding/ezã/` (preserving the existing `SPEC.md`):

ezã/
├── SPEC.md                    # Existing specification (preserve & keep tracked)
├── Cargo.toml                 # package name = "eza", repository = "https://github.com/shayen71421/eza"
├── Cargo.lock
├── README.md
├── LICENSE                    # MIT License
├── .gitignore                 # Ignore /target, temp/IDE files (do NOT ignore SPEC.md or Cargo.lock)
│
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── config.rs
│   │
│   ├── server/
│   │   ├── mod.rs
│   │   ├── connection.rs
│   │   └── runtime.rs
│   │
│   ├── protocol/
│   │   ├── mod.rs
│   │   ├── parser.rs
│   │   ├── encoder.rs
│   │   └── commands.rs
│   │
│   ├── engine/
│   │   ├── mod.rs
│   │   ├── cache.rs
│   │   ├── entry.rs
│   │   ├── eviction.rs
│   │   ├── lru.rs
│   │   ├── gdsf.rs
│   │   └── admission.rs
│   │
│   ├── economics/
│   │   ├── mod.rs
│   │   ├── cost.rs
│   │   ├── cost_class.rs
│   │   ├── accounting.rs
│   │   └── stats.rs
│   │
│   ├── lease/
│   │   ├── mod.rs
│   │   ├── coordinator.rs
│   │   └── token.rs
│   │
│   ├── shadow/
│   │   ├── mod.rs
│   │   ├── simulator.rs
│   │   └── accounting.rs
│   │
│   ├── ttl/
│   │   ├── mod.rs
│   │   └── expiration.rs
│   │
│   └── metrics/
│       ├── mod.rs
│       └── prometheus.rs
│
├── tests/
│   ├── engine.rs
│   ├── gdsf.rs
│   ├── leases.rs
│   ├── shadow.rs
│   ├── economics.rs
│   └── resp_integration.rs
│
├── benches/
│   ├── eviction.rs
│   └── workloads.rs
│
└── docs/
    ├── ARCHITECTURE.md
    ├── PROTOCOL.md
    ├── COST_MODEL.md
    ├── BENCHMARKS.md
    └── DESIGN_DECISIONS.md

Adjust filenames only if necessary, preserving module separation. Inspect the existing `~/Coding/ezã/` folder before modifying files and preserve existing work where possible.

--------------------------------------------------------------------------------
4. TECHNOLOGY CHOICES & CONCURRENCY MODEL
--------------------------------------------------------------------------------
- Rust stable, edition 2024.
- `Cargo.toml` metadata: `name = "eza"`, `license = "MIT"`, `repository = "https://github.com/shayen71421/eza"`.
- `tokio` for async TCP networking and timers.
- `bytes` for zero-copy byte buffers.
- `std::collections::HashMap` (and `BTreeSet` for ordered GDSF priority).
- `thiserror` for structured errors.
- `clap` for CLI configuration.
- `tracing` (and `tracing-subscriber`) for structured logging.
- `serde` / `serde_json` only if helpful for clean JSON formatting in COST.STATS.
- `criterion` for benchmarks.
- Avoid heavy HTTP frameworks (no axum/hyper); serve Prometheus plain-text exposition format directly over a lightweight Tokio TCP listener.

Concurrency model (v1):
- Wrap the shared server state (storage engine, eviction policy, cost classes, lease coordinator, shadow simulator, and accounting counters) in a single `Arc<std::sync::Mutex<ServerState>>`.
- NEVER hold the mutex guard across an `.await` point.
- This establishes a single clean atomicity boundary across lease validation, invalidation, Shadow LRU updates, and cache mutations.

CLI configuration flags (reasonable defaults):
- `--host` (default `127.0.0.1`)
- `--port` (default `6379`)
- `--metrics-port` (default `9090`)
- `--max-entries` (default `100000`)
- `--max-bytes` (default `67108864` / 64 MiB)
- `--eviction-policy` (`gdsf` | `lru`, default `gdsf`)
- `--initial-freq` (`0` | `1`, default `1`)
- `--ms-to-microusd` (optional `u64` conversion rate; unset by default)
- `--default-lease-timeout-ms` (default `5000`)
- `--wait-retry-ms` (default `50`)

--------------------------------------------------------------------------------
5. STORAGE ENGINE & ADMISSION
--------------------------------------------------------------------------------
Implement the storage engine independent of RESP networking:

```rust
pub struct CacheConfig {
    pub max_entries: usize,
    pub max_bytes: usize,
}
```

Enforce both `max_entries` and `max_bytes` simultaneously.

Accounted entry size MUST be computed inside the engine (never trust caller-provided sizes):

```rust
pub const ENTRY_OVERHEAD: usize = 64;

pub fn entry_size(key: &[u8], value: &[u8]) -> usize {
    key.len()
        .saturating_add(value.len())
        .saturating_add(ENTRY_OVERHEAD)
}
```

Document explicitly that `ENTRY_OVERHEAD` is an accounting estimate, not actual allocator RSS.

Admission (`src/engine/admission.rs`):
- Keep v1 admission as a minimal pass-through enforcing `max_bytes` and `max_entries >= 1`.
- Reject oversized entries (where `entry_size(key, value) > max_bytes`) WITHOUT evicting or destroying any existing valid value (including any existing value stored under the same key).

Required engine capabilities:
- `get`, `put`, `delete`, `exists`, `flush_db`.
- `entry_count`, `bytes_used`.
- TTL expiration handling (distinct internal event type from eviction).
- `put()` returns evicted entries synchronously (never via callbacks).
- Direct `SET` overwrite invalidates any active lease for that key (coordinated inside the atomicity boundary).
- Exact internal accounting maintained across insert, replace, delete, TTL expire, eviction, and flush.

--------------------------------------------------------------------------------
6. EVICTION ENGINE
--------------------------------------------------------------------------------
Place eviction policies behind a trait independent of storage and protocol code.
Implement both:
- `LruPolicy` (deterministic doubly-linked list or sequence-ordered map).
- `GdsfPolicy` (exact fixed-point `BTreeSet` ordered by `(priority, seq_id)`).

GDSF scoring formula:
H(k) = L + (F(k) * C(k) * SCALE) / S(k)

Where:
- `L` (`u128`): inflation/aging value, updated to the evicted entry's priority on each eviction.
- `F(k)` (`u32`): access frequency.
- `C(k)` (`u64`): resolved recomputation cost in `micro_usd`.
- `S(k)` (`usize`): ALREADY-ACCOUNTED entry size returned by `entry_size()` (do NOT add `ENTRY_OVERHEAD` a second time).
- `SCALE` (`u128`): `1 << 24`.

```rust
pub const PRIORITY_SCALE: u128 = 1 << 24;

pub fn gdsf_priority(
    inflation_l: u128,
    freq: u32,
    cost_micro_usd: u64,
    accounted_size_bytes: usize,
) -> u128 {
    let eff_size = accounted_size_bytes.max(1) as u128;

    let delta = (freq as u128)
        .saturating_mul(cost_micro_usd as u128)
        .saturating_mul(PRIORITY_SCALE)
        / eff_size;

    inflation_l.saturating_add(delta)
}
```

Requirements:
- Use saturating arithmetic everywhere; overflow must never wrap a high-value entry into a low-priority entry.
- Break equal priority scores deterministically by oldest insertion/last-access monotonic `seq_id` first.
- Default new-entry frequency to `1`, controlled by configurable `initial_freq` (supporting `0` vs `1`).
- Track access count, recomputation cost, accounted size, and last-access/insert `seq_id`.
- Do NOT describe GDSF as a machine-learning algorithm.

Test edge cases:
- Expensive small vs cheap large entries.
- Equal-cost entries (deterministic tie-breaking).
- Frequency increases over time.
- Overflow and saturation.
- Zero-cost entries.
- High-frequency cheap entries vs cold expensive entries.
- `initial_freq = 0` vs `initial_freq = 1`.
- Aging behavior under `L` inflation.

--------------------------------------------------------------------------------
7. ECONOMIC COST MODEL
--------------------------------------------------------------------------------
All internal financial accounting uses integer micro-USD:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cost {
    pub micro_usd: u64,
}
```

Use `u128` for accumulated totals and `i128` for signed savings deltas. Never use floating-point arithmetic for financial accounting; convert to decimal USD only during presentation.

Use one scoring unit per server instance (`micro_usd`). Do not mix milliseconds and micro-USD directly without an explicit conversion rate.

Supported cost inputs:
1. `COST_MICROUSD <n>`: Explicit estimated or measured recomputation expenditure.
2. `CLASS <name>`: Resolves default `micro_usd` from the named cost class registry.
3. `COST_MS <n>`: Application-supplied compute duration in milliseconds. Telemetry only unless `--ms-to-microusd <RATE>` is configured.
4. `AUTO_COST`: On `CACHE.LEASE.COMMIT`, when no explicit cost input resolves a value, server measures `fill_duration = commit_time.saturating_duration_since(lease.acquired_at)`. Label strictly as observed fill latency (includes scheduling and network delays, not pure compute time). Telemetry only unless `--ms-to-microusd <RATE>` is configured.

Deterministic cost resolution precedence on `SET` / `CACHE.LEASE.COMMIT`:
1. Explicit `COST_MICROUSD` (highest priority; overrides class).
2. Explicit `CLASS <name>` (fails with `-ERR` if class does not exist).
3. `COST_MS` multiplied by `--ms-to-microusd` (using saturating arithmetic) if rate is configured.
4. `AUTO_COST` fill duration (on `CACHE.LEASE.COMMIT`) multiplied by `--ms-to-microusd` if rate is configured.
5. `0 micro_usd` if none of the above resolves a cost.

--------------------------------------------------------------------------------
8. COST CLASSES
--------------------------------------------------------------------------------
Implement named cost classes (e.g., `llm:sonnet`, `llm:haiku`, `sql:heavy`, `sql:lookup`, `image:transform`).

Rules:
- Each class stores a name and a default `micro_usd: u64` cost.
- Cost class updates use **snapshot semantics**: when a key is written via `SET` or `CACHE.LEASE.COMMIT`, the resolved `micro_usd` cost is snapshotted onto the cached entry (along with the class name for reporting/inspection).
- Updating a class cost via `COST.CLASS.SET` affects only subsequent inserts/commits and does NOT retroactively mutate existing cached entries or their `BTreeSet` GDSF priorities.
- Document this snapshot behavior in `docs/COST_MODEL.md` and `docs/DESIGN_DECISIONS.md`.

--------------------------------------------------------------------------------
9. NATIVE SINGLE-FLIGHT LEASES
--------------------------------------------------------------------------------
Implement server-side leases inside the shared atomicity boundary (never as a client library).

```rust
pub struct LeaseCoordinator {
    next_token: u64,
    inflight: HashMap<Bytes, ActiveLease>,
}

pub struct ActiveLease {
    pub token: u64,
    pub acquired_at: Instant,
    pub expires_at: Instant,
    pub coalesced_waits: u64,
}
```

Token generation:
- Use a single globally increasing `u64` counter (NO unbounded per-key generation tombstones).
- Seed at startup from Unix epoch milliseconds using checked arithmetic: `unix_ms.checked_shl(20)` (fail startup or fail closed if overflow would occur).
- Increment using `checked_add(1)`. Never permit wraparound; on exhaustion, fail closed and reject new lease acquisitions.

Exact semantics:
1. `CACHE.LEASE.ACQUIRE key [timeout_ms]`:
   - Sweep expired lease for `key` opportunistically first.
   - If `key` exists (and is not expired): return `["HIT", value]` (and record cache hit for production + shadow).
   - If `key` is missing and no active lease exists: allocate token, insert `ActiveLease` (using `timeout_ms` or `--default-lease-timeout-ms`), record pending miss attribution (prod miss + shadow hit/miss), and return `["LEASE", token, expires_ms]`.
   - If `key` is missing and a valid lease already exists: increment `active_lease.coalesced_waits` (saturating), and return `["WAIT", retry_ms]`. (Do NOT count as a second production miss or shadow miss.)

2. `CACHE.LEASE.COMMIT key token val [EX sec | PX ms] [CLASS name] [COST_MICROUSD n | COST_MS n]`:
   - Reject with `-ERR` unless `key` has an active, unexpired lease whose `token` exactly matches.
   - Validate entry size against `max_bytes` before consuming the lease/evicting existing entries (and validate `CLASS` / TTL flags before mutating state).
   - On success: remove active lease, record `AUTO_COST` observed fill latency (`commit_time - acquired_at`), store `val` with resolved cost and TTL, attribute the fill cost to production and/or shadow per Section 11, and add `coalesced_waits.saturating_mul(committed_cost_micro_usd)` to `stampede_avoided_micro_usd`.

3. `CACHE.LEASE.RELEASE key token`:
   - Reject with `-ERR` unless `key` has an active lease with matching `token`.
   - On success: remove active lease (and clear pending miss record) and return `+OK`.

4. `CACHE.LEASE.STATUS key`:
   - Opportunistically sweep if expired.
   - Return `["NONE"]` or `["ACTIVE", expires_ms, coalesced_waits]`.
   - Do NOT leak the fencing `token` in `STATUS`.

Invalidation rules:
- `DEL key`: remove cached value from production AND Shadow LRU, remove active lease for `key` (even if `key` was not currently cached), clear any pending miss record. Subsequent `COMMIT` with the invalidated token MUST be rejected.
- Direct `SET key ...`: validate size and flags first; on valid overwrite/insert, invalidate any active lease for `key` so an in-flight lease holder cannot overwrite the newer `SET`.
- `EXPIRE key seconds` where `seconds <= 0`: treat as immediate delete (production + Shadow LRU) and active lease invalidation.
- `FLUSHDB`: atomically clear production cache, Shadow LRU, all active leases, and all pending miss records.
- TTL expiration: remove expired entry only; MUST NOT invalidate unrelated active leases.
- Memory eviction: evict victim entry only; MUST NOT invalidate unrelated active leases.
- Periodic sweeping: periodically prune expired leases and expired pending miss records so memory cannot grow unbounded.

--------------------------------------------------------------------------------
10. RESP2 PROTOCOL & EXACT COMMAND SPECIFICATIONS
--------------------------------------------------------------------------------
Implement streaming RESP2 parsing and encoding handling:
- Fragmented TCP reads (never assume 1 packet = 1 command).
- Pipelined / multiple commands per connection.
- Arrays, bulk strings, simple strings, integers, null bulk strings (`$-1\r\n`), errors.
- Invalid lengths, malformed input, partial reads, and clean connection closure.

Standard commands (case-insensitive command names):
- `PING [message]` -> `+PONG` or bulk string `message`
- `GET key` -> bulk string value or null (`$-1\r\n`)
- `SET key val [EX sec | PX ms] [CLASS name] [COST_MICROUSD n | COST_MS n]` -> `+OK` or `-ERR ...` (reject zero/negative TTL and unknown class)
- `DEL key [key ...]` -> integer count of deleted keys from production cache (still invalidates leases for all named keys, even if absent)
- `EXISTS key [key ...]` -> integer count of existing non-expired keys
- `EXPIRE key seconds` -> if `seconds <= 0`, delete from production + Shadow LRU and invalidate any active lease, returning integer `1` if the key existed in production cache and `0` otherwise; if `seconds > 0`, set timeout and return `1` if key exists (non-expired), else `0`
- `TTL key` -> integer remaining seconds, `-1` if no TTL, `-2` if missing/expired
- `FLUSHDB` -> `+OK`
- `INFO` -> bulk string with basic server/memory/policy summary (including `EZÃ`)

EZÃ custom extensions (document clearly as non-standard Redis extensions):
- `COST.CLASS.SET name micro_usd` -> `+OK`
- `COST.CLASS.GET name` -> bulk string JSON (`{"name":"...","micro_usd":...}`) or null if not found
- `COST.CLASS.LIST` -> bulk string JSON array of all classes
- `CACHE.LEASE.ACQUIRE key [timeout_ms]` -> RESP2 array:
  - `["HIT", <bulk val>]`
  - `["LEASE", <integer token>, <integer expires_ms>]`
  - `["WAIT", <integer retry_ms>]`
- `CACHE.LEASE.COMMIT key token val [EX sec | PX ms] [CLASS name] [COST_MICROUSD n | COST_MS n]` -> `+OK` or `-ERR ...`
- `CACHE.LEASE.RELEASE key token` -> `+OK` or `-ERR ...`
- `CACHE.LEASE.STATUS key` -> RESP2 array: `["NONE"]` or `["ACTIVE", <integer expires_ms>, <integer coalesced_waits>]`
- `COST.STATS` -> bulk string containing JSON (Section 13)
- `COST.STATS RESET` -> `+OK` (resets counters/stats ONLY; preserves cached entries, cost classes, and active leases)
- `COST.STATS CLASSES` -> bulk string containing JSON array of class definitions and usage stats
- `COST.STATS TOPKEYS [limit]` -> bulk string containing JSON array (default `limit = 10`, sorted by per-entry `cost_micro_usd` descending)

--------------------------------------------------------------------------------
11. SHADOW LRU SIMULATOR
--------------------------------------------------------------------------------
Shadow LRU is a first-class, strictly observational subsystem:
- Stores metadata ONLY (key, accounted size via `entry_size()`, LRU position, expiration timestamp). Never stores value bytes.
- Enforces the exact same logical `max_bytes`, `max_entries`, and admission rules as Production.
- Never influences Production eviction or admission decisions.
- Report `shadow_metadata_bytes` separately (explicitly outside the simulated cache capacity).

Track bounded pending-miss attribution entries (swept with expired leases) when a `GET` or `CACHE.LEASE.ACQUIRE` misses, storing `(prod_hit: bool, shadow_hit: bool)`.

Exact attribution rules:
1. Production HIT / Shadow MISS:
   - Production entry is present; immediately charge its known `cost_micro_usd` to `shadow_lru_cost_micro_usd` and increment `shadow_lru_misses`.
2. Production MISS / Shadow HIT:
   - Refresh Shadow LRU recency. Record pending miss `(false, true)`.
   - When the fill arrives via `CACHE.LEASE.COMMIT` (or subsequent `SET`), charge `committed_cost_micro_usd` to `production_cost_micro_usd` only.
3. Both MISS:
   - Record pending miss `(false, false)`.
   - When the fill arrives via `CACHE.LEASE.COMMIT` (or subsequent `SET`), charge `committed_cost_micro_usd` to BOTH `production_cost_micro_usd` and `shadow_lru_cost_micro_usd`.
4. Do NOT guess or invent recomputation costs on a `GET` miss; attribute costs only from known cached entries or successful fills.

Mutations on Shadow LRU:
- `DEL key`: remove `key` from Shadow LRU (if present) and remove any pending miss record.
- `FLUSHDB`: clear Shadow LRU and pending miss records.
- Direct `SET key val ...` with NO prior pending miss: insert/update Shadow LRU metadata (enforcing the same capacity/admission rules) without inflating hit/miss counters or falsely charging a miss.
- Direct `SET key val ...` WITH a prior pending miss: resolve that pending miss using rules 2/3 above and clear the pending record.

--------------------------------------------------------------------------------
12. ECONOMIC ACCOUNTING
--------------------------------------------------------------------------------
Maintain separate accounting categories with integer arithmetic:

```rust
pub struct CostStats {
    pub production_hits: u64,
    pub production_misses: u64,
    pub shadow_lru_hits: u64,
    pub shadow_lru_misses: u64,

    pub production_cost_micro_usd: u128,
    pub shadow_lru_cost_micro_usd: u128,

    pub eviction_savings_micro_usd: i128,
    pub stampede_avoided_micro_usd: u128,

    pub coalesced_waits: u64,

    pub production_bytes: usize,
    pub shadow_metadata_bytes: usize,
}
```

Formulas:
- `eviction_savings_micro_usd = (shadow_lru_cost_micro_usd as i128).saturating_sub(production_cost_micro_usd as i128)`
- `stampede_avoided_micro_usd`: incremented strictly on a successful `CACHE.LEASE.COMMIT` by `active_lease.coalesced_waits.saturating_mul(committed_cost_micro_usd)`.
- NEVER add `stampede_avoided_micro_usd` into `eviction_savings_micro_usd`.
- Avoid double-counting coalesced computations.
- Document explicitly that:
  - `coalesced_waits` counts rejected concurrent `CACHE.LEASE.ACQUIRE` calls (not guaranteed unique client identities across retry loops).
  - Counterfactual Shadow LRU savings are estimates, not guaranteed realized cash savings.

--------------------------------------------------------------------------------
13. COST.STATS OUTPUT
--------------------------------------------------------------------------------
`COST.STATS` returns a RESP2 bulk string containing JSON (example shape; use real values from accounting, keep exact `*_micro_usd` integers alongside formatted decimal USD strings so precision is never lost):

```json
{
  "policy": "GDSF",
  "production": {
    "hits": 921400,
    "misses": 78600,
    "hit_ratio": 0.9214,
    "miss_ratio": 0.0786,
    "estimated_cost_micro_usd": 12400000,
    "estimated_cost_usd": "12.400000"
  },
  "shadow_lru": {
    "hits": 842000,
    "misses": 158000,
    "hit_ratio": 0.8420,
    "miss_ratio": 0.1580,
    "estimated_cost_micro_usd": 38700000,
    "estimated_cost_usd": "38.700000"
  },
  "eviction_savings_micro_usd": 26300000,
  "eviction_savings_usd": "26.300000",
  "savings_rate_pct": 67.96,
  "stampede_avoided_micro_usd": 4800000,
  "stampede_avoided_usd": "4.800000",
  "coalesced_waits": 199,
  "memory_bytes": 4294967296,
  "shadow_metadata_bytes": 12582912
}
```

Include `COST.STATS RESET`, `COST.STATS CLASSES`, and `COST.STATS TOPKEYS [limit]` (default `10`, sorted descending by per-entry `cost_micro_usd`). Compute `hit_ratio`, `miss_ratio`, and `savings_rate_pct` solely at presentation time; return `0.0` safely when denominators are `0`.

--------------------------------------------------------------------------------
14. TTL AND MEMORY MANAGEMENT
--------------------------------------------------------------------------------
- Explicit TTL stored as expiration timestamps (`Instant` / epoch ms).
- Lazy expiration on `GET`, `EXISTS`, `TTL`, `EXPIRE`, and `CACHE.LEASE.ACQUIRE`.
- Periodic background expiration cleanup (briefly locking the mutex to sweep expired keys, expired leases, and expired pending miss records).
- Distinct internal event enums for `Eviction` vs `Expiration`.
- Removing expired entries never invalidates unrelated active leases.
- All entry counts, byte counts, and eviction index structures remain strictly consistent across delete, replace, expiration, eviction, and flush.

--------------------------------------------------------------------------------
15. PROMETHEUS METRICS
--------------------------------------------------------------------------------
Serve plain-text Prometheus exposition format (`Content-Type: text/plain; version=0.0.4`) on `GET /metrics` via a lightweight Tokio TCP listener bound to `--metrics-port` (default `9090`). Return `404 Not Found` for other paths.

Prometheus metric names must be ASCII, so use the `eza_` prefix for all metrics:
- `eza_production_hits_total`, `eza_production_misses_total`
- `eza_shadow_lru_hits_total`, `eza_shadow_lru_misses_total`
- `eza_production_cost_micro_usd_total`, `eza_shadow_lru_cost_micro_usd_total`
- `eza_eviction_savings_micro_usd`, `eza_stampede_avoided_micro_usd_total`
- `eza_coalesced_waits_total`
- `eza_evictions_total`, `eza_expirations_total`
- `eza_entries_current`, `eza_memory_bytes_current`, `eza_shadow_metadata_bytes_current`
- `eza_active_leases_current`

--------------------------------------------------------------------------------
16. TESTING REQUIREMENTS
--------------------------------------------------------------------------------
Create thorough tests across all modules:
- Storage (`tests/engine.rs`): insert, lookup, replace, delete, max_entries, max_bytes, oversized rejection preserving existing value, LRU ordering, exact accounted memory.
- GDSF (`tests/gdsf.rs`): expensive-small vs cheap-large, equal-cost deterministic tie-breaking, frequency scaling, `initial_freq=0` vs `initial_freq=1`, overflow saturation, zero-cost entries, aging via `L`.
- Leases (`tests/leases.rs`): acquire, competing acquire (`WAIT` + `coalesced_waits`), expiration, valid commit, wrong token commit, expired commit, release (valid & wrong token), `DEL` invalidation (including absent key), direct `SET` overwrite invalidation, `EXPIRE <= 0` invalidation, `FLUSHDB` invalidation, unrelated TTL/eviction non-invalidation, token monotonicity & exhaustion fail-closed, concurrent acquisition race test, `STATUS` not leaking token.
- Shadow (`tests/shadow.rs`): prod hit / shadow miss, prod miss / shadow hit, both miss, identical byte/entry caps, `DEL`/`FLUSHDB`/direct `SET` behavior, `shadow_metadata_bytes` accuracy, eviction ordering parity vs standalone LRU reference.
- Economics (`tests/economics.rs`): exact integer micro-USD math, no float drift, cost-class resolution & snapshot semantics on update, `--ms-to-microusd` conversion vs telemetry-only mode, `AUTO_COST` fill-latency recording, separate stampede savings, zero double-charging.
- Integration (`tests/resp_integration.rs`): real TCP client tests covering standard RESP2 commands, custom `COST.*` / `CACHE.LEASE.*` commands, fragmented TCP byte-by-byte writes, pipelined multi-command reads, invalid lengths/malformed requests, and `GET /metrics`.

--------------------------------------------------------------------------------
17. BENCHMARKING
--------------------------------------------------------------------------------
Implement reproducible benchmarks (`benches/eviction.rs`, `benches/workloads.rs`) covering:
1. Uniform random.
2. Zipfian.
3. Hot-set.
4. Shifting hot-set.
5. Expensive LLM-style computations.
6. Expensive SQL queries.
7. Large cheap values.
8. Small expensive values.
9. Cold single-access expensive entries.
10. Concurrent stampede workloads.

Compare under identical workloads and memory budgets:
- LRU vs GDSF (`initial_freq = 1`) vs GDSF (`initial_freq = 0`) vs Shadow LRU overhead.

Measure and report ONLY actually executed results (never fabricate numbers):
- Hit/miss ratio, estimated recomputation expenditure, eviction count, memory usage, throughput, latency, Shadow LRU overhead, stampede avoidance.

--------------------------------------------------------------------------------
18. PERFORMANCE & CORRECTNESS PRINCIPLES
--------------------------------------------------------------------------------
1. Financial accounting uses integer micro-USD arithmetic (`u64`/`u128`/`i128`).
2. Eviction priority uses fixed-point `u128` arithmetic without double overhead.
3. No unbounded per-key tombstone metadata or unbounded pending-miss maps.
4. No client-controlled memory-size accounting.
5. No stale lease commits after `DEL`, direct `SET`, `EXPIRE <= 0`, expiry, or `FLUSHDB`.
6. No duplicate financial attribution or mixing stampede savings into eviction savings.
7. No Shadow LRU influence on production behavior.
8. No coupling between RESP framing and eviction algorithms.
9. No blocking I/O or Mutex guards held across `.await`.
10. No unbounded `WAIT` queues (use `WAIT <retry_ms>` responses).
11. No silent integer overflow or token wraparound.
12. No fabricated benchmark or compatibility claims.

--------------------------------------------------------------------------------
19. DOCUMENTATION
--------------------------------------------------------------------------------
Write crisp, accurate docs reflecting the actual implemented code:
- `README.md`: what EZÃ is, why economic caching matters, GDSF + cost classes + leases + fencing + Shadow LRU, clone URL (`git@github.com:shayen71421/eza.git`), install/build/run instructions, `redis-cli` examples, LRU comparison, and explicit disclaimer on estimated counterfactual savings vs realized cash savings.
- `docs/ARCHITECTURE.md`
- `docs/PROTOCOL.md` (exact syntax, reply types, error behavior, non-standard extension notice)
- `docs/COST_MODEL.md` (cost precedence, snapshot semantics, fixed-point GDSF, accounting boundaries)
- `docs/BENCHMARKS.md` (actual executed numbers only + methodology)
- `docs/DESIGN_DECISIONS.md` (single Mutex, no double overhead, no tombstones, `WAIT` vs blocking queues, ASCII crate/metric naming for `ezã`/`eza`, deferred v2 items)

--------------------------------------------------------------------------------
20. IMPLEMENTATION WORKFLOW (STRICT PHASE-GATED EXECUTION)
--------------------------------------------------------------------------------
Execute in batches—NEVER rush all 7 phases in a single unreviewed pass:
- Batch A (Phases 1–2):
  - Phase 1 — Foundation: Inspect `~/Coding/ezã/` (preserve `SPEC.md`), configure Git/remote per Section 23, create `.gitignore`, `LICENSE`, `Cargo.toml` (`name = "eza"`), module structure, storage engine, `admission.rs`, `LruPolicy`, `tests/engine.rs`.
  - Phase 2 — Economic Eviction: Eviction trait, `GdsfPolicy`, fixed-point scoring (no double overhead), tie-breaking, cost model, cost classes (snapshot semantics), `tests/gdsf.rs`, `tests/economics.rs` (cost/class portion).
- Batch B (Phases 3–4):
  - Phase 3 — Shadow LRU: Metadata-only simulator, pending-miss attribution, `shadow_metadata_bytes`, replay tests (`tests/shadow.rs`).
  - Phase 4 — Lease Coordination: Global token generation (checked epoch seed), `ActiveLease`, acquire/commit/release/status, invalidation rules, expiry sweeping, concurrency tests (`tests/leases.rs`).
- Batch C (Phase 5):
  - Phase 5 — RESP2 Server: Streaming parser/encoder, dispatcher, standard + custom commands, TCP integration tests (`tests/resp_integration.rs`).
- Batch D (Phases 6–7):
  - Phase 6 — Observability: `COST.STATS*`, Prometheus `/metrics` listener (`eza_*`), structured tracing, complete remaining `tests/economics.rs` and `GET /metrics` tests.
  - Phase 7 — Benchmarks & Documentation: Workloads, executed runs, `README.md` and `docs/*.md`.

Mandatory Phase Gate after EVERY assigned batch:
1. Run `cargo fmt --check` (run `cargo fmt` if needed, then re-verify).
2. Run `cargo clippy --all-targets`.
3. Run `cargo test` for all tests written so far.
4. Fix all failures and warnings before stopping.
5. Commit and push to `origin main` per Section 23 (only AFTER checks pass).
6. Print a concise report of files created/changed, exact test output summary, git commit/push status, and any open notes.
7. STOP and wait for explicit approval before starting the next batch.

--------------------------------------------------------------------------------
21. EXECUTION RULES
--------------------------------------------------------------------------------
- Do not merely explain what you would implement—actually inspect, create, and edit files inside `~/Coding/ezã/`.
- Preserve `SPEC.md` and any existing working code; inspect files before overwriting.
- Do not stop early inside an assigned phase, and do not leave core logic as TODOs or mocks.
- Do not start phases outside the assigned batch for the current turn.
- Do not fabricate test, benchmark, or git push results.
- Do not introduce excluded v2 features or claim Redis compatibility beyond commands implemented and tested.
- If a minor detail is ambiguous, choose the simplest safe design consistent with this specification and record it in `docs/DESIGN_DECISIONS.md`.

--------------------------------------------------------------------------------
22. FINAL ACCEPTANCE CRITERIA (CHECKED AT END OF PHASE 7)
--------------------------------------------------------------------------------
EZÃ v1 is complete when:
- Release build compiles cleanly inside `~/Coding/ezã/` (`cargo build --release`).
- RESP2 clients (including `redis-cli`) can connect and run implemented commands.
- `max_bytes` and `max_entries` are enforced accurately without double-counting `ENTRY_OVERHEAD`.
- GDSF works with integer `micro_usd`, cost-class snapshots, and deterministic tie-breaking.
- Leases coalesce concurrent misses, reject stale/wrong/expired tokens, and invalidate properly on `DEL`, direct `SET`, `EXPIRE <= 0`, and `FLUSHDB`.
- Shadow LRU runs independently under identical logical bounds and reports accurate attribution + `shadow_metadata_bytes`.
- Eviction savings and stampede-avoidance savings are reported separately.
- `COST.STATS`, `RESET`, `CLASSES`, `TOPKEYS`, and `GET /metrics` return accurate live data.
- All unit, integration, and concurrency tests pass.
- Benchmarks execute reproducibly and docs report only real measured results.
- Working tree is clean and committed/pushed (or push blockers reported clearly) on `main` at `git@github.com:shayen71421/eza.git`.

At completion of Phase 7, provide:
1. Final project structure.
2. Implemented features.
3. Exact test output summary.
4. Executed benchmark results.
5. Known limitations.
6. Exact local build, run, and git status/push details.

--------------------------------------------------------------------------------
23. GIT & GITHUB REPOSITORY WORKFLOW
--------------------------------------------------------------------------------
Repository target:
- Local folder: `~/Coding/ezã/`
- Remote URL: `git@github.com:shayen71421/eza.git`
- Default branch: `main`

Initial setup (Batch A, safe if re-run):
1. Check if `.git` already exists; if not, run `git init`.
2. Ensure `.gitignore` exists BEFORE staging files (ignore `/target`, `*.swp`, `.DS_Store`, temporary bench output if huge; keep `SPEC.md` and `Cargo.lock` tracked).
3. Inspect existing remotes with `git remote -v`:
   - If `origin` does not exist, run:
     `git remote add origin git@github.com:shayen71421/eza.git`
   - If `origin` already exists with a different URL, update it with `git remote set-url origin git@github.com:shayen71421/eza.git` (report what it was before changing).
4. Set default branch:
   `git branch -M main`

At each phase gate (only AFTER `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test` succeed):
1. Check `git status` and ensure no build artifacts (`target/`), secrets, or unrelated files are staged.
2. Stage and commit with a clear message matching the completed batch (e.g., `git commit -m "feat: implement phases 1-2 storage engine, LRU, GDSF, and cost classes"`).
3. Push using:
   - First push: `git push -u origin main`
   - Subsequent pushes: `git push origin main`
4. Safety rules:
   - NEVER use `git push --force` or `--no-verify`.
   - NEVER commit failing code.
   - If `git push` fails (e.g., SSH key/auth unavailable or remote already has commits), do NOT fake success or rewrite remote history—stop, report the exact error output, and give the user the exact command to run locally.

--------------------------------------------------------------------------------
CURRENT EXECUTION ASSIGNMENT
--------------------------------------------------------------------------------
(When saving this file as SPEC.md, delete or override this block on later runs.)

Implement Phases 1 and 2 ONLY inside `~/Coding/ezã/` (preserve existing `SPEC.md`).
Inspect the folder first, set up Git/remote/branch (`origin` = `git@github.com:shayen71421/eza.git`, branch `main`), create `.gitignore`, `LICENSE`, `Cargo.toml` (`name = "eza"`), and module layout, complete the storage engine, admission, LRU, GDSF (no double overhead), cost model, cost classes (snapshot semantics), and Phase 1–2 tests.
Verify `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test`, then commit and push to `origin main` per Section 23, STOP, and report completed files, exact test results, git status/push outcome, and any design choices made—before starting Phase 3.
