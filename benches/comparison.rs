use std::hint::black_box;
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use vietnamese_ime_benchmark::{
    Method,
    TELEX_BASIC,
    TELEX_COMPLEX,
    VNI_BASIC,
    VNI_COMPLEX,
    vi_transform,
    uvie_transform,
    bamboo_transform,
};
#[cfg(feature = "bamboo-parallel")]
use vietnamese_ime_benchmark::bamboo_parallel_transform;

fn bench_samples(c: &mut Criterion, group_name: &str, samples: &[vietnamese_ime_benchmark::Sample], method: Method) {
    let mut group = c.benchmark_group(group_name);

    for sample in samples {
        group.throughput(Throughput::Elements(sample.input.len() as u64));

        group.bench_with_input(BenchmarkId::new("vi-rs", sample.name), sample, |b, sample| {
            b.iter(|| vi_transform(black_box(sample.input), method));
        });

        group.bench_with_input(BenchmarkId::new("uvie-rs", sample.name), sample, |b, sample| {
            b.iter(|| uvie_transform(black_box(sample.input), method));
        });

        group.bench_with_input(
            BenchmarkId::new("bamboo-core", sample.name),
            sample,
            |b, sample| {
                b.iter(|| {
                    bamboo_transform(black_box(sample.input), method)
                });
            },
        );
    }

    group.finish();
}

#[cfg(feature = "bamboo-parallel")]
fn bench_parallel_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("bamboo/batch");

    let samples = [
        "vieetj",
        "tieengs",
        "nghieengs",
        "dduwowngf",
        "viet65",
        "tieng61",
        "nghieng61",
        "d9u7o72ng",
    ];

    for batch_size in [1, 10, 100, 1_000] {
        let inputs: Vec<&str> = (0..batch_size)
            .map(|i| samples[i % samples.len()])
            .collect();

        group.throughput(Throughput::Elements(batch_size as u64));

        group.bench_with_input(
            BenchmarkId::new("sequential", batch_size),
            &inputs,
            |b, inputs| {
                b.iter(|| {
                    inputs
                        .iter()
                        .map(|input| bamboo_transform(black_box(input), Method::Telex))
                        .collect::<Vec<_>>()
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("parallel", batch_size),
            &inputs,
            |b, inputs| {
                b.iter(|| {
                    bamboo_parallel_transform(
                        black_box(inputs),
                        Method::Telex,
                    )
                });
            },
        );
    }

    group.finish();
}

fn comparison(c: &mut Criterion) {
    bench_samples(c, "telex/basic", TELEX_BASIC, Method::Telex);
    bench_samples(c, "telex/complex", TELEX_COMPLEX, Method::Telex);
    bench_samples(c, "vni/basic", VNI_BASIC, Method::Vni);
    bench_samples(c, "vni/complex", VNI_COMPLEX, Method::Vni);
    #[cfg(feature = "bamboo-parallel")]
    bench_parallel_batch(c);
}

criterion_group!(benches, comparison);
criterion_main!(benches);
