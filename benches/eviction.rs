mod support;
use criterion::{BenchmarkId, Criterion, Throughput, black_box, criterion_group, criterion_main};
use std::time::Duration;
use support::{Variant, WORKLOADS, run_stampede, run_trace, trace};

fn benchmarks(c: &mut Criterion) {
    for workload in WORKLOADS {
        let mut group = c.benchmark_group(workload);
        group.sample_size(10);
        group.warm_up_time(Duration::from_millis(50));
        group.measurement_time(Duration::from_millis(120));
        let operations = if workload == "concurrent_stampede" {
            Vec::new()
        } else {
            trace(workload, 400)
        };
        group.throughput(Throughput::Elements(if workload == "concurrent_stampede" {
            4
        } else {
            operations.len() as u64
        }));
        for variant in Variant::ALL {
            group.bench_with_input(
                BenchmarkId::from_parameter(variant.name()),
                &variant,
                |b, &variant| {
                    b.iter(|| {
                        if workload == "concurrent_stampede" {
                            black_box(run_stampede(1, 4, variant))
                        } else {
                            black_box(run_trace(black_box(&operations), variant))
                        }
                    });
                },
            );
        }
        group.finish();
    }
}
criterion_group!(benches, benchmarks);
criterion_main!(benches);
