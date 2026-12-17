use bytes::Bytes;
use eza::economics::CostInput;
use eza::engine::{Cache, CacheConfig, EvictionPolicy, GdsfPolicy, LruPolicy, PutOptions};
use eza::lease::{LeaseCoordinator, LeaseGrant};
use eza::state::{AcquireResult, ServerState, StateConfig};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Instant;

pub const WORKLOADS: [&str; 10] = [
    "uniform_random",
    "zipfian",
    "hot_set",
    "shifting_hot_set",
    "expensive_llm",
    "expensive_sql",
    "large_cheap",
    "small_expensive",
    "cold_single_access",
    "concurrent_stampede",
];
#[derive(Clone, Copy, Debug)]
pub enum Variant {
    Lru,
    Gdsf1,
    Gdsf0,
    GdsfShadow,
}
impl Variant {
    pub const ALL: [Self; 4] = [Self::Lru, Self::Gdsf1, Self::Gdsf0, Self::GdsfShadow];
    pub fn name(self) -> &'static str {
        match self {
            Self::Lru => "LRU",
            Self::Gdsf1 => "GDSF-f1",
            Self::Gdsf0 => "GDSF-f0",
            Self::GdsfShadow => "GDSF-f1+Shadow",
        }
    }
    fn initial(self) -> u32 {
        if matches!(self, Self::Gdsf0) { 0 } else { 1 }
    }
    fn policy(self) -> Box<dyn EvictionPolicy + Send> {
        if matches!(self, Self::Lru) {
            Box::new(LruPolicy::new())
        } else {
            Box::new(GdsfPolicy::new())
        }
    }
}
#[derive(Clone)]
pub struct Operation {
    pub key: Bytes,
    pub value: Bytes,
    pub cost: u64,
}
#[derive(Debug)]
#[allow(dead_code)] // Shared by both benchmark targets; Criterion consumes rows opaquely.
pub struct ResultRow {
    pub ops: usize,
    pub hits: u64,
    pub misses: u64,
    pub cost: u128,
    pub evictions: u64,
    pub memory_bytes: usize,
    pub shadow_metadata_bytes: usize,
    pub stampede_avoided: u128,
    pub elapsed_ns: u128,
}
impl ResultRow {
    #[allow(dead_code)] // The Criterion target does not print CSV.
    pub fn csv(&self, workload: &str, variant: Variant) -> String {
        let hit_ratio = if self.ops == 0 {
            0.0
        } else {
            self.hits as f64 / self.ops as f64
        };
        let throughput = if self.elapsed_ns == 0 {
            0.0
        } else {
            self.ops as f64 * 1e9 / self.elapsed_ns as f64
        };
        let latency_us = if self.ops == 0 {
            0.0
        } else {
            self.elapsed_ns as f64 / self.ops as f64 / 1000.0
        };
        format!(
            "{workload},{},{},{},{},{hit_ratio:.4},{},{},{},{},{},{},{throughput:.1},{latency_us:.3}",
            variant.name(),
            self.ops,
            self.hits,
            self.misses,
            self.cost,
            self.evictions,
            self.memory_bytes,
            self.shadow_metadata_bytes,
            self.stampede_avoided,
            self.elapsed_ns
        )
    }
}
fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}
fn zipf_key(n: u64) -> usize {
    let total: u64 = (1..=64).map(|rank| 1_000_000 / rank).sum();
    let mut draw = n % total;
    for rank in 1..=64 {
        let weight = 1_000_000 / rank;
        if draw < weight {
            return rank as usize - 1;
        }
        draw -= weight;
    }
    63
}
pub fn trace(workload: &str, ops: usize) -> Vec<Operation> {
    let mut seed = 0x9e3779b97f4a7c15u64;
    (0..ops)
        .map(|i| {
            let random = next(&mut seed);
            let key_id = match workload {
                "uniform_random" => (random % 64) as usize,
                "zipfian" => zipf_key(random),
                "hot_set" => {
                    if random % 10 < 8 {
                        (random % 8) as usize
                    } else {
                        (8 + random % 56) as usize
                    }
                }
                "shifting_hot_set" => {
                    if random % 10 < 8 {
                        (if i < ops / 2 { 0 } else { 32 }) + (random % 8) as usize
                    } else {
                        (random % 64) as usize
                    }
                }
                "cold_single_access" => i,
                _ => (random % 64) as usize,
            };
            let (size, cost) = match workload {
                "expensive_llm" => (32, if key_id < 8 { 50_000 } else { 50 }),
                "expensive_sql" => (32, if (8..16).contains(&key_id) { 8_000 } else { 20 }),
                "large_cheap" => (512, 1),
                "small_expensive" => (8, 2_000),
                "cold_single_access" => (16, 10_000),
                _ => (32, 100),
            };
            Operation {
                key: Bytes::from(format!("key:{key_id}")),
                value: Bytes::from(vec![b'x'; size]),
                cost,
            }
        })
        .collect()
}
fn budget() -> CacheConfig {
    CacheConfig {
        max_entries: 16,
        max_bytes: 4096,
    }
}
pub fn run_trace(operations: &[Operation], variant: Variant) -> ResultRow {
    let now = Instant::now();
    let start = Instant::now();
    if matches!(variant, Variant::GdsfShadow) {
        let config = StateConfig {
            cache: budget(),
            initial_freq: variant.initial(),
            ..Default::default()
        };
        let mut state = ServerState::new(config, variant.policy(), LeaseCoordinator::with_seed(0));
        for op in operations {
            if state.get(&op.key, now).is_none() {
                state
                    .set(
                        op.key.clone(),
                        op.value.clone(),
                        CostInput {
                            explicit_micro_usd: Some(op.cost),
                            ..Default::default()
                        },
                        None,
                        now,
                    )
                    .unwrap();
            }
        }
        let stats = state.stats();
        ResultRow {
            ops: operations.len(),
            hits: stats.production_hits,
            misses: stats.production_misses,
            cost: stats.production_cost_micro_usd,
            evictions: state.cache().evictions(),
            memory_bytes: state.cache().bytes_used(),
            shadow_metadata_bytes: stats.shadow_metadata_bytes,
            stampede_avoided: stats.stampede_avoided_micro_usd,
            elapsed_ns: start.elapsed().as_nanos(),
        }
    } else {
        let mut cache = Cache::with_initial_freq(budget(), variant.policy(), variant.initial());
        let mut hits = 0u64;
        let mut misses = 0u64;
        let mut cost = 0u128;
        for op in operations {
            if cache.get(&op.key, now).is_some() {
                hits += 1;
            } else {
                misses += 1;
                cost = cost.saturating_add(op.cost as u128);
                cache
                    .put_at(
                        op.key.clone(),
                        op.value.clone(),
                        PutOptions {
                            cost: eza::economics::Cost { micro_usd: op.cost },
                            ..Default::default()
                        },
                        now,
                    )
                    .unwrap();
            }
        }
        ResultRow {
            ops: operations.len(),
            hits,
            misses,
            cost,
            evictions: cache.evictions(),
            memory_bytes: cache.bytes_used(),
            shadow_metadata_bytes: 0,
            stampede_avoided: 0,
            elapsed_ns: start.elapsed().as_nanos(),
        }
    }
}
pub fn run_stampede(rounds: usize, waiters: usize, variant: Variant) -> ResultRow {
    if matches!(variant, Variant::GdsfShadow) {
        run_stampede_shadow(rounds, waiters, variant)
    } else {
        run_stampede_baseline(rounds, waiters, variant)
    }
}

