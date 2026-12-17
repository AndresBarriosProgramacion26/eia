mod support;
use criterion::{BenchmarkId, Criterion, Throughput, black_box, criterion_group, criterion_main};
use std::time::Duration;
use support::{
    REAL_WORKLOADS, RealVariant, Variant, WORKLOADS, realistic_trace, run_realistic, run_stampede,
    run_trace, trace,
};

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
fn realistic_benchmarks(c: &mut Criterion) {
    for workload in REAL_WORKLOADS {
        let operations = realistic_trace(workload);
        let mut group = c.benchmark_group(format!("realistic/{workload}"));
        group.sample_size(10);
        group.warm_up_time(Duration::from_millis(20));
        group.measurement_time(Duration::from_millis(100));
        group.throughput(Throughput::Elements(operations.len() as u64));
        for variant in RealVariant::ALL {
            group.bench_with_input(
                BenchmarkId::from_parameter(variant.name()),
                &variant,
                |b, &variant| {
                    b.iter(|| black_box(run_realistic(black_box(&operations), variant)));
                },
            );
        }
        group.finish();
    }
}
criterion_group!(benches, benchmarks, realistic_benchmarks);
criterion_main!(benches);
