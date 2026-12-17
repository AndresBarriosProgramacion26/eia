# EIA benchmarks

These are executed measurements from 2026-12-17 (UTC) on Linux 7.2.15+kali-amd64, x86_64, 12th Gen Intel Core i3-1215U (8 logical CPUs), 7.5 GiB RAM, `rustc 1.100.1`. Timings vary with system load.

## Reproduce

From the repository root:

```sh
cargo bench --bench workloads
cargo bench --bench workloads -- --large
cargo bench --bench eviction -- --noplot
```

`benches/support/mod.rs` generates deterministic traces using a fixed xorshift seed. The original non-stampede run replays 400 operations with `max_entries=16` and `max_bytes=4096`. Uniform draws 64 keys; Zipfian samples integer harmonic rank weights; hot-set puts 80% of accesses in 8 keys; shifting hot-set moves those 8 keys halfway through. LLM and SQL workloads assign high recomputation costs to selected keys. Large cheap values are 512 bytes; small expensive values are 8 bytes. Cold single-access uses 400 unique keys. Stampede runs 20 rounds of 8 simultaneous acquisitions for economic metrics, and one round of 4 for Criterion. Each successful stampede fill costs 1,000 micro-USD.

LRU, GDSF with initial frequency 1, and GDSF with initial frequency 0 use the same direct cache API and limits. `GDSF-f1+Shadow` uses the full `ServerState`, including Shadow LRU and economic accounting. The timing difference therefore includes all extra state work, and is not an isolated Shadow LRU allocation cost. For stampede, baseline variants use the same cache and lease coordinator under one mutex, while the Shadow variant uses the full state. `shadow_metadata_bytes` is the separate estimate outside the simulated cache limit.

The economic run counts estimated recomputation cost only on cache misses or completed fills. It does not measure actual billed expenditure. Its `elapsed_ns`, throughput, and latency are one executed run; the trace and counts are reproducible, while timings vary. In the stampede rows, `ops` counts acquisition attempts and `misses` counts lease grants; WAIT replies are not second misses.

## Original 400-operation deterministic economic run


The original expensive LLM result is a **small, deterministic 400-operation trace**. It is useful for checking policy behavior quickly, but it can be sensitive to initial cache filling and a short sequence of key choices. The separate 20,000-operation run below uses the same generator, costs, and memory budget to show whether the policy pattern persists over a longer trace. It is still one deterministic workload, not a claim about production traffic or statistical confidence.

**Initial frequency audit.** `GDSF-f1` gives a new item its cost-weighted priority immediately. `GDSF-f0` starts it at the inflation value `L`; an expensive item must receive a hit before its high cost raises its priority. That explains why f0 can have a similar or even higher hit rate yet incur much higher estimated cost on the LLM traces. On `cold_single_access`, every key appears once: LRU, f1, and f0 each record 0 hits, 400 misses, and 4,000,000 micro-USD. Their insertion priorities can change which unused key is evicted, but cannot avoid a recomputation in this trace. The small timing differences there are measured runtime variation, not an economic win for either frequency setting.

