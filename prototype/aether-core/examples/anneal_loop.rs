//! A fixed broad emitter and two local services. Each station that
//! decoded the previous request can power one pulse at that same site.
//! No service reads the other station or decides which should answer.
#[allow(dead_code)]
#[path = "thermal/anneal.rs"]
mod anneal;
#[path = "thermal/frames.rs"]
mod frames;
#[path = "thermal/medium.rs"]
mod medium;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;

use aether_core::{AetherConfig, SpatialAether};
use anneal::Protocol;
use chrono::{DateTime, TimeDelta, Utc};
use frames::{launch, point, send};
use medium::{GAIN, PROBE_WORK};
use plastic::{Result, Setup};
use std::io::{self, Write};

const HELP: &str = "anneal_loop [--start a|b|cold] [--rounds 1..5] [--heat-only] [--once] \
[--work W] [--dose D] [--join T] [--locked] [--no-anneal] [--passive] \
[--repair T] [--cohesion H] [--activation Q] [--refine] [--grid]";
const HEADER:&str="time,round,station,load,work,dose_threshold,usable_dose,dose_decoded,free_before,free_after,temperature,rank,input_work,input_heat,balance_error";
// One optional seed, five requests, two responses to each of the first four.
type Space = SpatialAether<14>;

struct Trial {
    p: Protocol,
    start: [bool; 2],
    rounds: usize,
    heat_only: bool,
    once: bool,
    dose: f64,
}

impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut settings = Vec::new();
        let mut start = [false; 2];
        let mut rounds = 5;
        let mut dose: f64 = 0.071;
        let (mut heat_only, mut once) = (false, false);
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--start" => {
                    start = match args.next().as_deref() {
                        Some("a") => [true, false],
                        Some("b") => [false, true],
                        Some("cold") => [false, false],
                        _ => return Err(HELP.into()),
                    }
                }
                "--heat-only" => heat_only = true,
                "--once" => once = true,
                "--dose" => dose = args.next().ok_or(HELP)?.parse()?,
                "--rounds" => rounds = args.next().ok_or(HELP)?.parse()?,
                "--locked" | "--no-anneal" | "--passive" | "--refine" | "--grid" => {
                    settings.push(flag)
                }
                "--work" | "--join" | "--repair" | "--cohesion" | "--activation" => {
                    settings.push(flag);
                    settings.push(args.next().ok_or(HELP)?);
                }
                _ => return Err(HELP.into()),
            }
        }
        if !(1..=5).contains(&rounds) || !dose.is_finite() || dose < 0. {
            return Err(HELP.into());
        }
        Ok(Self {
            p: Protocol::parse(settings.into_iter())?,
            start,
            rounds,
            heat_only,
            once,
            dose,
        })
    }
}

// Each local source occupies a square of width four centered on its
// station. Use the same mass-weighted kinetic profile for direct heating.
fn footprint(t: Setup, side: usize, p: [usize; 2]) -> f64 {
    let [x, y] = point(t, side);
    let hat = |d: f64| (1. - d.abs() / (2. * t.scale as f64)).max(0.);
    hat(p[0] as f64 - x) * hat(p[1] as f64 - y)
}

fn heat(space: &mut Space, t: Setup, side: usize, work: f64) -> Result<f64> {
    let weight = |p| footprint(t, side, p).powi(2);
    let [w, h] = space.sheet().dimensions();
    let mut norm = 0.;
    for y in 0..h {
        for x in 0..w {
            norm += space.sheet().node_mass(x, y).ok_or("missing node")? * weight([x, y]);
        }
    }
    // Uniform specific heat in this experiment.
    let supplied = space
        .deposit_heat(|p, node| work * weight(p) * node.capacity / (medium::CAPACITY * norm))?;
    if (supplied / work - 1.).abs() > 1e-12 {
        return Err("incorrect heat input".into());
    }
    Ok(supplied)
}

// Mean over the same 2 x 2 reference patch centered on the service.
fn unbound(space: &Space, t: Setup, side: usize) -> f64 {
    let [x, y] = point(t, side);
    let s = t.scale as f64;
    let sum: f64 = space
        .sheet()
        .bond_cells()
        .filter(|c| {
            (c.cell[0] as f64 + 0.5 - x).abs() < s && (c.cell[1] as f64 + 0.5 - y).abs() < s
        })
        .map(|c| c.unbound())
        .sum();
    sum / (4. * s * s)
}

