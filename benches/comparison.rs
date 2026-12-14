use std::hint::black_box;
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use vietnamese_ime_benchmark::{
    Method, TELEX_BASIC, TELEX_COMPLEX, VNI_BASIC, VNI_COMPLEX, vi_transform, uvie_transform,
};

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
    }

    group.finish();
}

fn comparison(c: &mut Criterion) {
    bench_samples(c, "telex/basic", TELEX_BASIC, Method::Telex);
    bench_samples(c, "telex/complex", TELEX_COMPLEX, Method::Telex);
    bench_samples(c, "vni/basic", VNI_BASIC, Method::Vni);
    bench_samples(c, "vni/complex", VNI_COMPLEX, Method::Vni);
}

criterion_group!(benches, comparison);
criterion_main!(benches);