| Workload | Variant | Ops | Hits | Misses | Hit ratio | Est. cost (micro-USD) | Evictions | Memory B | Shadow metadata B | Stampede avoided (micro-USD) | Elapsed ns | Ops/s | µs/op |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| uniform_random | LRU | 400 | 93 | 307 | 0.2325 | 30700 | 291 | 1630 | 0 | 0 | 195188 | 2049306.3 | 0.488 |
| uniform_random | GDSF-f1 | 400 | 89 | 311 | 0.2225 | 31100 | 295 | 1630 | 0 | 0 | 177978 | 2247468.8 | 0.445 |
| uniform_random | GDSF-f0 | 400 | 97 | 303 | 0.2425 | 30300 | 287 | 1632 | 0 | 0 | 166034 | 2409145.1 | 0.415 |
| uniform_random | GDSF-f1+Shadow | 400 | 89 | 311 | 0.2225 | 31100 | 295 | 1630 | 1118 | 0 | 343487 | 1164527.3 | 0.859 |
| zipfian | LRU | 400 | 220 | 180 | 0.5500 | 18000 | 164 | 1626 | 0 | 0 | 135494 | 2952160.2 | 0.339 |
| zipfian | GDSF-f1 | 400 | 242 | 158 | 0.6050 | 15800 | 142 | 1623 | 0 | 0 | 137205 | 2915345.7 | 0.343 |
| zipfian | GDSF-f0 | 400 | 245 | 155 | 0.6125 | 15500 | 139 | 1623 | 0 | 0 | 132398 | 3021193.7 | 0.331 |
| zipfian | GDSF-f1+Shadow | 400 | 242 | 158 | 0.6050 | 15800 | 142 | 1623 | 1116 | 0 | 275852 | 1450052.9 | 0.690 |
| hot_set | LRU | 400 | 321 | 79 | 0.8025 | 7900 | 63 | 1624 | 0 | 0 | 112248 | 3563537.9 | 0.281 |
| hot_set | GDSF-f1 | 400 | 324 | 76 | 0.8100 | 7600 | 60 | 1624 | 0 | 0 | 115248 | 3470776.1 | 0.288 |
| hot_set | GDSF-f0 | 400 | 323 | 77 | 0.8075 | 7700 | 61 | 1624 | 0 | 0 | 123239 | 3245725.8 | 0.308 |
| hot_set | GDSF-f1+Shadow | 400 | 324 | 76 | 0.8100 | 7600 | 60 | 1624 | 1114 | 0 | 245712 | 1627922.1 | 0.614 |
| shifting_hot_set | LRU | 400 | 323 | 77 | 0.8075 | 7700 | 61 | 1630 | 0 | 0 | 109772 | 3643916.5 | 0.274 |
| shifting_hot_set | GDSF-f1 | 400 | 310 | 90 | 0.7750 | 9000 | 74 | 1627 | 0 | 0 | 169283 | 2362907.1 | 0.423 |
| shifting_hot_set | GDSF-f0 | 400 | 306 | 94 | 0.7650 | 9400 | 78 | 1624 | 0 | 0 | 83864 | 4769627.0 | 0.210 |
| shifting_hot_set | GDSF-f1+Shadow | 400 | 310 | 90 | 0.7750 | 9000 | 74 | 1627 | 1118 | 0 | 159334 | 2510449.7 | 0.398 |
| expensive_llm | LRU | 400 | 93 | 307 | 0.2325 | 1813550 | 291 | 1630 | 0 | 0 | 107473 | 3721865.0 | 0.269 |
| expensive_llm | GDSF-f1 | 400 | 88 | 312 | 0.2200 | 415200 | 296 | 1624 | 0 | 0 | 112447 | 3557231.4 | 0.281 |
| expensive_llm | GDSF-f0 | 400 | 97 | 303 | 0.2425 | 2163000 | 287 | 1632 | 0 | 0 | 103262 | 3873641.8 | 0.258 |
| expensive_llm | GDSF-f1+Shadow | 400 | 88 | 312 | 0.2200 | 415200 | 296 | 1624 | 1119 | 0 | 221318 | 1807354.1 | 0.553 |
| expensive_sql | LRU | 400 | 93 | 307 | 0.2325 | 293420 | 291 | 1630 | 0 | 0 | 105425 | 3794166.5 | 0.264 |
| expensive_sql | GDSF-f1 | 400 | 90 | 310 | 0.2250 | 70040 | 294 | 1629 | 0 | 0 | 110159 | 3631115.0 | 0.275 |
| expensive_sql | GDSF-f0 | 400 | 97 | 303 | 0.2425 | 325260 | 287 | 1632 | 0 | 0 | 104269 | 3836231.3 | 0.261 |
| expensive_sql | GDSF-f1+Shadow | 400 | 90 | 310 | 0.2250 | 70040 | 294 | 1629 | 1118 | 0 | 220987 | 1810061.2 | 0.552 |
| large_cheap | LRU | 400 | 37 | 363 | 0.0925 | 363 | 356 | 4074 | 0 | 0 | 105482 | 3792116.2 | 0.264 |
| large_cheap | GDSF-f1 | 400 | 36 | 364 | 0.0900 | 364 | 357 | 4074 | 0 | 0 | 102896 | 3887420.3 | 0.257 |
| large_cheap | GDSF-f0 | 400 | 33 | 367 | 0.0825 | 367 | 360 | 4073 | 0 | 0 | 102772 | 3892110.7 | 0.257 |
| large_cheap | GDSF-f1+Shadow | 400 | 36 | 364 | 0.0900 | 364 | 357 | 4074 | 490 | 0 | 213155 | 1876568.7 | 0.533 |
| small_expensive | LRU | 400 | 93 | 307 | 0.2325 | 614000 | 291 | 1246 | 0 | 0 | 154496 | 2589063.8 | 0.386 |
| small_expensive | GDSF-f1 | 400 | 89 | 311 | 0.2225 | 622000 | 295 | 1246 | 0 | 0 | 169756 | 2356323.2 | 0.424 |
| small_expensive | GDSF-f0 | 400 | 97 | 303 | 0.2425 | 606000 | 287 | 1248 | 0 | 0 | 303468 | 1318096.1 | 0.759 |
| small_expensive | GDSF-f1+Shadow | 400 | 89 | 311 | 0.2225 | 622000 | 295 | 1246 | 1118 | 0 | 401738 | 995673.8 | 1.004 |
| cold_single_access | LRU | 400 | 0 | 400 | 0.0000 | 4000000 | 384 | 1392 | 0 | 0 | 128878 | 3103710.5 | 0.322 |
| cold_single_access | GDSF-f1 | 400 | 0 | 400 | 0.0000 | 4000000 | 384 | 1392 | 0 | 0 | 129225 | 3095376.3 | 0.323 |
| cold_single_access | GDSF-f0 | 400 | 0 | 400 | 0.0000 | 4000000 | 384 | 1392 | 0 | 0 | 127319 | 3141714.9 | 0.318 |
| cold_single_access | GDSF-f1+Shadow | 400 | 0 | 400 | 0.0000 | 4000000 | 384 | 1392 | 1136 | 0 | 270793 | 1477143.1 | 0.677 |
| concurrent_stampede | LRU | 160 | 0 | 20 | 0.0000 | 20000 | 4 | 1322 | 0 | 140000 | 6593150 | 24267.6 | 41.207 |
| concurrent_stampede | GDSF-f1 | 160 | 0 | 20 | 0.0000 | 20000 | 4 | 1318 | 0 | 140000 | 2785582 | 57438.6 | 17.410 |
| concurrent_stampede | GDSF-f0 | 160 | 0 | 20 | 0.0000 | 20000 | 4 | 1322 | 0 | 140000 | 3231642 | 49510.4 | 20.198 |
| concurrent_stampede | GDSF-f1+Shadow | 160 | 0 | 20 | 0.0000 | 20000 | 4 | 1318 | 1194 | 140000 | 2785676 | 57436.7 | 17.410 |

