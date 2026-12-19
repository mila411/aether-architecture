//! Compare one or two synthetic Wave frames with two weak references.
//! Both receivers may join after the request was emitted. See ../docs/notes/FLOW.md.
#[path = "thermal/medium.rs"]
mod medium;

use aether_core::{
    spatial::{HeatBath, LightDrag, LightProbes, ThermalFluctuations},
    AetherConfig, SpatialAether, Wave,
};
use chrono::{DateTime, TimeDelta, Utc};
use medium::{ACTIVE, EDGE, GAIN, PROBE_WORK, WORK, Y};
use serde_json::json;
use std::io::{self, Write};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const DT: f64 = 0.08;
const END: usize = 400;
const USAGE: &str = "flow_link [--work W] [--wait T] [--join T] [--threshold L] \
[--noise K --seed S] [--frames 1|2]";

#[derive(Clone, Copy)]
struct Setup {
    work: f64,
    wait: usize,
    join: usize,
    threshold: f64,
    noise: ThermalFluctuations,
    frames: usize,
}

impl Setup {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let ticks = |time: f64, max: f64| -> Result<usize> {
            let n = (time / DT).round() as usize;
            if !(0.0..=max).contains(&time) || (time - DT * n as f64).abs() > 1e-9 {
                return Err(format!("expected a multiple of 0.08 in [0,{max}]").into());
            }
            Ok(n)
        };
        let mut options = Self {
            work: WORK,
            wait: 50,
            join: 150,
            threshold: 0.18,
            frames: 1,
            noise: ThermalFluctuations::default(),
        };
        while let Some(k) = args.next() {
            let v = args.next().ok_or("missing option value")?;
            match k.as_str() {
                "--work" => options.work = v.parse()?,
                "--wait" => options.wait = ticks(v.parse()?, 72.)?,
                "--join" => options.join = ticks(v.parse()?, 32.)?,
                "--threshold" => options.threshold = v.parse()?,
                "--frames" => options.frames = v.parse()?,
                "--noise" => options.noise.boltzmann = v.parse()?,
                "--seed" => options.noise.seed = v.parse()?,
                _ => return Err(USAGE.into()),
            }
        }
        if !(options.work >= 0.
            && options.work.is_finite()
            && options.threshold >= 0.
            && options.threshold.is_finite()
            && (1..=2).contains(&options.frames))
        {
            return Err("invalid pulse work, threshold or frame count".into());
        }
        options.threshold = options.threshold.max(AetherConfig::default().min_amplitude);
        Ok(options)
    }
}

// Each independent band starts dark and has a unit-amplitude source.
// Weight the actual material nodes, including those on free edges.
fn send(
    air: &mut SpatialAether<3>,
    wave: Wave,
    work: f64,
    profile: impl Fn([usize; 2]) -> f64,
) -> Result<()> {
    let [w, h] = air.sheet().dimensions();
    let mut norm = 0.;
    for y in 0..h {
        for x in 0..w {
            norm += air.sheet().node_mass(x, y).ok_or("missing node")? * profile([x, y]).powi(2);
        }
    }
    let gain = (2. * work / norm).sqrt() / GAIN;
    let before = air.sheet().balance().energy();
    if !air.emit_velocity_profile(wave, |p| profile(p) * gain)?
        || (air.sheet().balance().energy() - before - work).abs() > 1e-11
    {
        return Err("frame did not inject the expected work".into());
    }
    Ok(())
}

#[derive(Default, Copy, Clone)]
struct Reception {
    peak: [f64; 2],
    first: [Option<usize>; 2],
    decoded: Option<usize>,
    error: f64,
}

fn link(cfg: Setup) -> Result<Vec<[Reception; 2]>> {
    let bath = HeatBath {
        surface: 0.002,
        ..Default::default()
    };
    let sheet = medium::sheet(ACTIVE, 1, DT, 0.05, bath, false)?
        .with_thermal_fluctuations(cfg.noise)?
        .with_two_stage_integrator()?;
    let mut air = SpatialAether::simulated(
        sheet,
        AetherConfig::default(),
        GAIN,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::milliseconds(80),
    )?
    .with_material_attenuation();
    if cfg.work > 0. {
        let burst = Wave::builder("traffic.local")
            .timestamp(air.now())
            .payload(json!(1))
            .build();
        send(&mut air, burst, cfg.work, |[x, y]| {
            medium::traffic(0, x as f64, y as f64)
        })?;
    }
    for _ in 0..cfg.wait {
        air.advance()?;
    }
    // No responses between frames. Preserve all residual fields and heat.
    let mut result = Vec::new();
    for index in 0..cfg.frames {
        if index > 0 {
            for _ in 0..50 {
                air.advance()?;
            }
        }
        result.push(frame(&mut air, cfg, index + 1)?);
    }
    Ok(result)
}

