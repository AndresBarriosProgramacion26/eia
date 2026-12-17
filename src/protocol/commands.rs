use super::Frame;
use crate::economics::{CostInput, CostStats};
use crate::engine::EvictionPolicy;
use crate::lease::LeaseStatus;
use crate::state::{AcquireResult, ServerState};
use bytes::Bytes;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

fn args(frame: Frame) -> Result<Vec<Bytes>, String> {
    match frame {
        Frame::Array(values) if !values.is_empty() => values
            .into_iter()
            .map(|v| match v {
                Frame::Bulk(Some(b)) | Frame::Simple(b) => Ok(b),
                _ => Err("ERR command arguments must be strings".into()),
            })
            .collect(),
        _ => Err("ERR expected nonempty command array".into()),
    }
}
fn text_arg(b: &Bytes) -> Result<&str, String> {
    std::str::from_utf8(b).map_err(|_| "ERR argument must be UTF-8".into())
}
fn u64_arg(b: &Bytes) -> Result<u64, String> {
    text_arg(b)?
        .parse()
        .map_err(|_| "ERR invalid unsigned integer".into())
}
fn i64_arg(b: &Bytes) -> Result<i64, String> {
    text_arg(b)?
        .parse()
        .map_err(|_| "ERR invalid integer".into())
}
fn arity(args: &[Bytes], min: usize, max: usize) -> Result<(), String> {
    if args.len() < min || args.len() > max {
        Err("ERR wrong number of arguments".into())
    } else {
        Ok(())
    }
}
fn ok() -> Frame {
    Frame::simple("OK")
}
fn bulk_json(value: &Value) -> Frame {
    Frame::bulk(value.to_string())
}
fn usd(value: u128) -> String {
    format!("{}.{:06}", value / 1_000_000, value % 1_000_000)
}
fn signed_usd(value: i128) -> String {
    if value < 0 {
        format!("-{}", usd(value.unsigned_abs()))
    } else {
        usd(value as u128)
    }
}
fn ratio(numerator: u64, denominator: u64) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        numerator as f64 / denominator as f64
    }
}
fn stats_json(stats: &CostStats, policy: &str) -> Value {
    let prod_reads = stats
        .production_hits
        .saturating_add(stats.production_misses);
    let shadow_reads = stats
        .shadow_lru_hits
        .saturating_add(stats.shadow_lru_misses);
    let savings_rate = if stats.shadow_lru_cost_micro_usd == 0 {
        0.0
    } else {
        stats.eviction_savings_micro_usd as f64 / stats.shadow_lru_cost_micro_usd as f64 * 100.0
    };
    json!({
        "policy": policy,
        "production": { "hits": stats.production_hits, "misses": stats.production_misses,
            "hit_ratio": ratio(stats.production_hits, prod_reads), "miss_ratio": ratio(stats.production_misses, prod_reads),
            "estimated_cost_micro_usd": stats.production_cost_micro_usd, "estimated_cost_usd": usd(stats.production_cost_micro_usd) },
        "shadow_lru": { "hits": stats.shadow_lru_hits, "misses": stats.shadow_lru_misses,
            "hit_ratio": ratio(stats.shadow_lru_hits, shadow_reads), "miss_ratio": ratio(stats.shadow_lru_misses, shadow_reads),
            "estimated_cost_micro_usd": stats.shadow_lru_cost_micro_usd, "estimated_cost_usd": usd(stats.shadow_lru_cost_micro_usd) },
        "eviction_savings_micro_usd": stats.eviction_savings_micro_usd,
        "eviction_savings_usd": signed_usd(stats.eviction_savings_micro_usd),
        "savings_rate_pct": savings_rate,
        "stampede_avoided_micro_usd": stats.stampede_avoided_micro_usd,
        "stampede_avoided_usd": usd(stats.stampede_avoided_micro_usd),
        "coalesced_waits": stats.coalesced_waits,
        "memory_bytes": stats.production_bytes,
        "shadow_metadata_bytes": stats.shadow_metadata_bytes
    })
}