## Larger 20,000-operation deterministic run

The same `max_entries=16`, `max_bytes=4096`, fixed xorshift seed, and per-key costs apply to every variant. `elapsed_ns`, ops/s, and µs/op are from this one executed run and will vary on rerun.

| Workload | Variant | Ops | Hits | Misses | Hit ratio | Est. cost (micro-USD) | Evictions | Memory B | Shadow metadata B | Stampede avoided (micro-USD) | Elapsed ns | Ops/s | µs/op |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| expensive_llm | LRU | 20000 | 4969 | 15031 | 0.2485 | 95606600 | 15015 | 1631 | 0 | 0 | 9943298 | 2011405.1 | 0.497 |
| expensive_llm | GDSF-f1 | 20000 | 5017 | 14983 | 0.2509 | 1148750 | 14967 | 1624 | 0 | 0 | 8236977 | 2428075.3 | 0.412 |
| expensive_llm | GDSF-f0 | 20000 | 5011 | 14989 | 0.2505 | 26523650 | 14973 | 1624 | 0 | 0 | 5611402 | 3564171.7 | 0.281 |
| expensive_llm | GDSF-f1+Shadow | 20000 | 5017 | 14983 | 0.2509 | 1148750 | 14967 | 1624 | 1120 | 0 | 10947359 | 1826924.6 | 0.547 |
| shifting_hot_set | LRU | 20000 | 16761 | 3239 | 0.8380 | 323900 | 3223 | 1631 | 0 | 0 | 3473029 | 5758662.0 | 0.174 |
| shifting_hot_set | GDSF-f1 | 20000 | 16348 | 3652 | 0.8174 | 365200 | 3636 | 1624 | 0 | 0 | 3597866 | 5558850.7 | 0.180 |
| shifting_hot_set | GDSF-f0 | 20000 | 16026 | 3974 | 0.8013 | 397400 | 3958 | 1624 | 0 | 0 | 3427485 | 5835182.4 | 0.171 |
| shifting_hot_set | GDSF-f1+Shadow | 20000 | 16348 | 3652 | 0.8174 | 365200 | 3636 | 1624 | 1120 | 0 | 7198904 | 2778200.7 | 0.360 |

For the larger LLM trace, GDSF-f1 recorded 5,017 hits and 1,148,750 micro-USD estimated cost, while f0 recorded 5,011 hits and 26,523,650 micro-USD. LRU recorded 4,969 hits and 95,606,600 micro-USD. The longer trace supports the earlier observation that cost-weighted first admission matters for these expensive keys. On the shifting hot-set, LRU recorded 16,761 hits and 323,900 micro-USD; GDSF-f1 recorded 16,348 hits and 365,200 micro-USD; f0 recorded 16,026 hits and 397,400 micro-USD. Frequency and aging can retain formerly hot entries after the hot set moves.

The full GDSF-f1+Shadow state reported 1,120 estimated shadow metadata bytes at the end of both larger runs. Its LLM run took 10,947,359 ns versus 8,236,977 ns for direct GDSF-f1; its shifting hot-set run took 7,198,904 ns versus 3,597,866 ns. This in-process trade-off pays extra CPU time to keep counterfactual LRU and accounting data. It includes `ServerState` dispatch and attribution work as well as Shadow LRU, so these timings do not isolate the simulator's own CPU cost. The Shadow view is observational and does not change Production's hit, miss, or eviction choices.

