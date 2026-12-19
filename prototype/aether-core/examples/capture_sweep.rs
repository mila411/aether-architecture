//! Reproduce the table in ARCHITECTURE.md. Only the monotonic holdback
//! clock is paused. Each old wave carries an explicit UTC emission time.
use aether_core::{Aether, Channel, Wave};
use chrono::{TimeDelta, Utc};

#[tokio::main(flavor = "current_thread", start_paused = true)]
async fn main() -> anyhow::Result<()> {
    println!("age(s)  0.40  0.60  0.80  1.00");
    for age in [0, 15, 30, 60] {
        print!("{age:>6}");
        for new_strength in [0.4, 0.6, 0.8, 1.0] {
            let aether = Aether::default();
            let mut rx = aether.try_subscribe(&Channel::new("sensor.*")).await?;
            let now = Utc::now();
            let old = Wave::builder("sensor.value")
                .timestamp(now - TimeDelta::seconds(age))
                .amplitude(0.6)
                .payload("old".into())
                .build();
            let new = Wave::builder("sensor.value")
                .timestamp(now)
                .amplitude(new_strength)
                .payload("new".into())
                .build();
            aether.emit(old).await?;
            aether.emit(new).await?;
            aether.flush().await?;
            let captured = new_strength >= 2.0 * 0.6 * (-(age as f64) / 60.0).exp();
            if !captured {
                anyhow::ensure!(rx.try_recv()?.payload() == "old");
            }
            anyhow::ensure!(rx.try_recv()?.payload() == "new");
            anyhow::ensure!(aether.stats().await.suppressed_waves == u64::from(captured));
            print!("{:>6}", if captured { "new" } else { "both" });
        }
        println!();
    }
    Ok(())
}
