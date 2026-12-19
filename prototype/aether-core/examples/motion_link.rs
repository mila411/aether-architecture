//! Forward one ordinary message between two independent local Aethers.
//! A second channel can illuminate the sheet while the data is in flight.
//! cargo run -p aether-core --example motion_link
use aether_core::{Aether, AetherConfig, Channel, SpatialAether, Vibrator, Wave};
use aether_optics::{ElasticSheet, Material};
use anyhow::{anyhow, ensure, Result};
use serde_json::json;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let policy = AetherConfig {
        attenuation_factor: 1.,
        decay_time_ms: 3_600_000,
        interference_window_ms: 0,
        ..Default::default()
    };
    let inlet = Aether::try_new(policy.clone())?;
    let mut input = inlet.try_subscribe(&Channel::new("room.*")).await?;
    let sensor = Vibrator::create("sensor", &inlet).await;
    sensor
        .emit(
            Wave::builder("room.data")
                .amplitude(0.5)
                .payload(json!({"temperature":22}))
                .build(),
        )
        .await?;
    inlet.flush().await?;
    let wave = input.try_recv()?;

    println!("illumination,time,level,density,vx,vy,source,hops,temperature");
    for (case, lamp) in [("off", None), ("left", Some(11.)), ("right", Some(13.))] {
        let sheet = ElasticSheet::<2>::uniform(25, 17, Material::REFERENCE, 0.025)
            .map_err(|e| anyhow!(e))?;
        let mut air = SpatialAether::new(sheet, policy.clone(), 1.)?;
        if let Some(x) = lamp {
            ensure!(air.emit_at([x, 8.], Wave::new("other.flash", json!("flash")))?);
        }
        for _ in 0..24 {
            air.advance()?;
        }
        ensure!(air.emit_at([12., 8.], wave.clone())?);
        let sent = air.sheet().tick();
        // A new listener arrives three time units after the transmission.
        for _ in 0..120 {
            air.advance()?;
        }
        let mut probe = air.station([7., 8.], "room.*")?;
        let outlet = Aether::try_new(policy.clone())?;
        let mut output = outlet.try_subscribe(&Channel::new("room.data")).await?;
        let reading = loop {
            if let Some(reading) = probe.try_recv(&air)? {
                break reading;
            }
            ensure!(
                air.sheet().tick() - sent < 320,
                "no detection in eight units"
            );
            air.advance()?;
        };
        outlet.emit(reading.wave).await?;
        outlet.flush().await?;
        let received = output.try_recv()?;
        ensure!(received.id() == wave.id() && received.payload() == wave.payload());
        ensure!(received.propagation_count() == 3 && received.source() == Some("sensor"));
        println!(
            "{case},{:.3},{:.7},{:.7},{:.7},{:.7},{},{},{}",
            (reading.tick - sent) as f64 * air.sheet().time_step(),
            reading.level,
            reading.material.density(),
            reading.velocity[0],
            reading.velocity[1],
            received.source().unwrap_or_default(),
            received.propagation_count(),
            received.payload()["temperature"]
        );
    }
    Ok(())
}
