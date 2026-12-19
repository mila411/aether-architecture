//! A local experiment. No broker, certificates, files or network required.
use aether_core::{Aether, Channel, Vibrator, Wave};
use serde_json::json;
use std::f64::consts::PI;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let medium = Aether::default();
    let mut observer = medium.try_subscribe(&Channel::new("room.*")).await?;
    let sender = Vibrator::create("sensor", &medium).await;

    for (frequency, reading, strength, phase) in [
        ("room.temperature", 19, 0.15, 0.0),
        ("room.temperature", 22, 0.90, 0.0),
        ("room.vibration", 1, 0.60, 0.0),
        ("room.vibration", 2, 0.60, PI),
    ] {
        sender
            .emit(
                Wave::builder(frequency)
                    .amplitude(strength)
                    .phase(phase)
                    .payload(json!({ "reading": reading }))
                    .build(),
            )
            .await?;
    }
    medium.flush().await?;
    let wave = observer.try_recv()?;
    println!(
        "{} {} amplitude={:.3}",
        wave.channel(),
        wave.payload(),
        wave.amplitude().value()
    );
    let stats = medium.stats().await;
    println!(
        "released={} suppressed={}",
        stats.total_waves, stats.suppressed_waves
    );
    anyhow::ensure!(
        wave.payload()["reading"] == 22 && stats.total_waves == 1 && stats.suppressed_waves == 3
    );
    Ok(())
}