fn run(config: &Trial, out: &mut impl Write) -> Result<()> {
    let t = config.p.setup;
    let scale = t.scale as f64;
    let area = scale * scale;
    let mut space = Space::simulated(
        config.p.medium()?,
        AetherConfig::default(),
        GAIN,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::microseconds((t.dt * 1e6).round() as i64),
    )?
    .with_material_attenuation();
    let mut active = config.start;
    let mut work = 0.;
    let mut external = 0.;
    let end = t.ticks(32.)?;
    let floor = AetherConfig::default().min_amplitude;
    writeln!(out, "{HEADER}")?;
    for round in 1..=config.rounds {
        let time = space.sheet().tick() as f64 * t.dt;
        let before = [0, 1].map(|i| unbound(&space, t, i));
        for (side, &local) in active.iter().enumerate() {
            if local {
                if config.heat_only {
                    external += heat(&mut space, t, side, t.work * area)? / area;
                } else {
                    let index = space.rank() + 1;
                    launch(&mut space, "service", index, t.work * area, |p| {
                        footprint(t, side, p)
                    })?;
                    work += t.work;
                }
            }
        }
        let (channel, id) = send(&mut space, t, None, round)?;
        work += PROBE_WORK;
        let mut sensors = Vec::new();
        let mut delivered = [None; 2];
        let mut dose = [0.; 2];
        for k in 0..=end {
            if k > 0 {
                space.advance()?;
            }
            if k == config.p.join {
                for side in 0..2 {
                    sensors.push(
                        space
                            .station(point(t, side), channel.clone())?
                            .with_exposure_threshold(config.dose * scale)?,
                    );
                }
            }
            for (i, sensor) in sensors.iter_mut().enumerate() {
                if let Some(r) = sensor.try_recv(&space)? {
                    if *r.wave.id() != id
                        || r.wave.channel() != &channel
                        || r.wave.payload() != &serde_json::json!({"job":round})
                        || r.wave.propagation_count() != 1
                        || r.tick != space.sheet().tick()
                        || delivered[i].replace(k).is_some()
                    {
                        return Err("unexpected service request".into());
                    }
                }
                if space
                    .level_at(point(t, i), &channel, None)
                    .ok_or("missing level")?
                    > floor
                {
                    dose[i] = sensor.exposure(&space, &channel, None).ok_or("no sample")? / scale;
                }
            }
        }
        let error = space.sheet().balance().accounted_energy() / area - work - external;
        for i in 0..2 {
            let decoded = delivered[i].map_or(-1., |k| k as f64 * t.dt);
            let tag = ["A", "B"][i];
            let local = usize::from(active[i]);
            let after = unbound(&space, t, i);
            let temp = space
                .sheet()
                .at(point(t, i))
                .ok_or("missing service")?
                .temperature_rise;
            writeln!(out,"{time},{round},{tag},{local},{},{},{},{decoded},{},{after},{temp},{},{work},{external},{error}",
                local as f64*t.work,config.dose,dose[i],before[i],space.rank())?;
        }
        // A reply comes only from a real decode at this same station.
        // A lost or duplicate request can elicit zero or two pulses.
        active = delivered.map(|hit| !config.once && hit.is_some());
    }
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--help") {
        println!("{HELP}");
        return Ok(());
    }
    let config = Trial::parse(std::env::args().skip(1))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    run(&config, &mut out)?;
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thermal_control_matches_the_input_energy_at_each_node() -> Result<()> {
        for options in ["--start a", "--start b --grid"] {
            let trial = Trial::parse(options.split_whitespace().map(str::to_owned))?;
            let t = trial.p.setup;
            let side = usize::from(trial.start[1]);
            let work = t.work * (t.scale * t.scale) as f64;
            let medium = || -> Result<Space> {
                Ok(Space::simulated(
                    trial.p.medium()?,
                    AetherConfig::default(),
                    GAIN,
                    DateTime::<Utc>::UNIX_EPOCH,
                    TimeDelta::microseconds(80000),
                )?
                .with_material_attenuation())
            };
            let mut a = medium()?;
            let mut b = medium()?;
            launch(&mut a, "service", 1, work, |p| footprint(t, side, p))?;
            heat(&mut b, t, side, work)?;
            assert_eq!(a.rank(), 1);
            assert_eq!(b.rank(), 0);
            let [w, h] = a.sheet().dimensions();
            for y in 0..h {
                for x in 0..w {
                    let mass = a.sheet().node_mass(x, y).unwrap();
                    let rate = a.sheet().at([x as f64, y as f64]).unwrap().light_rate[0];
                    let q = b.sheet().thermal_node(x, y).unwrap().energy;
                    assert!((0.5 * mass * rate * rate - q).abs() < 2e-14);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn the_emitter_cannot_program_a_handover() -> Result<()> {
        for bad in [
            "--a 1",
            "--rounds 6",
            "--rounds 0",
            "--dose NaN",
            "--start both",
            "--idle 32",
        ] {
            assert!(Trial::parse(bad.split_whitespace().map(str::to_owned)).is_err());
        }
        for s in [1, 2] {
            let t = Setup {
                scale: s,
                ..Setup::default()
            };
            for x in 0..=24 * s {
                for y in 0..=14 * s {
                    assert_eq!(footprint(t, 0, [x, y]), footprint(t, 1, [x, 14 * s - y]));
                    if x < 17 * s {
                        assert_eq!(footprint(t, 0, [x, y]), 0.);
                    }
                }
            }
        }
        Ok(())
    }
}