fn frame(air: &mut SpatialAether<3>, cfg: Setup, index: usize) -> Result<[Reception; 2]> {
    let profile = |[x, _]: [usize; 2]| medium::probe(x as f64);
    let mut light = LightProbes::launch(
        air.sheet(),
        [LightDrag::NONE, LightDrag::FULL],
        PROBE_WORK,
        profile,
    )?;
    let job = Wave::builder(format!("jobs.probe.{index}"))
        .timestamp(air.now())
        .payload(json!({"frame":index}))
        .build();
    let id = *job.id();
    let band = job.channel().clone();
    send(air, job, PROBE_WORK, profile)?;
    let points = Y.map(|y| [EDGE as f64, y]);
    let mut stations = None;
    let mut result = [Reception::default(); 2];
    for i in 0..=END {
        if i != 0 {
            air.advance_with_probes(&mut light)?;
        }
        if i == cfg.join {
            let rx = |p| air.station(p, band.clone())?.with_threshold(cfg.threshold);
            stations = Some([rx(points[0])?, rx(points[1])?]);
        }
        let Some(rx) = &mut stations else { continue };
        for (j, r) in result.iter_mut().enumerate() {
            let rates = light
                .at(air.sheet(), points[j])
                .ok_or("probe outside sheet")?
                .rate;
            for (m, rate) in rates.into_iter().enumerate() {
                let value = rate.abs() / GAIN;
                r.peak[m] = r.peak[m].max(value);
                if value > cfg.threshold && r.first[m].is_none() {
                    r.first[m] = Some(i);
                }
            }
            let level = air
                .level_at(points[j], &band, None)
                .ok_or("frame outside sheet")?;
            r.error = r.error.max((level - rates[1].abs() / GAIN).abs());
            if let Some(read) = rx[j].try_recv(air)? {
                if *read.wave.id() != id
                    || read.wave.payload() != &json!({"frame":index})
                    || r.decoded.replace(i).is_some()
                {
                    return Err("unexpected, duplicate or corrupted frame".into());
                }
            }
        }
    }
    Ok(result)
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let setup = Setup::parse(std::env::args().skip(1))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let time =
        |tick: Option<usize>| tick.map_or_else(String::new, |i| format!("{:.2}", i as f64 * DT));
    writeln!(
        out,
        concat!(
            "work,wait,join,threshold,k,seed,frame,station,peak_none,peak_full,",
            "first_none,first_full,decoded,max_error"
        )
    )?;
    for (i, result) in link(setup)?.iter().enumerate() {
        for (j, r) in result.iter().enumerate() {
            writeln!(
                out,
                "{},{:.2},{:.2},{},{},{},{},{},{},{},{},{},{},{}",
                setup.work,
                setup.wait as f64 * DT,
                setup.join as f64 * DT,
                setup.threshold,
                setup.noise.boltzmann,
                setup.noise.seed,
                i + 1,
                ["A", "B"][j],
                r.peak[0],
                r.peak[1],
                time(r.first[0]),
                time(r.first[1]),
                time(r.decoded),
                r.error
            )?;
        }
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stations_and_frames_use_whole_ticks_inside_their_windows() {
        let parse = |args: &str| Setup::parse(args.split_ascii_whitespace().map(str::to_owned));
        let setup = parse("--frames 2 --wait 40 --join 32").unwrap();
        assert_eq!(setup.wait, 500);
        assert_eq!(setup.join, END);
        for invalid in [
            "--join 32.08",
            "--join 0.1",
            "--wait -1",
            "--frames 0",
            "--frames 3",
            "--threshold NaN",
            "--work -1",
        ] {
            assert!(parse(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn late_join_reads_the_actual_frame_and_references_carry_no_payload() -> Result<()> {
        let result = link(Setup::parse(std::iter::empty())?)?[0];
        assert!(result[0].decoded.is_none());
        assert!(result[1].decoded.is_some());
        for r in result {
            assert!(r.error < 1e-12);
            assert_eq!(r.first[1], r.decoded);
        }
        Ok(())
    }
}
