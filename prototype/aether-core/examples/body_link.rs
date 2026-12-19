//! Paired counterfactuals. The source has no route, feedback or retries.
//! A service can emit a result only from a request it decoded locally.
//! The last period collects replies without introducing a sixth request.
#[allow(dead_code)]
#[path = "thermal/anneal.rs"]
mod anneal;
#[path = "thermal/body.rs"]
mod body;
#[allow(dead_code)]
#[path = "thermal/frames.rs"]
mod frames;
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/phase.rs"]
mod phase;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;

use aether_core::{AetherConfig, SpatialAether, Station, Wave};
use body::{hat, patch, Experiment};
use chrono::{DateTime, TimeDelta, Utc};
use medium::{GAIN, PROBE_WORK};
use plastic::{beam, Result};
use serde_json::json;
use std::io::{self, Write};
use uuid::Uuid;

const HELP: &str = "body_link [--layout serial|parallel] [--stop a|b] [--after 1..4] \
[--start a|b] [--fraction F] [--join T] [--quiet] [--launched] [--branch control|halt|gone]";
const HEADER:&str="background,round,station,fault_site,after,online,present,pulse,reply,returned,request,fraction,absorbed,usable,decoded,body_rise,body_heat,body_absorbed,supplied,released,host_rise,ring_rise,area,disorder,mass,removed,input_work,error,rank";
const ROUNDS: usize = 5;
const PERIOD: f64 = 32.;
const NAMES: [&str; 2] = ["A", "B"];
const BRANCHES: [&str; 3] = ["control", "halt", "gone"];
// At most one start pulse, five requests, ten independent responses.
type Space = SpatialAether<16>;

struct Trial {
    exp: Experiment,
    sites: [[usize; 2]; 2],
    start: Option<usize>,
    stop: usize,
    after: usize,
    fraction: f64,
    quiet: bool,
    // Move the cut from just before the reply to just after emission,
    // without shifting the clock or the new request.
    launched: bool,
    branch: Option<String>,
}

impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let (mut start, mut stop, mut after, mut quiet, mut branch) = (None, 0, 2, false, None);
        let mut fraction: f64 = 0.01;
        let mut launched = false;
        let mut sites = [[10, 7], [16, 7]];
        let mut settings = vec!["--join".to_string(), "0".to_string()];
        let side = |p: Option<String>| match p.as_deref() {
            Some("a") => Ok(0),
            Some("b") => Ok(1),
            _ => Err(HELP),
        };
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--start" => start = Some(side(args.next())?),
                "--stop" => stop = side(args.next())?,
                "--after" => after = args.next().ok_or(HELP)?.parse()?,
                "--fraction" => fraction = args.next().ok_or(HELP)?.parse()?,
                "--quiet" => quiet = true,
                "--launched" => launched = true,
                "--layout" => {
                    sites = match args.next().as_deref() {
                        Some("serial") => [[10, 7], [16, 7]],
                        Some("parallel") => [[19, 4], [19, 10]],
                        _ => return Err(HELP.into()),
                    }
                }
                "--branch" => branch = Some(args.next().ok_or(HELP)?),
                _ => settings.push(arg),
            }
        }
        if !(0.0..=1.).contains(&fraction)
            || !(1..ROUNDS).contains(&after)
            || branch.as_deref().is_some_and(|b| !BRANCHES.contains(&b))
        {
            return Err(HELP.into());
        }
        let exp = Experiment::parse(settings.into_iter())?;
        let scale = exp.setup().scale;
        Ok(Self {
            exp,
            sites: sites.map(|p| p.map(|v| v * scale)),
            start,
            stop,
            after,
            fraction,
            quiet,
            launched,
            branch,
        })
    }
}

// Only in this local fixture. Normal Wave builders still choose fresh
// UUIDs. Even a different ID can change the last bit of the unit vector's
// norm. Reuse the same bytes across runs, never an identity across jobs.
// Three slots per job: one request and the two possible local answers.
fn fixture(wave: Wave, job: u64, source: usize) -> Result<Wave> {
    let slot = 3 * u128::from(job) + source as u128;
    let mut wire = serde_json::to_value(wave)?;
    wire["id"] = json!(Uuid::from_u128(slot));
    Ok(serde_json::from_value(wire)?)
}