struct LeaseBaseline {
    cache: Cache<Box<dyn EvictionPolicy + Send>>,
    leases: LeaseCoordinator,
    misses: u64,
    cost: u128,
    avoided: u128,
}
fn run_stampede_baseline(rounds: usize, waiters: usize, variant: Variant) -> ResultRow {
    let state = Arc::new(Mutex::new(LeaseBaseline {
        cache: Cache::with_initial_freq(budget(), variant.policy(), variant.initial()),
        leases: LeaseCoordinator::with_seed(0),
        misses: 0,
        cost: 0,
        avoided: 0,
    }));
    let start = Instant::now();
    for round in 0..rounds {
        let key = Bytes::from(format!("stampede:{round}"));
        let barrier = Arc::new(Barrier::new(waiters));
        let mut workers = Vec::with_capacity(waiters);
        for _ in 0..waiters {
            let shared = Arc::clone(&state);
            let sync = Arc::clone(&barrier);
            let key = key.clone();
            workers.push(thread::spawn(move || {
                sync.wait();
                let mut guard = shared.lock().unwrap();
                let now = Instant::now();
                if guard.cache.get(&key, now).is_some() {
                    return None;
                }
                match guard.leases.acquire(key, now, 5000).unwrap() {
                    LeaseGrant::Lease { token, .. } => {
                        guard.misses += 1;
                        Some(token)
                    }
                    LeaseGrant::Wait => None,
                }
            }));
        }
        let mut token = None;
        for worker in workers {
            if let Some(granted) = worker.join().unwrap() {
                token = Some(granted);
            }
        }
        let mut guard = state.lock().unwrap();
        let now = Instant::now();
        let active = guard
            .leases
            .release(&key, token.expect("one lease"), now)
            .unwrap();
        guard
            .cache
            .put_at(
                key,
                Bytes::from_static(b"computed"),
                PutOptions {
                    cost: eza::economics::Cost { micro_usd: 1000 },
                    ..Default::default()
                },
                now,
            )
            .unwrap();
        guard.cost += 1000;
        guard.avoided += (active.coalesced_waits as u128) * 1000;
    }
    let guard = state.lock().unwrap();
    ResultRow {
        ops: rounds * waiters,
        hits: 0,
        misses: guard.misses,
        cost: guard.cost,
        evictions: guard.cache.evictions(),
        memory_bytes: guard.cache.bytes_used(),
        shadow_metadata_bytes: 0,
        stampede_avoided: guard.avoided,
        elapsed_ns: start.elapsed().as_nanos(),
    }
}

