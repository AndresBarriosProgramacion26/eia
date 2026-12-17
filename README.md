# EZÃ

EZÃ is an in-memory RESP2 cache server that ranks entries by the estimated money needed to recompute them. Its GDSF policy combines access frequency, integer micro-USD recomputation cost, and accounted entry size. LRU is available for comparison. Named cost classes provide write-time cost snapshots. Native leases coordinate concurrent fills with globally increasing fencing tokens, while a metadata-only Shadow LRU estimates how a conventional LRU cache would have performed under the same logical limits.

On the executed 400-operation expensive LLM trace, LRU had 93 hits and 1,813,550 micro-USD of estimated recomputation; GDSF (`initial_freq=1`) had 88 hits and 415,200 micro-USD. This illustrates why hit ratio alone can misstate the value of a cache. See [benchmarks](docs/BENCHMARKS.md) for the full workload-specific results and methodology.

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
