//! Measure spurious early detections against a compact plane pulse.
//! cargo run -p aether-core --example wavefront
use aether_core::{
    spatial::{ElasticSheet, Material},
    AetherConfig, SpatialAether, Wave,
};
use anyhow::{anyhow, ensure, Result};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

struct Sample {
    early_peak: f64,
    max_error: f64,
    first: f64,
}

fn measure(n: usize) -> Result<Sample> {
    // One length unit spans n cells. The sheet is 4 by 1/2 in these units.
    let w = n as f64;
    let sheet = ElasticSheet::<1>::uniform(4 * n + 1, n / 2 + 1, Material::REFERENCE, 0.125)
        .map_err(|e| anyhow!(e))?;
    let mut air = SpatialAether::simulated(
        sheet,
        AetherConfig {
            attenuation_factor: 1.,
            ..Default::default()
        },
        1e-4,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::nanoseconds(125_000_000 / n as i64),
    )?;
    let data = Wave::builder("room.data")
        .timestamp(air.now())
        .payload(json!(22))
        .build();
    let id = *data.id();
    let band = data.channel().clone();
    // Hold the initial slope fixed. The pulse occupies x in [0,2].
    ensure!(air.emit_profile(data, |[x, _]| {
        let s = x / w - 1.;
        w * (1. - s * s).max(0.).powi(4)
    })?);

    let point = [3. * w, 0.25 * w];
    let mut station = air.station(point, "room.*")?;
    let mut first = None;
    let mut early_peak = 0_f64;
    let mut max_error = 0_f64;
    for step in 1..=13 * n {
        air.advance()?;
        let t = step as f64 / (8. * w);
        let level = air
            .level_at(point, &band, None)
            .ok_or_else(|| anyhow!("outside sheet"))?;
        // Half travels right at speed one. The derivative at x=3 is
        // −f'(2−t)/2. No part of the continuum pulse arrives before t=1.
        let r = 2. - t;
        let exact = 4. * r * (1. - r * r).max(0.).powi(3);
        max_error = max_error.max((level - exact).abs());
        if t <= 1. {
            early_peak = early_peak.max(level);
        }
        if first.is_none() {
            if let Some(read) = station.try_recv(&air)? {
                ensure!(*read.wave.id() == id && read.wave.payload() == &json!(22));
                first = Some(t);
            }
        }
    }
    Ok(Sample {
        early_peak,
        max_error,
        first: first.ok_or_else(|| anyhow!("undetected"))?,
    })
}

fn main() -> Result<()> {
    println!("cells_per_half_width,peak_through_t1,max_level_error,first_0.01");
    for n in [4, 8, 16, 32] {
        let s = measure(n)?;
        println!("{n},{:.8},{:.8},{:.8}", s.early_peak, s.max_error, s.first);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolving_the_pulse_reduces_the_early_response_and_delays_decoding() {
        let [a, b, c] = [4, 8, 16].map(|n| measure(n).unwrap());
        assert!(a.early_peak > b.early_peak && b.early_peak > c.early_peak && c.early_peak < 0.01);
        assert!(a.first < b.first && b.first < 1. && c.first > 1.);
        assert!(a.max_error > 2. * b.max_error && b.max_error > 3. * c.max_error);
    }
}
