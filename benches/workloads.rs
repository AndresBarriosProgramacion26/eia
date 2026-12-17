mod support;
use support::{Variant, WORKLOADS, run_stampede, run_trace, trace};

fn main() {
    let args: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .collect();
    let large = match args.as_slice() {
        [] => false,
        [flag] if flag == "--large" => true,
        _ => {
            eprintln!("usage: workloads [--large]");
            std::process::exit(2);
        }
    };
    println!(
        "workload,variant,ops,hits,misses,hit_ratio,estimated_cost_micro_usd,evictions,memory_bytes,shadow_metadata_bytes,stampede_avoided_micro_usd,elapsed_ns,throughput_ops_s,latency_us_per_op"
    );
    if large {
        for workload in ["expensive_llm", "shifting_hot_set"] {
            let operations = trace(workload, 20_000);
            for variant in Variant::ALL {
                println!("{}", run_trace(&operations, variant).csv(workload, variant));
            }
        }
    } else {
        for workload in WORKLOADS {
            let operations = if workload == "concurrent_stampede" {
                Vec::new()
            } else {
                trace(workload, 400)
            };
            for variant in Variant::ALL {
                let row = if workload == "concurrent_stampede" {
                    run_stampede(20, 8, variant)
                } else {
                    run_trace(&operations, variant)
                };
                println!("{}", row.csv(workload, variant));
            }
        }
    }
}
