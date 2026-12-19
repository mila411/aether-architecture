//! Shared, deterministic input protocol for the material and Wave tests.
//! All source profiles end before x = 6. No receiver is consulted here.
use super::plastic::{Result, Setup};
use aether_optics::{Annealing, BondExchange, ElasticSheet};

pub const HELP: &str =
    "[--a N | --b N | --idle T | --heat D | --heat-a D | --heat-b D | --read] ... \
[--every T] [--work W] [--period T] [--grid] [--refine] [--activation Q] \
[--shear-memory K] [--area-memory K] [--no-anneal | --elastic] [--no-compression] \
[--repair T | --locked] [--cohesion H] [--mechanical K] [--optical K] [--no-bonds] \
[--surface H] [--passive] [--noise K --seed S] [--join T]";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Flash(usize),
    Heat(f64, Option<usize>),
    Wait(usize),
    Read,
}

#[derive(Clone, Debug)]
pub struct Protocol {
    pub setup: Setup,
    pub recovery: Option<Annealing>,
    pub bonds: Option<BondExchange>,
    pub steps: Vec<Step>,
    pub join: usize,
    pub count: usize,
}

impl Protocol {
    pub fn parse(args: impl Iterator<Item = String>) -> Result<Self> {
        let mut args = args;
        let mut t = Setup {
            compact: true,
            ..Setup::default()
        };
        let mut anneal = Annealing {
            shear_memory: 0.025,
            area_memory: 0.025,
            activation: 5.,
        };
        let mut network = BondExchange {
            mechanical: 0.10,
            optical: 0.8,
            cohesion: 0.0003,
            rate: 1. / 120.,
            activation: 5.,
        };
        let (mut fixed, mut bare, mut locked) = (false, false, false);
        let (mut params, mut spring_params) = (false, false);
        let (mut repair, mut area) = (false, false);
        let mut input = Vec::new();
        let mut period = None;
        let mut join = 6.;
        let mut count = 0;
        while let Some(flag) = args.next() {
            let mut value = || -> Result<f64> {
                Ok(args
                    .next()
                    .ok_or_else(|| format!("missing argument for {flag}"))?
                    .parse()?)
            };
            match flag.as_str() {
                "--a" | "--b" => {
                    let n: usize = args.next().ok_or("expected pulse count")?.parse()?;
                    if n == 0 || n > 512 - count {
                        return Err("expected 1..512 pulses in total".into());
                    }
                    let side = usize::from(flag == "--b");
                    input.extend(std::iter::repeat_n((Step::Flash(side), 0.), n));
                    count += n;
                }
                "--heat" | "--heat-a" | "--heat-b" => {
                    let rise = value()?;
                    if !(rise.is_finite() && rise >= 0.) {
                        return Err("invalid heat pulse".into());
                    }
                    let side = (flag != "--heat").then_some(usize::from(flag == "--heat-b"));
                    input.push((Step::Heat(rise, side), 0.));
                }
                "--idle" => input.push((Step::Wait(0), value()?)),
                "--read" => input.push((Step::Read, 0.)),
                "--every" => period = Some(value()?),
                "--join" => join = value()?,
                "--no-anneal" => fixed = true,
                "--no-compression" => t.compact = false,
                "--activation" => {
                    let x = value()?;
                    if !(x.is_finite() && x >= 0.) {
                        return Err("invalid activation energy".into());
                    }
                    anneal.activation = x;
                    network.activation = x;
                }
                "--shear-memory" => {
                    anneal.shear_memory = value()?;
                    params = true;
                }
                "--area-memory" => {
                    area = true;
                    anneal.area_memory = value()?;
                    params = true;
                }
                "--no-bonds" => bare = true,
                "--locked" => locked = true,
                "--mechanical" => {
                    network.mechanical = value()?;
                    spring_params = true;
                }
                "--optical" => {
                    network.optical = value()?;
                    spring_params = true;
                }
                "--cohesion" => {
                    network.cohesion = value()?;
                    spring_params = true;
                }
                "--repair" => {
                    let time = value()?;
                    if !(time > 0. && time.is_finite() && time.recip().is_finite()) {
                        return Err("expected a finite positive recovery time".into());
                    }
                    repair = true;
                    network.rate = time.recip();
                    spring_params = true;
                }
                "--work"
                | "--period"
                | "--grid"
                | "--refine"
                | "--yield"
                | "--tau"
                | "--time"
                | "--onset"
                | "--limit"
                | "--lambda"
                | "--eta"
                | "--elastic"
                | "--surface"
                | "--noise"
                | "--seed"
                | "--no-expansion"
                | "--constant-modulus"
                | "--constant-viscosity"
                | "--passive"
                | "--relax"
                | "--transverse" => t.option(&flag, &mut args, &mut Vec::new())?,
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        if t.elastic {
            t.compact = false;
            fixed = true;
        }
        if !t.compact {
            anneal.area_memory = 0.;
        }
        if (fixed && params)
            || (bare && (locked || spring_params))
            || (locked && repair)
            || (!t.compact && area)
        {
            return Err("incompatible material settings".into());
        }
        if locked {
            network.rate = 0.;
        }
        let join = t.ticks(join)?;
        if join > t.ticks(32.)? {
            return Err("join outside the reading window".into());
        }
        t.schedule(Vec::new())?;
        let pulse = t.ticks(t.period)?;
        let every = period.map(|p| t.ticks(p)).transpose()?;
        if every == Some(0) {
            return Err("sampling period must be positive".into());
        }
        let mut steps = Vec::new();
        let mut clock = 0;
        let mut readings = 0;
        for (action, time) in input {
            if !matches!(action, Step::Wait(_)) {
                steps.push(action);
                if action == Step::Read {
                    readings += 1;
                }
            }
            // A train reserves the whole interval after its last pulse.
            // Concatenating trains neither double-fires nor inserts a gap.
            let mut left = if matches!(action, Step::Flash(_)) {
                pulse
            } else {
                t.ticks(time)?
            };
            if left + clock > t.ticks(7200.)? {
                return Err("protocol too long".into());
            }
            while left > 0 {
                let n = every.map_or(left, |k| left.min(k - clock % k));
                steps.push(Step::Wait(n));
                left -= n;
                clock += n;
                if every.is_some_and(|k| clock.is_multiple_of(k)) {
                    steps.push(Step::Read);
                    readings += 1;
                }
                if readings > 2048 {
                    return Err("too many observations".into());
                }
            }
        }
        if readings > 2048 {
            return Err("too many observations".into());
        }
        if steps.last() != Some(&Step::Read) {
            steps.push(Step::Read);
        }
        steps.dedup_by(|a, b| *a == Step::Read && *b == Step::Read);
        Ok(Self {
            setup: t,
            steps,
            join,
            count,
            recovery: (!fixed).then_some(anneal),
            bonds: (!bare).then_some(network),
        })
    }

    pub fn medium<const N: usize>(&self) -> Result<ElasticSheet<N>> {
        let mut sheet = self.setup.medium()?;
        if let Some(r) = self.recovery {
            sheet = sheet.with_annealing(r)?;
        }
        if let Some(b) = self.bonds {
            sheet = sheet.with_bond_exchange(BondExchange {
                rate: b.rate / self.setup.scale as f64,
                ..b
            })?;
        }
        Ok(sheet)
    }
}

// Heat a spatial strip or the whole sheet. The supplied quantity is the
// peak temperature rise. The caller accounts for the actual energy.
pub fn heating(t: Setup, rise: f64, side: Option<usize>, y: usize) -> f64 {
    rise * side.map_or(1., |i| {
        let offset = y as f64 / t.scale as f64 - super::medium::Y[i];
        (-0.5 * (offset / 2.).powi(2)).exp()
    })
}
