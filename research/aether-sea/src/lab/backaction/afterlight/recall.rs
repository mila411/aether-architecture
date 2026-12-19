//! Exercise an autonomous optical return. Laboratory time only labels
//! observation rows and bounds the run. An input is a spatial preparation.
use super::{hosts, written, Check, Law, Medium, Prep, Result, TAU};
use crate::lab::replay;
use aether_sea::continuity::local::{
    afterlight::recall::{
        Bench, Body, Clock, Flow, Lamp, Material, Mount, Packet, Port, Status, Tape,
    },
    Cell,
};
mod chain;
mod histories;
mod leak;
mod probes;
mod reader;
mod source;
mod world;

const UNIT: f64 = 0.05;
const RATE: usize = 240;
const HORIZON: usize = 10;
const GRIDS: [(usize, usize); 4] = [(120, 2), (240, 1), (240, 2), (480, 1)];
const RECORD: &str = "b1,b2,b3,b4,b5,b6,b7,b8";

fn mark(step: Option<usize>) -> String {
    step.map_or_else(String::new, |k| k.to_string())
}
fn tape(values: Option<Tape>) -> String {
    values.map_or_else(
        || ",".repeat(7),
        |a| a.map(|v| format!("{v:.16e}")).join(","),
    )
}

/// Neither the contact distances nor the optical imbalances go into
/// the material law. The guide has one free-streaming cell per dt.
#[derive(Clone, Copy)]
struct Scene {
    kind: &'static str,
    material: Material,
    prefix: f64,
    first: f64,
    next: f64,
    gap: f64,
    cycles: f64,
    phase: f64,
    power: i32,
    bias: [f64; 2],
    axis: usize,
}

impl Scene {
    fn train() -> Self {
        Self {
            kind: "cue",
            material: Material::default(),
            prefix: 0.25,
            first: 1.,
            next: 0.08,
            gap: 1.,
            cycles: 4.,
            phase: 0.,
            power: 4,
            bias: [0.; 2],
            axis: 1,
        }
    }
    fn dark() -> Self {
        Self {
            kind: "dark",
            material: Material {
                turns: [4., 4.25],
                ..Material::default()
            },
            first: 0.5,
            next: 0.5,
            gap: 0.125,
            cycles: 0.,
            ..Self::train()
        }
    }

    fn guide(self, rate: usize) -> Result<Vec<Packet>> {
        let cells = |gap: f64| -> Result<usize> {
            let steps = gap * rate as f64;
            if (steps - steps.round()).abs() > 4. * f64::EPSILON * steps.abs()
                || !(1. ..=8. * rate as f64).contains(&steps)
            {
                return Err("off-grid or overlapping packets");
            }
            Ok(steps.round() as usize)
        };
        let packet = |axis, energy, bias: f64| {
            Packet::new(
                axis,
                [0.5 * energy * (1. + bias), 0.5 * energy * (1. - bias)],
            )
        };
        let first = cells(self.prefix)?;
        let next = first + cells(self.gap)?;
        let train = self.kind == "cue";
        let len = if train { 2 * rate } else { 1 };
        let mut line = vec![Packet::default(); next + len];
        line[first] = packet(0, self.first, self.bias[0])?;
        let profile = |k: usize| {
            if !train || self.cycles == 0. {
                1.
            } else {
                let x = self.cycles * (k as f64 + 0.5) / rate as f64 + self.phase;
                (1. + (TAU * x).cos()).powi(self.power)
            }
        };
        let norm = (0..len).map(profile).sum::<f64>();
        for (k, slot) in line[next..].iter_mut().enumerate() {
            *slot = packet(self.axis, self.next * profile(k) / norm, self.bias[1])?;
        }
        Ok(line)
    }
}

fn named(name: &str) -> Result<Scene> {
    let a = Scene::train();
    let b = Scene::dark();
    Ok(match name {
        "cue" => a,
        "opposite" => Scene { phase: 0.5, ..a },
        "steady" => Scene { cycles: 0., ..a },
        "alone" => Scene { next: 0., ..a },
        "weak" => Scene { first: 0., ..a },
        "detuned" => Scene { cycles: 5., ..a },
        "dark" => b,
        "one" => Scene {
            first: 1.,
            next: 0.,
            ..b
        },
        "equal" => Scene {
            material: Material::default(),
            ..b
        },
        "separate" => Scene {
            material: Material {
                port: Port::Separate,
                ..b.material
            },
            ..b
        },
        "early" => Scene { gap: 0.25, ..b },
        "damped" => Scene {
            material: Material {
                loss: 0.2,
                ..b.material
            },
            ..b
        },
        "empty" => Scene {
            first: 0.,
            next: 0.,
            ..b
        },
        _ => return Err("unknown recall preparation"),
    })
}

const NAMES: [&str; 13] = [
    "cue", "opposite", "steady", "alone", "weak", "detuned", "dark", "one", "equal", "separate",
    "early", "damped", "empty",
];

pub fn run(args: &[String]) -> Check {
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["report", rest @ ..] if rest.len() <= 1 => replay::compile(
            rest.first().copied().unwrap_or("docs"),
            include_str!("recall/observatory.html"),
            &[
                "recall/chain",
                "recall/leak",
                "recall/course",
                "recall/source",
                "recall/spectra",
                "recall/world",
                "recall/histories",
                "recall/twins",
                "recall/scores",
                "recall/library",
            ],
            |p, name| {
                if name != "recall/course" {
                    return replay::table(p, name, None);
                }
                let full = replay::bounded(p, name, None, 3_000_000)?;
                let mut cut = String::from("case,step,p1,p2,projection,return,emitted\n");
                for line in full.lines().skip(1) {
                    let v = line.split(',').collect::<Vec<_>>();
                    if v.len() != 12 {
                        return Err("invalid mechanical trace".into());
                    }
                    if v[1].parse::<usize>()? <= RATE * 4 {
                        cut.push_str(&[v[0], v[1], v[4], v[6], v[7], v[8], v[9]].join(","));
                        cut.push('\n');
                    }
                }
                Ok(cut)
            },
        )?,
        ["read"] => reader::read("8", "exact")?,
        ["read", digits] => reader::read(digits, "exact")?,
        ["read", digits, rule] => reader::read(digits, rule)?,
        ["calibrate"] => reader::calibrate("docs/recall/histories.csv".as_ref())?,
        ["calibrate", file] => reader::calibrate(file.as_ref())?,
        ["scores"] => reader::scores("docs/recall".as_ref())?,
        ["scores", root] => reader::scores(root.as_ref())?,
        ["source"] => source::survey()?,
        ["course"] => source::course()?,
        ["chain"] => chain::survey()?,
        ["leak"] => leak::survey()?,
        ["spectra"] => probes::spectra()?,
        ["twins"] => probes::twins()?,
        ["histories"] => histories::table(None)?,
        ["histories", group] => histories::table(Some(group))?,
        ["past", a, b] => histories::measure(a, b, "base")?,
        ["past", a, b, group] => histories::measure(a, b, group)?,
        ["world"] => world::survey(false)?,
        ["timeline"] => world::survey(true)?,
        ["measure", name] => world::measure(named(name)?)?,
        _ => return Err("see sea help for recall commands".into()),
    }
    Ok(())
}