// The only data carried at a service across a period boundary.
#[derive(Clone, Copy)]
struct Job {
    id: Uuid,
    value: u64,
}

impl Job {
    fn read(frame: &Wave) -> Result<Self> {
        Ok(Self {
            id: *frame.id(),
            value: frame.payload()["n"].as_u64().ok_or("invalid request")?,
        })
    }

    fn answer(self, at: DateTime<Utc>, i: usize) -> Result<Wave> {
        let wave = Wave::builder(format!("reply.{}.{}", self.value, NAMES[i]))
            .timestamp(at)
            .payload(json!({"request":self.id,"square":self.value*self.value,"site":NAMES[i]}))
            .build();
        fixture(wave, self.value, i + 1)
    }
}

#[derive(Clone, Copy)]
struct Emissions {
    emitted: [bool; 2],
    answers: [Option<Uuid>; 2],
}

struct History {
    space: Space,
    waiting: [Option<Job>; 2],
    online: [bool; 2],
    input: f64,
    removed: f64,
}

impl History {
    fn fork(&self, t: &Trial, label: &str) -> Result<Self> {
        let mut copy = Self {
            space: self.space.fork_simulation()?,
            ..*self
        };
        if label != "control" {
            copy.online[t.stop] = false;
            copy.waiting[t.stop] = None;
        }
        if label == "gone" {
            let before = copy.space.sheet().balance();
            let b = copy.space.remove_body(t.sites[t.stop])?;
            let now = copy.space.sheet().balance();
            if (before.energy() - now.energy() - b.energy()).abs() > 1e-10
                || (before.mass - now.mass - b.body.mass).abs() > 1e-9
            {
                return Err("extraction budget mismatch".into());
            }
            copy.removed = b.energy() / (t.exp.setup().scale.pow(2) as f64);
        }
        Ok(copy)
    }

    fn respond(&mut self, trial: &Trial, round: usize) -> Result<Emissions> {
        let t = trial.exp.setup();
        let s = t.scale as f64;
        let area = s * s;
        let space = &mut self.space;
        let now = space.now();
        let mut emitted = [false; 2];
        let mut answers = [None, None];
        for i in 0..2 {
            if !self.online[i] {
                continue;
            }
            let wave = if round == 1 && trial.start == Some(i) {
                let flash = Wave::builder("startup.flash")
                    .timestamp(now)
                    .payload(json!({"start":true}))
                    .build();
                fixture(flash, 0, i + 1)?
            } else if let Some(job) = self.waiting[i].filter(|_| !trial.quiet) {
                let wave = job.answer(now, i)?;
                answers[i] = Some(*wave.id());
                wave
            } else {
                continue;
            };
            let site = trial.sites[i];
            space.heat_body(site, trial.exp.heat * area)?;
            frames::emit_work(space, wave, t.work * area, |p| hat(t, site, p))?;
            self.input += t.work + trial.exp.heat;
            emitted[i] = true;
        }

        Ok(Emissions { emitted, answers })
    }

