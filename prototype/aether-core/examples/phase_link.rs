//! Two local emitters driven by real Wave decodes. A stopped service
//! ceases to observe and emit. There is no change to the incoming beam,
//! the other service, or any material variable at the time of the stop.
#[allow(dead_code)]
#[path = "thermal/anneal.rs"]
mod anneal;
#[path = "thermal/frames.rs"]
mod frames;
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/phase.rs"]
mod phase;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;

use aether_core::{AetherConfig, SpatialAether};
use chrono::{DateTime, TimeDelta, Utc};
use frames::{launch, point, send};
use medium::{GAIN, PROBE_WORK};
use phase::Specimen;
use plastic::{Result, Setup};
use std::io::{self, Write};

const HELP: &str = "phase_link [--start a|b|cold] [--stop a|b [--after 1..4]] [--silent] \
[--dose D] [--work W] [--join T] [--mix B/A | --no-phase] [--no-interface] \
[--locked] [--elastic] [--passive] [--refine] [--grid]";
const HEADER:&str="round,time,station,online,pulse,work,threshold,usable,decoded,p_before,p_after,free_after,temperature,rank,input_work,energy_error,p_peak,p_max_sheet,phase_heat";
const ROUNDS: usize = 5;
// One startup pulse, five independent requests, at most 2 × 4 replies.
type Space = SpatialAether<14>;

struct Trial {
    spec: Specimen,
    seed: Option<usize>,
    stop: Option<usize>,
    after: usize,
    silent: bool,
    dose: f64,
}

fn side(s: &str) -> Result<usize> {
    match s {
        "a" => Ok(0),
        "b" => Ok(1),
        _ => Err(HELP.into()),
    }
}

impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut settings = Vec::new();
        let (mut seed, mut stop, mut after) = (None, None, None);
        let mut silent = false;
        let mut dose: f64 = 0.076;
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--start" => {
                    let s = args.next().ok_or(HELP)?;
                    seed = if s == "cold" { None } else { Some(side(&s)?) };
                }
                "--stop" => stop = Some(side(&args.next().ok_or(HELP)?)?),
                "--after" => after = Some(args.next().ok_or(HELP)?.parse::<usize>()?),
                "--silent" => silent = true,
                "--dose" => dose = args.next().ok_or(HELP)?.parse()?,
                "--mix" | "--work" | "--join" => {
                    settings.push(flag);
                    settings.push(args.next().ok_or(HELP)?);
                }
                "--no-phase" | "--no-interface" | "--locked" | "--passive" | "--elastic"
                | "--refine" | "--grid" => settings.push(flag),
                _ => return Err(HELP.into()),
            }
        }
        if !(dose >= 0. && dose.is_finite())
            || (after.is_some() && stop.is_none())
            || after.is_some_and(|n| !(1..ROUNDS).contains(&n))
        {
            return Err(HELP.into());
        }
        Ok(Self {
            spec: Specimen::parse(settings.into_iter())?,
            seed,
            stop,
            after: after.unwrap_or(2),
            silent,
            dose,
        })
    }

    fn online(&self, i: usize, round: usize) -> bool {
        self.stop != Some(i) || round <= self.after
    }
}

fn footprint(t: Setup, side: usize, p: [usize; 2]) -> f64 {
    let [x, y] = point(t, side);
    let hat = |d: f64| (1. - d.abs() / (2. * t.scale as f64)).max(0.);
    hat(p[0] as f64 - x) * hat(p[1] as f64 - y)
}

// Read only from the laboratory after a round, including at a stopped site.
// These values are never available to either local emitter.
fn patch(space: &Space, t: Setup, side: usize) -> [f64; 2] {
    let [x, y] = point(t, side);
    let n = t.scale as f64;
    let near =
        |[i, j]: [usize; 2]| (i as f64 + 0.5 - x).abs() < n && (j as f64 + 0.5 - y).abs() < n;
    let phase = space
        .sheet()
        .phase_cells()
        .filter(|c| near(c.cell))
        .map(|c| c.disorder)
        .sum::<f64>();
    let free = space
        .sheet()
        .bond_cells()
        .filter(|c| near(c.cell))
        .map(|c| c.unbound())
        .sum::<f64>();
    [phase, free].map(|v| v / (4. * n * n))
}

