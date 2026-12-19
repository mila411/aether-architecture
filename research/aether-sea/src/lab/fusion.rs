//! Two phase-selective exposures followed by autonomous evolution.
//! The writer knows the orientation of the initial disturbance. The field
//! sees only a conservative displacement. The reader gets three numbers.
use crate::{lab::replay, Check};
use aether_sea::{
    continuity::{Drive, Inertial, Law, Light, Motion, Passage, Portion, Relaxation, Response},
    Result,
};
use std::f64::consts::{PI, TAU};

mod anatomy;
mod field;
pub(super) mod grid;
mod optics;
use field::*;

const TABLES: &[&str] = &[
    "fusion/course",
    "fusion/profiles",
    "fusion/transport",
    "fusion/traces",
    "fusion/scores",
    "fusion/scan",
    "fusion/trigger",
    "fusion/episodes",
    "fusion/futures",
    "fusion/control",
    "fusion/refinement",
];
const FIRST: f64 = 7.5;
const LAST: f64 = 8.5;
const FUSED: f64 = 10.65;
const APERTURE: f64 = 0.32;
const AIM: f64 = 0.85;
const GATE: f64 = 2.5;
pub(super) const ALL: [&str; 9] = ["00", "+0", "-0", "0+", "0-", "++", "+-", "-+", "--"];

#[derive(Clone, Copy)]
struct Setup {
    law: Law,
    response: Relaxation,
    order: usize,
    rate: usize,
    scan: usize,
    phase: f64,
    seed: f64,
    pulse: f64,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            law: Law {
                response: Response::Constant,
                ..Law::default()
            },
            response: Relaxation::default(),
            order: 48,
            rate: 200,
            scan: 256,
            phase: 0.,
            seed: 0.01,
            pulse: 0.08,
        }
    }
}
impl Setup {
    fn fine(self) -> Self {
        Self {
            order: 64,
            rate: 400,
            scan: 512,
            ..self
        }
    }
    fn start(self, code: &str) -> Result<Run> {
        let field = Motion::ripple(self.order, self.law, self.seed, self.phase)?;
        Ok(Run {
            cfg: self,
            system: Medium::new(self, field, [0.; 2])?,
            tick: 0,
            write: signs(code)?,
        })
    }
}

pub(super) fn signs(code: &str) -> Result<[f64; 2]> {
    if !ALL.contains(&code) {
        return Err("use one of +, - or 0 for each beam, e.g. +-");
    }
    Ok([code.as_bytes()[0], code.as_bytes()[1]].map(|x| match x {
        b'+' => 1.,
        b'-' => -1.,
        _ => 0.,
    }))
}

fn opt(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.12}")).unwrap_or_default()
}

pub fn run(args: &[String]) -> Check {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    match words.as_slice() {
        [] | ["course"] => field::course(false)?,
        ["profiles"] => field::course(true)?,
        ["scan"] => anatomy::scan()?,
        ["transport"] => anatomy::transport()?,
        ["check"] => anatomy::check()?,
        ["grid"] => grid::run()?,
        ["control"] => optics::control::run(false)?,
        ["control", "refine"] => optics::control::run(true)?,
        ["cuts"] => anatomy::cuts()?,
        ["traces"] => optics::traces()?,
        ["trigger"] => optics::trigger::run()?,
        ["effects"] => optics::effects()?,
        ["episodes"] => anatomy::episodes()?,
        ["futures"] => anatomy::futures()?,
        ["measure", code, moment] => optics::measure(code, moment)?,
        ["read", options @ ..] => optics::read(options)?,
        ["trials"] | ["scores"] => optics::trials(words[0] == "scores")?,
        ["report", rest @ ..] if rest.len() <= 1 => replay::compile(
            rest.first().copied().unwrap_or("docs"),
            include_str!("fusion/observatory.html"),
            TABLES,
            |p, n| {
                let data = replay::table(p, n, None)?;
                if n != "fusion/futures" {
                    return Ok(data);
                }
                // The counterfactuals in the replay concern the opposed
                // history only. The other controls remain in the full file.
                let mut page = String::new();
                for (i, line) in data.lines().enumerate() {
                    if i == 0 || line.starts_with("+-,") {
                        page.push_str(line);
                        page.push('\n');
                    }
                }
                Ok(page)
            },
        )?,
        _ => return Err("unknown fusion trial or arguments, see sea help".into()),
    }
    Ok(())
}
