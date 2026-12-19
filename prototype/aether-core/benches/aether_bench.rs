use aether_core::{Aether, AetherConfig, Channel, Wave};
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn bench_emit(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let aether = Aether::new(AetherConfig {
        // Measure local encrypted delivery without the intentional wait.
        interference_window_ms: 0,
        ..AetherConfig::default()
    });
    let mut receiver = rt.block_on(aether.subscribe(&Channel::new("bench.*")));
    c.bench_function("local_encrypted_roundtrip", |b| {
        b.iter(|| {
            rt.block_on(async {
                let wave = Wave::new("bench.emit", serde_json::json!({"data": "x"}));
                aether.emit(wave).await.unwrap();
                black_box(receiver.recv().await.unwrap());
            })
        })
    });
}

criterion_group!(benches, bench_emit);
criterion_main!(benches);