fn run(trial: &Trial, out: &mut impl Write) -> Result<()> {
    let p = &trial.spec.protocol;
    let t = p.setup;
    let scale = t.scale as f64;
    let area = scale * scale;
    let mut space = Space::simulated(
        trial.spec.sheet()?,
        AetherConfig::default(),
        GAIN,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::microseconds((t.dt * 1e6).round() as i64),
    )?
    .with_material_attenuation();
    let floor = AetherConfig::default().min_amplitude;
    let end = t.ticks(32.)?;
    let mut pending = [0, 1].map(|i| trial.seed == Some(i));
    let mut work = 0.;
    writeln!(out, "{HEADER}")?;
    for round in 1..=ROUNDS {
        let time = space.sheet().tick() as f64 * t.dt;
        let before = [0, 1].map(|i| patch(&space, t, i)[0]);
        let online = [0, 1].map(|i| trial.online(i, round));
        let pulse = [0, 1].map(|i| online[i] && pending[i]);
        for (i, &local) in pulse.iter().enumerate() {
            if local {
                let n = space.rank() + 1;
                launch(&mut space, "service", n, t.work * area, |node| {
                    footprint(t, i, node)
                })?;
                work += t.work;
            }
        }
        // Identical periodic emission, with no address or retry.
        let (channel, id) = send(&mut space, t, None, round)?;
        work += PROBE_WORK;
        let mut stations = [None, None];
        let mut peak = before;
        let mut maximum: f64 = 0.;
        let mut decoded = [None; 2];
        let mut usable = online.map(|present| if present { 0. } else { -1. });
        for k in 0..=end {
            if k > 0 {
                space.advance()?;
            }
            for c in space.sheet().phase_cells() {
                maximum = maximum.max(c.disorder);
            }
            for i in 0..2 {
                peak[i] = peak[i].max(patch(&space, t, i)[0]);
                if online[i] && k == p.join {
                    stations[i] = Some(
                        space
                            .station(point(t, i), channel.clone())?
                            .with_exposure_threshold(trial.dose * scale)?,
                    );
                }
                let Some(station) = &mut stations[i] else {
                    continue;
                };
                if let Some(hit) = station.try_recv(&space)? {
                    if *hit.wave.id() != id
                        || hit.wave.channel() != &channel
                        || hit.wave.payload() != &serde_json::json!({"job":round})
                        || hit.wave.propagation_count() != 1
                        || hit.tick != space.sheet().tick()
                        || decoded[i].replace(k).is_some()
                    {
                        return Err("unexpected or repeated decode".into());
                    }
                }
                if space
                    .level_at(point(t, i), &channel, None)
                    .ok_or("station outside sheet")?
                    > floor
                {
                    usable[i] = station
                        .exposure(&space, &channel, None)
                        .ok_or("missing exposure")?
                        / scale;
                }
            }
        }
        let balance = space.sheet().balance();
        let error = balance.accounted_energy() / area - work;
        let heat = balance.generated.phase / area;
        for i in 0..2 {
            let [phase, free] = patch(&space, t, i);
            let temperature = 1.
                + space
                    .sheet()
                    .at(point(t, i))
                    .ok_or("missing patch")?
                    .temperature_rise;
            let instant = decoded[i].map_or(-1., |k| k as f64 * t.dt);
            writeln!(out,"{round},{time},{},{},{},{},{},{},{instant},{},{phase},{free},{temperature},{},{work},{error},{},{maximum},{heat}",
                ["A","B"][i],usize::from(online[i]),usize::from(pulse[i]),
                usize::from(pulse[i]) as f64*t.work,trial.dose,usable[i],before[i],space.rank(),peak[i])?;
        }
        // Each site can respond only to its own successful decode.
        // A round with zero or two decodes is not corrected.
        pending = decoded.map(|hit| !trial.silent && hit.is_some());
    }
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--help") {
        println!("{HELP}");
        return Ok(());
    }
    let trial = Trial::parse(std::env::args().skip(1))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    run(&trial, &mut out)?;
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(s: &str) -> Result<Trial> {
        Trial::parse(s.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn one_stop_only_and_no_targeted_requests() -> Result<()> {
        let t = parse("--start a --stop a --after 2")?;
        for round in 1..=ROUNDS {
            assert_eq!(t.online(0, round), round <= 2);
            assert!(t.online(1, round));
        }
        for bad in [
            "--stop all",
            "--after 2",
            "--stop b --after 5",
            "--a 3",
            "--dose NaN",
            "--stop a --after 0",
            "--mix 2",
            "--mix 0 --no-phase",
            "--join 33",
        ] {
            assert!(parse(bad).is_err());
        }
        Ok(())
    }
}
