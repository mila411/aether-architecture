//! Two waves, separated by an optical reset. Only mechanical motion and
//! strain can carry the influence of the first emission to the second.
//! cargo run -p aether-core --example motion [-- --trace | --refine]
use aether_core::{AetherConfig, Channel, SpatialAether, Station, Wave};
use aether_optics::{ElasticSheet, Material, Wind};
use anyhow::{anyhow, ensure, Result};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use std::io::{self, Write};

const SOURCE: [f64; 2] = [12., 8.];
const EARS: [[f64; 2]; 2] = [[7., 8.], [17., 8.]];
const THRESHOLD: f64 = 0.035;
type Medium = SpatialAether<1>;

#[derive(Clone, Copy)]
struct Run {
    name: &'static str,
    pump_x: Option<f64>,
    wind: f64,
}
const STILL: Run = Run {
    name: "still",
    pump_x: None,
    wind: 0.,
};
const LEFT: Run = Run {
    name: "pump_left",
    pump_x: Some(11.),
    ..STILL
};
const RIGHT: Run = Run {
    name: "pump_right",
    pump_x: Some(13.),
    ..STILL
};

struct Receiver {
    normal: Station,
    strict: Station,
    first: Option<f64>,
    strict_first: Option<f64>,
    peak: f64,
}

impl Receiver {
    fn at(s: &Medium, at: [f64; 2]) -> Result<Self> {
        Ok(Self {
            normal: s.station(at, "room.*")?,
            strict: s.station(at, "room.*")?.with_threshold(THRESHOLD)?,
            first: None,
            strict_first: None,
            peak: 0.,
        })
    }

    fn listen(&mut self, s: &Medium, time: f64, wave: &Wave, level: f64) -> Result<()> {
        self.peak = self.peak.max(level);
        for (rx, first) in [
            (&mut self.normal, &mut self.first),
            (&mut self.strict, &mut self.strict_first),
        ] {
            if first.is_some() {
                continue;
            }
            if let Some(r) = rx.try_recv(s)? {
                ensure!(r.wave.id() == wave.id() && r.wave.payload() == wave.payload());
                *first = Some(time);
            }
        }
        Ok(())
    }
}

fn experiment(
    out: &mut impl Write,
    run: Run,
    resolution: usize,
    trace: bool,
) -> Result<[Receiver; 2]> {
    let dt = 1. / resolution as f64;
    let sheet =
        ElasticSheet::<1>::uniform(25, 17, Material::REFERENCE, dt).map_err(|e| anyhow!(e))?;
    let policy = AetherConfig {
        attenuation_factor: 1.,
        decay_time_ms: 3_600_000,
        ..Default::default()
    };
    // Assign one second to one reference crossing, at any resolution.
    let dt_clock = TimeDelta::nanoseconds(1_000_000_000 / resolution as i64);
    let mut s = Medium::simulated(sheet, policy, 1., DateTime::<Utc>::UNIX_EPOCH, dt_clock)?;
    // No station exists when either source emits.
    if let Some(x) = run.pump_x {
        ensure!(s.emit_at(
            [x, 8.],
            Wave::builder("other.flash")
                .timestamp(s.now())
                .payload(json!("prepare"))
                .build()
        )?);
    }
    for _ in 0..3 * resolution / 5 {
        s.advance()?;
    }
    let extracted = s.absorb()?;
    let b = s.sheet().balance();
    ensure!(b.optical == 0. && s.rank() == 0);
    s.boost(Wind::new(run.wind, 0.).map_err(|e| anyhow!(e))?)?;

    let band = Channel::new("room.data");
    let message = Wave::builder(band.clone())
        .timestamp(s.now())
        .amplitude(0.5)
        .payload(json!({"temperature":22}))
        .build();
    ensure!(s.emit_at(SOURCE, message.clone())?);
    let mut rx = [Receiver::at(&s, EARS[0])?, Receiver::at(&s, EARS[1])?];
    for tick in 1..=8 * resolution {
        s.advance()?;
        let time = tick as f64 * dt;
        for (sensor, point) in rx.iter_mut().zip(EARS) {
            let level = s
                .level_at(point, &band, None)
                .ok_or_else(|| anyhow!("receiver outside the sheet"))?;
            sensor.listen(&s, time, &message, level)?;
            if trace {
                let state = s.sheet().at(point).unwrap();
                writeln!(
                    out,
                    "{},{},{time:.6},{level:.9},{:.9},{:.9},{:.9}",
                    run.name,
                    point[0],
                    state.velocity[0],
                    state.velocity[1],
                    state.material.density()
                )?;
            }
        }
    }
    if !trace {
        let time = |t: Option<f64>| t.map(|t| format!("{t:.6}")).unwrap_or_default();
        for (r, p) in rx.iter().zip(EARS) {
            writeln!(
                out,
                "{},{dt:.6},{},{extracted:.9},{:.9},{},{:.9},{}",
                run.name,
                p[0],
                b.kinetic + b.strain,
                time(r.first),
                r.peak,
                time(r.strict_first)
            )?;
        }
    }
    Ok(rx)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let (trace, refine) = match args.as_slice() {
        [] => (false, false),
        [flag] if flag == "--trace" => (true, false),
        [flag] if flag == "--refine" => (false, true),
        _ => anyhow::bail!("motion [--trace | --refine]"),
    };
    if trace {
        writeln!(out, "case,x,time,level,vx,vy,density")?;
    } else {
        writeln!(
            out,
            "case,dt,x,extracted,mechanical_before_boost,first_0.01,peak,first_0.035"
        )?;
    }
    if refine {
        for resolution in [20, 40, 80] {
            for run in [STILL, LEFT] {
                experiment(&mut out, run, resolution, false)?;
            }
        }
    } else {
        for run in [
            STILL,
            LEFT,
            RIGHT,
            Run {
                name: "drift_right",
                wind: 0.15,
                ..STILL
            },
            Run {
                name: "drift_left",
                wind: -0.15,
                ..STILL
            },
        ] {
            experiment(&mut out, run, 40, trace)?;
        }
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absorbed_message_changes_a_later_delivery_and_reflection_swaps_sides() {
        let run = |setup| experiment(&mut io::sink(), setup, 20, false).unwrap();
        let still = run(STILL);
        let left = run(LEFT);
        let right = run(RIGHT);
        assert!(still.iter().all(|r| r.strict_first.is_some()));
        assert!(left[0].strict_first.is_none() && left[1].strict_first.is_some());
        assert!(right[0].strict_first.is_some() && right[1].strict_first.is_none());
        for i in 0..2 {
            assert!(left[i].first.is_some() && right[i].first.is_some());
            assert!((left[i].peak - right[1 - i].peak).abs() < 1e-6);
        }
    }
}