## Criterion throughput and latency

Criterion 0.5.1 used 10 samples, 50 ms warm-up, and 120 ms measurement time per case. Values below are the middle estimates printed by the executed run. Each non-stampede iteration processes 400 operations; stampede iterations process 4 concurrent acquisition attempts. Throughput units are Criterion's elements per second.

| Workload | Variant | Time per iteration | Throughput |
|---|---|---:|---:|
| uniform_random | LRU | 96.430 µs | 4.1481 Melem/s |
| uniform_random | GDSF-f1 | 96.207 µs | 4.1577 Melem/s |
| uniform_random | GDSF-f0 | 91.094 µs | 4.3910 Melem/s |
| uniform_random | GDSF-f1+Shadow | 218.69 µs | 1.8291 Melem/s |
| zipfian | LRU | 78.394 µs | 5.1024 Melem/s |
| zipfian | GDSF-f1 | 78.540 µs | 5.0929 Melem/s |
| zipfian | GDSF-f0 | 75.514 µs | 5.2970 Melem/s |
| zipfian | GDSF-f1+Shadow | 163.77 µs | 2.4425 Melem/s |
| hot_set | LRU | 66.270 µs | 6.0359 Melem/s |
| hot_set | GDSF-f1 | 66.407 µs | 6.0235 Melem/s |
| hot_set | GDSF-f0 | 65.545 µs | 6.1027 Melem/s |
| hot_set | GDSF-f1+Shadow | 141.18 µs | 2.8332 Melem/s |
| shifting_hot_set | LRU | 67.299 µs | 5.9437 Melem/s |
| shifting_hot_set | GDSF-f1 | 68.874 µs | 5.8077 Melem/s |
| shifting_hot_set | GDSF-f0 | 69.672 µs | 5.7412 Melem/s |
| shifting_hot_set | GDSF-f1+Shadow | 143.29 µs | 2.7916 Melem/s |
| expensive_llm | LRU | 94.438 µs | 4.2356 Melem/s |
| expensive_llm | GDSF-f1 | 101.22 µs | 3.9517 Melem/s |
| expensive_llm | GDSF-f0 | 90.372 µs | 4.4262 Melem/s |
| expensive_llm | GDSF-f1+Shadow | 214.86 µs | 1.8617 Melem/s |
| expensive_sql | LRU | 93.940 µs | 4.2580 Melem/s |
| expensive_sql | GDSF-f1 | 98.688 µs | 4.0532 Melem/s |
| expensive_sql | GDSF-f0 | 97.230 µs | 4.1139 Melem/s |
| expensive_sql | GDSF-f1+Shadow | 213.30 µs | 1.8753 Melem/s |
| large_cheap | LRU | 89.581 µs | 4.4652 Melem/s |
| large_cheap | GDSF-f1 | 88.380 µs | 4.5259 Melem/s |
| large_cheap | GDSF-f0 | 93.617 µs | 4.2727 Melem/s |
| large_cheap | GDSF-f1+Shadow | 209.24 µs | 1.9117 Melem/s |
| small_expensive | LRU | 93.274 µs | 4.2885 Melem/s |
| small_expensive | GDSF-f1 | 104.24 µs | 3.8374 Melem/s |
| small_expensive | GDSF-f0 | 94.998 µs | 4.2106 Melem/s |
| small_expensive | GDSF-f1+Shadow | 216.58 µs | 1.8469 Melem/s |
| cold_single_access | LRU | 100.64 µs | 3.9745 Melem/s |
| cold_single_access | GDSF-f1 | 105.45 µs | 3.7932 Melem/s |
| cold_single_access | GDSF-f0 | 103.23 µs | 3.8750 Melem/s |
| cold_single_access | GDSF-f1+Shadow | 238.37 µs | 1.6781 Melem/s |
| concurrent_stampede | LRU | 83.986 µs | 47.627 Kelem/s |
| concurrent_stampede | GDSF-f1 | 80.971 µs | 49.400 Kelem/s |
| concurrent_stampede | GDSF-f0 | 79.334 µs | 50.420 Kelem/s |
| concurrent_stampede | GDSF-f1+Shadow | 80.533 µs | 49.669 Kelem/s |

The expensive LLM trace illustrates why monetary cost can improve while hit ratio falls: LRU recorded 93 hits and 1,813,550 micro-USD of estimated recomputation; GDSF-f1 recorded 88 hits and 415,200 micro-USD. The shifting hot-set trace favors LRU in this run (77 misses versus GDSF-f1's 90). These are workload-specific outcomes, not general performance guarantees.