fn run_stampede_shadow(rounds: usize, waiters: usize, variant: Variant) -> ResultRow {
    let config = StateConfig {
        cache: budget(),
        initial_freq: variant.initial(),
        default_lease_timeout_ms: 5000,
        ..Default::default()
    };
    let state = Arc::new(Mutex::new(ServerState::new(
        config,
        variant.policy(),
        LeaseCoordinator::with_seed(0),
    )));
    let start = Instant::now();
    for round in 0..rounds {
        let key = Bytes::from(format!("stampede:{round}"));
        let barrier = Arc::new(Barrier::new(waiters));
        let mut workers = Vec::with_capacity(waiters);
        for _ in 0..waiters {
            let shared = Arc::clone(&state);
            let sync = Arc::clone(&barrier);
            let key = key.clone();
            workers.push(thread::spawn(move || {
                sync.wait();
                shared
                    .lock()
                    .unwrap()
                    .acquire(key, None, Instant::now())
                    .unwrap()
            }));
        }
        let mut token = None;
        for worker in workers {
            if let AcquireResult::Lease { token: granted, .. } = worker.join().unwrap() {
                token = Some(granted);
            }
        }
        state
            .lock()
            .unwrap()
            .commit(
                key,
                token.expect("one lease"),
                Bytes::from_static(b"computed"),
                CostInput {
                    explicit_micro_usd: Some(1000),
                    ..Default::default()
                },
                None,
                Instant::now(),
            )
            .unwrap();
    }
    let guard = state.lock().unwrap();
    let stats = guard.stats();
    ResultRow {
        ops: rounds * waiters,
        hits: stats.production_hits,
        misses: stats.production_misses,
        cost: stats.production_cost_micro_usd,
        evictions: guard.cache().evictions(),
        memory_bytes: guard.cache().bytes_used(),
        shadow_metadata_bytes: stats.shadow_metadata_bytes,
        stampede_avoided: stats.stampede_avoided_micro_usd,
        elapsed_ns: start.elapsed().as_nanos(),
    }
}
