# EIA

**The cache that optimizes your bill, not your hit rate.**

EIA is a RESP2-compatible in-memory cache implementing the [documented command subset](docs/PROTOCOL.md). It combines four primitives inside one server:

EIA does not claim to invent economic caching, GDSF, single-flight, or shadow caching. Its contribution is bringing cost-aware eviction, server-side leases with fencing tokens, Shadow LRU counterfactual savings, and Prometheus observability into one Rust RESP2 server.

- **Cost-aware GDSF eviction** ranks entries by integer micro-USD recomputation cost, accounted size, and access frequency. Named cost classes use write-time snapshots.
- **Native single-flight leases** (`CACHE.LEASE.*`) use globally increasing fencing tokens. `DEL`, direct `SET`, `EXPIRE <= 0`, and `FLUSHDB` invalidate active leases.
- **Metadata-only Shadow LRU** simulates conventional LRU under the same logical capacity limits. Its counterfactual eviction savings are separate from stampede avoidance.
- **Built-in observability** exposes `COST.STATS*` JSON replies and Prometheus metrics at `/metrics` with the `eia_` prefix.

## Why hit rate can mislead

These are **synthetic, deterministic 20,000-operation traces** with a 16-entry cache. Elapsed times come from one run; the generator, full 400-operation results, and Criterion timings are in [BENCHMARKS.md](docs/BENCHMARKS.md).

| Workload | Policy | Hit rate | Est. recomputation cost | Evictions | Shadow metadata | Elapsed |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| Expensive LLM | LRU | 24.85% | $95.606600 (`95,606,600` µUSD) | 15,015 | 0 B | 9.94 ms |
| Expensive LLM | GDSF (`initial_freq=0`) | 25.05% | $26.523650 (`26,523,650` µUSD) | 14,973 | 0 B | 5.61 ms |
| Expensive LLM | **GDSF (`initial_freq=1`)** | **25.09%** | **$1.148750 (`1,148,750` µUSD)** | 14,967 | 0 B | 8.24 ms |
| Expensive LLM | GDSF (`f1`) + Shadow/accounting | 25.09% | $1.148750 (`1,148,750` µUSD) | 14,967 | 1,120 B | 10.95 ms |
| Shifting hot-set | **LRU** | **83.80%** | **$0.323900 (`323,900` µUSD)** | 3,223 | 0 B | 3.47 ms |
| Shifting hot-set | GDSF (`initial_freq=1`) | 81.74% | $0.365200 (`365,200` µUSD) | 3,636 | 0 B | 3.60 ms |
| Shifting hot-set | GDSF (`initial_freq=0`) | 80.13% | $0.397400 (`397,400` µUSD) | 3,958 | 0 B | 3.43 ms |
| Shifting hot-set | GDSF (`f1`) + Shadow/accounting | 81.74% | $0.365200 (`365,200` µUSD) | 3,636 | 1,120 B | 7.20 ms |

On the mixed-cost LLM trace, GDSF-f1 has a 0.24 percentage-point higher hit rate than LRU and **98.8% lower estimated recomputation cost** (83.2×). GDSF-f0 costs 23.1× more than f1: an expensive new entry starts with no cost-weighted priority until it is accessed again. On the uniform-cost shifting hot-set, GDSF-f1 costs 12.8% more than LRU and has a 2.06 percentage-point lower hit rate as formerly hot keys retain frequency.

Shadow savings are **estimated counterfactuals, not realized cash savings**. `coalesced_waits` counts `WAIT` replies to competing `CACHE.LEASE.ACQUIRE` calls, including retries by the same client, rather than unique client identities. The `+ Shadow/accounting` timings include the full server-state path; they do not isolate Shadow LRU CPU cost.

## Build and run

Rust stable with edition 2024 support is required.

```sh
git clone git@github.com:shayen71421/eia.git
cd eia
cargo build --release
cargo test
cargo run --release -- --host 127.0.0.1 --port 6379 --metrics-port 9090 \
  --max-entries 100000 --max-bytes 67108864 --eviction-policy gdsf --initial-freq 1
```

The default policy is GDSF with `--initial-freq 1`. Use `--eviction-policy lru` for a recency baseline or `--initial-freq 0` to compare admission behavior. `--ms-to-microusd RATE` converts supplied or observed milliseconds into micro-USD; without it, durations are telemetry only. `cargo run -- --help` lists all flags. Structured logs honor `RUST_LOG`. The Prometheus listener uses port 9090 by default.

## Try the commands

With the server running, use a RESP2 client such as `redis-cli`:

```sh
redis-cli PING
redis-cli COST.CLASS.SET sql:heavy 2500
redis-cli SET report payload CLASS sql:heavy EX 60
redis-cli GET report
redis-cli COST.STATS
redis-cli COST.STATS TOPKEYS 5
curl http://127.0.0.1:9090/metrics
```

For a missing key, run `redis-cli --raw CACHE.LEASE.ACQUIRE missing-key`. A `LEASE` reply contains the fencing token and timeout in milliseconds. Commit with **the token returned by your own acquisition**:

```sh
redis-cli CACHE.LEASE.COMMIT missing-key TOKEN_FROM_ACQUIRE result COST_MICROUSD 800
```

Replace `TOKEN_FROM_ACQUIRE` with that integer before running the command. A competing acquisition returns `WAIT` with a retry interval. Invalid, expired, or invalidated tokens cannot commit. See the [protocol reference](docs/PROTOCOL.md) for exact syntax and replies; EIA does not implement the full Redis command set.

## Further reading

[Architecture](docs/ARCHITECTURE.md) · [Cost model](docs/COST_MODEL.md) · [Benchmarks](docs/BENCHMARKS.md) · [Design decisions](docs/DESIGN_DECISIONS.md) · [Specification](SPEC.md)

## Prior art

- **GDSF** is the established cost, size, and frequency-aware eviction family; EIA implements a fixed-point version.
- [Go singleflight](https://pkg.go.dev/golang.org/x/sync/singleflight) suppresses duplicate calls, while [Facebook Memcache leases](https://www.usenix.org/system/files/conference/nsdi13/nsdi13-final170_update.pdf) address stampedes and stale writes with lease tokens.
- [Google Research's linear elastic caching for Spanner](https://research.google/blog/optimizing-cloud-economics-with-linear-elastic-caching/) evaluates against GDSF as a baseline while optimizing cache economics.
- [Redis LangCache](https://redis.io/docs/latest/operate/rc/langcache/) is managed semantic caching aimed in part at LLM API expenditure; EIA is an exact-key cache.
- [LeCaR (HotStorage '18)](https://www.usenix.org/system/files/conference/hotstorage18/hotstorage18-paper-vietri.pdf) adapts between LRU and LFU using regret and history tracking.

## Known limitations

EIA implements a RESP2 command subset, so it is not a drop-in full Redis replacement. It has no authentication or TLS yet. Costs generally require manual assignment; `AUTO_COST` records observed fill latency and converts it to micro-USD only when `--ms-to-microusd` is supplied, so the result is a latency proxy rather than a provider bill. The in-memory v1 design uses one Mutex for state. Its `ENTRY_OVERHEAD` estimate represents logical accounting, not allocator RSS.

The project was renamed from EZÃ/eza to EIA/eia because `eza` already names a widely used `ls` replacement. [SPEC.md](SPEC.md) is retained unchanged as the original v1 specification artifact.
