# Contributing to EIA

Use Rust stable with edition 2024 support. From the repository root:

```sh
cargo build
cargo test
```

Before opening a PR, run:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

For server or CLI changes, also run `cargo build --release`. Add focused integration tests under `tests/` for observable behavior. Reproduce policy or engine benchmarks with `cargo bench --bench workloads`, `cargo bench --bench workloads -- --large`, `cargo bench --bench workloads -- --realistic`, and `cargo bench --bench eviction -- --noplot`. Record actual outputs, including unfavorable results, in `docs/BENCHMARKS.md`.

Preserve these invariants:

- Financial accounting uses integer micro-USD (`u64`, `u128`, or signed `i128` for savings). Floating point is for presentation ratios only.
- GDSF uses fixed-point priority and the already accounted entry size. `ENTRY_OVERHEAD` is added exactly once.
- Shared state has one `Arc<std::sync::Mutex<ServerState<_>>>` boundary. Never hold its guard across `.await`.
- Eviction savings and stampede-avoidance savings remain separate.
- Benchmark claims require reproduced runs; report negative results and runtime overhead.
- `SPEC.md` is the immutable original v1 specification record.

Open an issue or discussion before a large v2 proposal such as auth/TLS, persistence or WAL, replication, Lua, ML eviction, or a heavy HTTP framework. Use clear commit messages. PR descriptions should say what changed, which checks ran, and any benchmark impact when engine or policy code changes.