fn write_options(args: &[Bytes], start: usize) -> Result<(Option<Duration>, CostInput), String> {
    let mut ttl = None;
    let mut cost = CostInput::default();
    let mut seen_cost = false;
    let mut seen_class = false;
    let mut i = start;
    while i < args.len() {
        if i + 1 >= args.len() {
            return Err("ERR option requires a value".into());
        }
        let flag = text_arg(&args[i])?.to_ascii_uppercase();
        let value = &args[i + 1];
        match flag.as_str() {
            "EX" | "PX" => {
                if ttl.is_some() {
                    return Err("ERR duplicate TTL".into());
                }
                let n = i64_arg(value)?;
                if n <= 0 {
                    return Err("ERR TTL must be positive".into());
                }
                ttl = Some(if flag == "EX" {
                    Duration::from_secs(n as u64)
                } else {
                    Duration::from_millis(n as u64)
                });
            }
            "CLASS" => {
                if seen_class {
                    return Err("ERR duplicate CLASS".into());
                }
                cost.class = Some(text_arg(value)?.to_owned());
                seen_class = true;
            }
            "COST_MICROUSD" | "COST_MS" => {
                if seen_cost {
                    return Err("ERR duplicate cost option".into());
                }
                let n = u64_arg(value)?;
                if flag == "COST_MICROUSD" {
                    cost.explicit_micro_usd = Some(n);
                } else {
                    cost.cost_ms = Some(n);
                }
                seen_cost = true;
            }
            _ => return Err("ERR unknown write option".into()),
        }
        i += 2;
    }
    Ok((ttl, cost))
}

pub fn dispatch<P: EvictionPolicy>(
    state: &mut ServerState<P>,
    request: Frame,
    policy: &str,
) -> Frame {
    let result = args(request).and_then(|args| execute(state, &args, policy));
    match result {
        Ok(reply) => reply,
        Err(message) => Frame::err(message),
    }
}