    fn round(
        &mut self,
        trial: &Trial,
        round: usize,
        requests: &[Wave],
        launched: Option<Emissions>,
    ) -> Result<[String; 2]> {
        let Emissions { emitted, answers } = match launched {
            Some(pulses) => pulses,
            None => self.respond(trial, round)?,
        };
        let t = trial.exp.setup();
        let s = t.scale as f64;
        let area = s * s;
        let space = &mut self.space;
        let now = space.now();
        // Identical frames and illumination in each branch, whether
        // or not any of the earlier requests returned a result.
        let request = requests.get(round - 1);
        let incoming = PROBE_WORK * area;
        if let Some(wave) = request {
            if wave.timestamp() != &now {
                return Err("request clock drift".into());
            }
            frames::emit_work(space, wave.clone(), incoming, |[x, y]| {
                beam(x as f64 / s, y as f64 / s, None)
            })?;
            self.input += PROBE_WORK;
        }
        let mut results = space.station([3. * s, 7. * s], format!("reply.{}.*", round - 1))?;
        let mut readers: [Option<Station>; 2] = [None, None];
        let mut pending = [None; 2];
        let mut decoded = [-1.; 2];
        let mut returned = [-1.; 2];
        let mut usable = self
            .online
            .map(|on| if on && request.is_some() { 0. } else { -1. });
        let mut absorbed = [0.; 2];
        let floor = AetherConfig::default().min_amplitude;
        for k in 0..=t.ticks(PERIOD)? {
            if k > 0 {
                space.advance()?;
            }
            let time = k as f64 * t.dt;
            if round > 1 {
                while let Some(hit) = results.try_recv(space)? {
                    let i = answers
                        .iter()
                        .position(|id| *id == Some(*hit.wave.id()))
                        .ok_or("unexpected reply")?;
                    let original = &requests[round - 2];
                    let expected =
                        json!({"request":original.id(),"square":(round-1).pow(2),"site":NAMES[i]});
                    if hit.wave.payload() != &expected
                        || hit.wave.propagation_count() != 1
                        || hit.tick != space.sheet().tick()
                        || returned[i] >= 0.
                    {
                        return Err("wrong or repeated result".into());
                    }
                    returned[i] = PERIOD + time;
                }
            }
            let Some(wave) = request else {
                continue;
            };
            for i in 0..2 {
                let site = trial.sites[i];
                if k > 0 {
                    // A calorimeter may keep recording while its service
                    // is down. This value never drives the other station.
                    absorbed[i] += space
                        .body_absorbed(site, wave.channel(), None)
                        .unwrap_or(0.)
                        / incoming;
                }
                if self.online[i] && k == trial.exp.specimen.protocol.join {
                    readers[i] = Some(
                        space
                            .body_station(site, wave.channel().clone())?
                            .with_absorbed_energy_threshold(trial.fraction * incoming)?,
                    );
                }
                let Some(r) = &mut readers[i] else {
                    continue;
                };
                if let Some(hit) = r.try_recv(space)? {
                    if hit.wave.id() != wave.id()
                        || hit.wave.channel() != wave.channel()
                        || hit.wave.payload() != wave.payload()
                        || hit.wave.propagation_count() != 1
                        || hit.tick != space.sheet().tick()
                        || pending[i].is_some()
                    {
                        return Err("wrong or repeated request".into());
                    }
                    pending[i] = Some(Job::read(&hit.wave)?);
                    decoded[i] = time;
                }
                let pos = space
                    .sheet()
                    .node_position(site[0], site[1])
                    .ok_or("missing anchor")?;
                if space
                    .level_at(pos, wave.channel(), None)
                    .ok_or("missing sample")?
                    > floor
                {
                    usable[i] = r
                        .exposure(space, wave.channel(), None)
                        .ok_or("missing exposure")?
                        / incoming;
                }
            }
        }
        self.waiting = pending;
        let h = space.sheet().balance();
        let error = h.accounted_energy() / area + self.removed - self.input;
        Ok([0, 1].map(|i| {
            let p = patch(space.sheet(), trial.sites[i], t);
            let b = space.sheet().body(trial.sites[i]);
            let flag = usize::from;
            let mut row = format!(
                "{round},{},{},{},{},{},{},{},{},{}",
                NAMES[i],
                flag(i == trial.stop),
                trial.after,
                flag(self.online[i]),
                flag(b.is_some()),
                flag(emitted[i]),
                flag(answers[i].is_some()),
                returned[i],
                flag(request.is_some()),
            );
            use std::fmt::Write as _;
            for value in [
                trial.fraction,
                absorbed[i],
                usable[i],
                decoded[i],
                b.map_or(0., |b| b.thermal.temperature_rise()),
                b.map_or(0., |b| b.thermal.energy / area),
                b.map_or(0., |b| b.absorbed / area),
                b.map_or(0., |b| b.supplied / area),
                b.map_or(0., |b| b.released / area),
                p.rise,
                p.ring,
                p.area,
                p.disorder,
                h.mass / area,
                self.removed,
                self.input,
                error,
            ] {
                write!(row, ",{value}").expect("string write");
            }
            write!(row, ",{}", space.rank()).expect("string write");
            row
        }))
    }
}

