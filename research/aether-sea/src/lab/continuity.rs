//! All timings, cuts, exposure selection and retrospective ordering are
//! laboratory operations. None enters a step as a particle or an identity.
use crate::{lab::replay, Check};
use aether_sea::continuity::{Drive, Island, Law, Light, Motion, Portion, Response};
use aether_sea::Result;
use std::f64::consts::{PI, TAU};

mod anatomy;
mod bare;
mod inherit;
mod location;
mod optics;
mod shape;
mod trials;
mod volume;

const FLOOR: f64 = 2.7;
const APERTURE: f64 = 0.32;
const RESOLUTION: f64 = 1e-5;
const PARENT: f64 = 8.75;
const FIRST_PAIR: f64 = 11.;
const END: f64 = 32.;
// The replay needs only these measured tables. The trial-level data
// and other controls remain available separately for verification.
const TABLES: &[&str] = &[
    "continuity/lineage",
    "continuity/inherit",
    "continuity/profiles",
    "continuity/flow",
    "continuity/exchange",
    "continuity/limits",
    "continuity/volume",
    "continuity/radiation",
    "continuity/location",
    "continuity/local_grid",
    "continuity/timing",
    "continuity/sight",
    "continuity/scores",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum History {
    Quiet,
    Forward,
    Reverse,
    Focus,
    Spread,
}
use History::*;

impl History {
    const ALL: [Self; 5] = [Quiet, Forward, Reverse, Focus, Spread];
    fn name(self) -> &'static str {
        match self {
            Quiet => "quiet",
            Forward => "forward",
            Reverse => "reverse",
            Focus => "focus",
            Spread => "spread",
        }
    }
    fn parse(s: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|h| h.name() == s)
            .ok_or("expected quiet, forward, reverse, focus or spread")
    }
    fn drive(self, t: f64, gain: f64, [a, b, c, d]: [f64; 4]) -> Drive {
        let s = if (a..b).contains(&t) {
            gain
        } else if (c..d).contains(&t) {
            -gain
        } else {
            0.
        };
        match self {
            Quiet => Drive::default(),
            Forward | Reverse => Drive {
                twist: if self == Forward { 2. * s } else { -2. * s },
                focus: 0.,
            },
            Focus | Spread => Drive {
                focus: if self == Focus { s } else { -s },
                twist: 0.,
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Setup {
    law: Law,
    order: usize,
    rate: usize,
    samples: usize,
    floor: f64,
    phase: f64,
    seed: f64,
    gain: f64,
    windows: [f64; 4],
    late_twist: f64,
    history: History,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            law: Law::delayed(),
            order: 48,
            rate: 200,
            samples: 256,
            floor: FLOOR,
            phase: 0.,
            seed: 0.01,
            gain: 1.,
            late_twist: 0.,
            windows: [7.25, 7.5, 8.5, PARENT],
            history: Quiet,
        }
    }
}

impl Setup {
    fn start(self) -> Result<Run> {
        let field = Motion::ripple(self.order, self.law, self.seed, self.phase)?;
        Ok(Run {
            setup: self,
            field,
            step: 0,
        })
    }
}

struct Run {
    setup: Setup,
    field: Motion,
    step: usize,
}

impl Run {
    fn time(&self) -> f64 {
        self.step as f64 / self.setup.rate as f64
    }

    /// Histories use half-open intervals and exactly aligned step counts.
    fn advance(&mut self, time: f64, audits: &mut [Portion]) -> Result {
        let rate = self.setup.rate as f64;
        let end = (time * rate).round();
        if !(0. ..=160.).contains(&time)
            || end < self.step as f64
            || (end - time * rate).abs() > 1e-8
        {
            return Err("invalid or unaligned laboratory time");
        }
        while self.step < end as usize {
            let mut drive =
                self.setup
                    .history
                    .drive(self.time(), self.setup.gain, self.setup.windows);
            if (10.75..11.).contains(&self.time()) {
                drive.twist += self.setup.late_twist;
            }
            let flow = self.field.step(1. / rate, drive)?;
            for audit in &mut *audits {
                audit.follow(flow)?;
            }
            self.step += 1;
        }
        Ok(())
    }

    fn to(&mut self, time: f64) -> Result {
        self.advance(time, &mut [])
    }

    fn offset(&self, x: f64) -> f64 {
        (x - self.field.mean_phase() + PI).rem_euclid(TAU) - PI
    }

    /// The two columns in laboratory tables refer to the current offsets
    /// from Z1. This convention is recomputed for every frame.
    fn arcs(&self) -> Result<Vec<Island>> {
        let mut arcs = self.field.islands(self.setup.floor, self.setup.samples)?;
        arcs.sort_by(|a, b| {
            self.offset(a.midpoint())
                .total_cmp(&self.offset(b.midpoint()))
        });
        Ok(arcs)
    }

    fn eyes(&self) -> Result<Vec<Light>> {
        self.arcs()?
            .iter()
            .map(|a| self.field.light(a, APERTURE))
            .collect()
    }
}

fn value(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.12}")).unwrap_or_default()
}

pub fn run(args: &[String]) -> Check {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    match words.as_slice() {
        ["life"] => anatomy::life()?,
        ["profiles"] => anatomy::profiles()?,
        [] | ["bare"] => bare::bare()?,
        ["mist"] => bare::mist()?,
        ["shape"] => shape::run()?,
        ["inherit"] => inherit::run()?,
        ["emit", seed, band] => inherit::emit(seed, band)?,
        ["recall"] => inherit::recall()?,
        ["lineage"] => bare::lineage()?,
        ["record", past, port, rest @ ..] if rest.len() <= 1 => {
            bare::record(past, port, rest.first().copied())?
        }
        ["flow"] => anatomy::flow()?,
        ["exchange"] => anatomy::exchange()?,
        ["conditions"] => anatomy::conditions()?,
        ["limits"] => anatomy::limits()?,
        ["volume"] => volume::run()?,
        ["sight"] => optics::sight()?,
        ["location"] => location::run()?,
        ["local_grid"] => volume::location()?,
        ["radiation"] => optics::radiation()?,
        ["timing"] => optics::timing()?,
        ["cuts"] => optics::cuts()?,
        ["trace", port, rest @ ..] if rest.len() <= 2 => optics::trace(port, rest)?,
        ["listen", rest @ ..] if rest.len() <= 1 => optics::listen(rest.first().copied())?,
        ["blind"] => trials::run(false)?,
        ["scores"] => trials::run(true)?,
        ["report", rest @ ..] if rest.len() <= 1 => replay::compile(
            rest.first().copied().unwrap_or("docs"),
            include_str!("continuity/observatory.html"),
            TABLES,
            |p, n| replay::table(p, n, None),
        )?,
        _ => return Err("unknown continuity trial or arguments, see sea help".into()),
    }
    Ok(())
}