fn execute<P: EvictionPolicy>(
    state: &mut ServerState<P>,
    a: &[Bytes],
    policy: &str,
) -> Result<Frame, String> {
    let command = text_arg(&a[0])?.to_ascii_uppercase();
    let now = Instant::now();
    match command.as_str() {
        "PING" => {
            arity(a, 1, 2)?;
            Ok(if a.len() == 1 {
                Frame::simple("PONG")
            } else {
                Frame::bulk(a[1].clone())
            })
        }
        "GET" => {
            arity(a, 2, 2)?;
            Ok(Frame::Bulk(state.get(&a[1], now)))
        }
        "SET" => {
            if a.len() < 3 {
                return Err("ERR wrong number of arguments".into());
            }
            let (ttl, cost) = write_options(a, 3)?;
            state
                .set(a[1].clone(), a[2].clone(), cost, ttl, now)
                .map_err(|e| format!("ERR {e}"))?;
            Ok(ok())
        }
        "DEL" => {
            if a.len() < 2 {
                return Err("ERR wrong number of arguments".into());
            }
            let mut count = 0i128;
            for key in &a[1..] {
                if state.delete(key, now) {
                    count += 1;
                }
            }
            Ok(Frame::Integer(count))
        }
        "EXISTS" => {
            if a.len() < 2 {
                return Err("ERR wrong number of arguments".into());
            }
            let mut count = 0i128;
            for key in &a[1..] {
                if state.exists(key, now) {
                    count += 1;
                }
            }
            Ok(Frame::Integer(count))
        }
        "EXPIRE" => {
            arity(a, 3, 3)?;
            let sec = i64_arg(&a[2])?;
            Ok(Frame::Integer(
                state
                    .expire(&a[1], sec, now)
                    .map_err(|e| format!("ERR {e}"))? as i128,
            ))
        }
        "TTL" => {
            arity(a, 2, 2)?;
            let sec = match state.ttl(&a[1], now) {
                None => -2,
                Some(None) => -1,
                Some(Some(duration)) => duration.as_secs() as i128,
            };
            Ok(Frame::Integer(sec))
        }
        "FLUSHDB" => {
            arity(a, 1, 1)?;
            state.flush_db();
            Ok(ok())
        }
        "INFO" => {
            arity(a, 1, 1)?;
            let stats = state.stats();
            Ok(Frame::bulk(format!(
                "# Server\r\nname:EZÃ\r\npolicy:{policy}\r\n# Memory\r\nentries:{}\r\nused_memory:{}\r\nshadow_metadata_bytes:{}\r\n",
                state.cache().entry_count(),
                stats.production_bytes,
                stats.shadow_metadata_bytes
            )))
        }
        "COST.CLASS.SET" => {
            arity(a, 3, 3)?;
            state
                .set_class(text_arg(&a[1])?, u64_arg(&a[2])?)
                .map_err(|e| format!("ERR {e}"))?;
            Ok(ok())
        }
        "COST.CLASS.GET" => {
            arity(a, 2, 2)?;
            let name = text_arg(&a[1])?;
            Ok(match state.classes().get(name) {
                Ok(class) => bulk_json(&json!({"name":class.name,"micro_usd":class.micro_usd})),
                Err(_) => Frame::Bulk(None),
            })
        }
        "COST.CLASS.LIST" => {
            arity(a, 1, 1)?;
            let values: Vec<_> = state
                .classes()
                .list()
                .iter()
                .map(|c| json!({"name":c.name,"micro_usd":c.micro_usd}))
                .collect();
            Ok(bulk_json(&json!(values)))
        }
        "CACHE.LEASE.ACQUIRE" => {
            arity(a, 2, 3)?;
            let timeout = if a.len() == 3 {
                Some(u64_arg(&a[2])?)
            } else {
                None
            };
            let reply = state
                .acquire(a[1].clone(), timeout, now)
                .map_err(|e| format!("ERR {e}"))?;
            Ok(match reply {
                AcquireResult::Hit(value) => {
                    Frame::Array(vec![Frame::bulk("HIT"), Frame::bulk(value)])
                }
                AcquireResult::Lease { token, expires_ms } => Frame::Array(vec![
                    Frame::bulk("LEASE"),
                    Frame::Integer(token as i128),
                    Frame::Integer(expires_ms as i128),
                ]),
                AcquireResult::Wait { retry_ms } => {
                    Frame::Array(vec![Frame::bulk("WAIT"), Frame::Integer(retry_ms as i128)])
                }
            })
        }
        "CACHE.LEASE.COMMIT" => {
            if a.len() < 4 {
                return Err("ERR wrong number of arguments".into());
            }
            let token = u64_arg(&a[2])?;
            let (ttl, cost) = write_options(a, 4)?;
            state
                .commit(a[1].clone(), token, a[3].clone(), cost, ttl, now)
                .map_err(|e| format!("ERR {e}"))?;
            Ok(ok())
        }
        "CACHE.LEASE.RELEASE" => {
            arity(a, 3, 3)?;
            state
                .release(&a[1], u64_arg(&a[2])?, now)
                .map_err(|e| format!("ERR {e}"))?;
            Ok(ok())
        }
        "CACHE.LEASE.STATUS" => {
            arity(a, 2, 2)?;
            Ok(match state.status(&a[1], now) {
                LeaseStatus::None => Frame::Array(vec![Frame::bulk("NONE")]),
                LeaseStatus::Active {
                    expires_ms,
                    coalesced_waits,
                } => Frame::Array(vec![
                    Frame::bulk("ACTIVE"),
                    Frame::Integer(expires_ms as i128),
                    Frame::Integer(coalesced_waits as i128),
                ]),
            })
        }
        "COST.STATS" => match a.len() {
            1 => Ok(bulk_json(&stats_json(&state.stats(), policy))),
            2 if a[1].eq_ignore_ascii_case(b"RESET") => {
                state.reset_stats();
                Ok(ok())
            }
            2 if a[1].eq_ignore_ascii_case(b"CLASSES") => {
                let classes:Vec<_>=state.classes().list().iter().map(|class| {
                        let entries:Vec<_>=state.cache().entries().filter(|e|e.class.as_deref()==Some(class.name.as_str())).collect();
                        json!({"name":class.name,"micro_usd":class.micro_usd,"entries_current":entries.len(),"bytes_current":entries.iter().map(|e|e.accounted_size_bytes).sum::<usize>()})
                    }).collect();
                Ok(bulk_json(&json!(classes)))
            }
            2 | 3 if a[1].eq_ignore_ascii_case(b"TOPKEYS") => {
                let limit = if a.len() == 3 {
                    usize::try_from(u64_arg(&a[2])?).map_err(|_| "ERR invalid limit".to_string())?
                } else {
                    10
                };
                let mut entries: Vec<_> = state.cache().entries().collect();
                entries.sort_by(|x, y| {
                    y.cost
                        .micro_usd
                        .cmp(&x.cost.micro_usd)
                        .then_with(|| x.key.cmp(&y.key))
                });
                let values:Vec<_>=entries.into_iter().take(limit).map(|e|json!({"key":String::from_utf8_lossy(&e.key),"cost_micro_usd":e.cost.micro_usd,"class":e.class,"accounted_size_bytes":e.accounted_size_bytes})).collect();
                Ok(bulk_json(&json!(values)))
            }
            _ => Err("ERR invalid COST.STATS subcommand".into()),
        },
        _ => Err("ERR unknown command".into()),
    }
}