fn run(t: Trial, out: &mut impl Write) -> Result<()> {
    let dt = t.exp.setup().dt;
    let start = DateTime::<Utc>::UNIX_EPOCH;
    let space = Space::simulated(
        t.exp.sheet(&t.sites)?,
        AetherConfig::default(),
        GAIN,
        start,
        TimeDelta::microseconds((dt * 1e6).round() as i64),
    )?
    .with_material_attenuation();
    let mut history = History {
        space,
        waiting: [None; 2],
        online: [true; 2],
        input: 0.,
        removed: 0.,
    };
    let requests: Vec<_> = (1..=ROUNDS)
        .map(|n| {
            let at = start + TimeDelta::seconds((n - 1) as i64 * PERIOD as i64);
            let wave = Wave::builder(format!("request.{n}"))
                .timestamp(at)
                .payload(json!({"n":n}))
                .build();
            fixture(wave, n as u64, 0)
        })
        .collect::<Result<_>>()?;
    let mut prefix = Vec::new();
    for n in 1..=t.after {
        prefix.extend(history.round(&t, n, &requests, None)?);
    }
    // When moving the cut past the emission, even the actual reply ID
    // and its wavefront are part of the common history, before extraction.
    let launched = if t.launched {
        Some(history.respond(&t, t.after + 1)?)
    } else {
        None
    };
    writeln!(out, "{HEADER}")?;
    for label in BRANCHES {
        if t.branch.as_ref().is_some_and(|b| b != label) {
            continue;
        }
        let mut branch = history.fork(&t, label)?;
        for row in &prefix {
            writeln!(out, "{label},{row}")?;
        }
        let mut before_cut = launched;
        for n in t.after + 1..=ROUNDS + 1 {
            for row in branch.round(&t, n, &requests, before_cut.take())? {
                writeln!(out, "{label},{row}")?;
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().any(|arg| arg == "--help") {
        println!("{HELP} {}", body::OPTIONS);
        return Ok(());
    }
    let trial = Trial::parse(std::env::args().skip(1))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    run(trial, &mut out)?;
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paired_runs_use_identical_frames_and_distinct_jobs() -> Result<()> {
        let now = DateTime::<Utc>::UNIX_EPOCH;
        let mut ids = std::collections::HashSet::new();
        for n in 1..=ROUNDS as u64 {
            let wave = || {
                fixture(
                    Wave::builder("request")
                        .timestamp(now)
                        .payload(json!({"n":n}))
                        .build(),
                    n,
                    0,
                )
            };
            let job = Job::read(&wave()?)?;
            assert!(ids.insert(job.id));
            for i in 0..2 {
                let a = job.answer(now, i)?;
                let b = Job::read(&wave()?)?.answer(now, i)?;
                assert_eq!(serde_json::to_vec(&a)?, serde_json::to_vec(&b)?);
                assert!(ids.insert(*a.id()));
            }
        }
        Ok(())
    }

    #[test]
    fn protocol_has_no_recipient_or_retry_option() -> Result<()> {
        let parse = |s: &str| Trial::parse(s.split_whitespace().map(str::to_string));
        let trial = parse("")?;
        assert_eq!(trial.sites, [[10, 7], [16, 7]]);
        assert_eq!(trial.fraction, 0.01);
        assert_eq!(trial.exp.specimen.protocol.join, 0);
        for bad in [
            "--destination b",
            "--retry 1",
            "--after 5",
            "--after 0",
            "--join 33",
            "--fraction NaN",
            "--branch retry",
            "--mass -1",
            "--start both",
            "--layout square",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        Ok(())
    }
}
