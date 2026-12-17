# EZÃ

EZÃ is an in-memory RESP2 cache server that ranks entries by the estimated money needed to recompute them. Its GDSF policy combines access frequency, integer micro-USD recomputation cost, and accounted entry size. LRU is available for comparison. Named cost classes provide write-time cost snapshots. Native leases coordinate concurrent fills with globally increasing fencing tokens, while a metadata-only Shadow LRU estimates how a conventional LRU cache would have performed under the same logical limits.

The original small deterministic 400-operation expensive LLM trace measured 93 hits and 1,813,550 micro-USD estimated recomputation for LRU, versus 88 hits and 415,200 micro-USD for GDSF-f1. The larger 20,000-operation run below uses the same memory budget and shows both the LLM and shifting hot-set cases. Timings are from one executed run and vary with system load.

| Workload | Policy | Hits | Misses | Hit rate | Est. cost (micro-USD) | Evictions | Shadow metadata B | Elapsed ns |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| expensive_llm | LRU | 4969 | 15031 | 0.2485 | 95606600 | 15015 | 0 | 9943298 |
| expensive_llm | GDSF-f1 | 5017 | 14983 | 0.2509 | 1148750 | 14967 | 0 | 8236977 |
| expensive_llm | GDSF-f0 | 5011 | 14989 | 0.2505 | 26523650 | 14973 | 0 | 5611402 |
| expensive_llm | GDSF-f1+Shadow | 5017 | 14983 | 0.2509 | 1148750 | 14967 | 1120 | 10947359 |
| shifting_hot_set | LRU | 16761 | 3239 | 0.8380 | 323900 | 3223 | 0 | 3473029 |
| shifting_hot_set | GDSF-f1 | 16348 | 3652 | 0.8174 | 365200 | 3636 | 0 | 3597866 |
| shifting_hot_set | GDSF-f0 | 16026 | 3974 | 0.8013 | 397400 | 3958 | 0 | 3427485 |
| shifting_hot_set | GDSF-f1+Shadow | 16348 | 3652 | 0.8174 | 365200 | 3636 | 1120 | 7198904 |

The LLM trace rewards cost-aware retention; the shifting hot-set favors LRU here. The full Shadow variant includes accounting work, so its timing difference is not an isolated simulator cost. See [benchmarks](docs/BENCHMARKS.md) for the 400-operation results, throughput and latency, methodology, and all ten workloads.

## Build and run

```sh
git clone git@github.com:shayen71421/eza.git
cd eza
cargo build --release
cargo test
cargo run --release -- --host 127.0.0.1 --port 6379 --metrics-port 9090 \
  --max-entries 100000 --max-bytes 67108864 --eviction-policy gdsf --initial-freq 1
```

`cargo run -- --help` lists all flags, including `--ms-to-microusd`, `--default-lease-timeout-ms`, and `--wait-retry-ms`. Structured logs honor `RUST_LOG`. The metrics listener serves `GET /metrics` on port 9090 by default.

## Examples

```sh
redis-cli PING
redis-cli COST.CLASS.SET sql:heavy 2500
redis-cli SET report payload CLASS sql:heavy EX 60
redis-cli GET report
redis-cli COST.STATS
redis-cli COST.STATS TOPKEYS 5
redis-cli CACHE.LEASE.ACQUIRE missing-key
# A LEASE reply gives a token. Use that token for the matching commit:
redis-cli CACHE.LEASE.COMMIT missing-key 123456789 result COST_MICROUSD 800
curl http://127.0.0.1:9090/metrics
```

The token above is illustrative; use the token returned by your own `CACHE.LEASE.ACQUIRE`. A competing acquisition returns `WAIT` with a retry interval. The server rejects stale tokens after deletion, direct writes, immediate expiration, or flush. EZÃ implements the commands in [the protocol reference](docs/PROTOCOL.md), not the full Redis command set.

`COST.STATS` reports estimated counterfactual savings against Shadow LRU, **not guaranteed realized cash savings**. `coalesced_waits` counts rejected concurrent `CACHE.LEASE.ACQUIRE` calls, including repeated retries by the same client; it does not count unique client identities. Stampede avoidance is reported separately from eviction savings.

More detail: [architecture](docs/ARCHITECTURE.md), [cost model](docs/COST_MODEL.md), [benchmarks](docs/BENCHMARKS.md), and [design decisions](docs/DESIGN_DECISIONS.md). The original [specification](SPEC.md) remains tracked.
