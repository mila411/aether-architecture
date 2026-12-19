//! Compare reference frames using the same passive reader for a moving
//! square, a material loop and an independent continuum comparison.
use super::{harbour, law, num, Check};
use aether_sea::{
    instruments::{optical_period, Dials},
    Law, Turn,
};

mod mobile;
mod report;
mod smooth;
mod square;

pub(super) fn elastic() -> Law {
    Law {
        light: law().shear.unwrap().speed(),
        opacity: 0.,
        coupling: 0.,
        ..Law::default().conservative()
    }
}

// Uniform circular motion is a solution before the optical launch.
// Use the same initial hand as in the original 'paradox ring' trial.
pub(super) fn hand(k: Law) -> Turn {
    let radius = 0.12;
    let omega = (1. - 2. * k.depth * radius * radius).sqrt();
    Turn {
        n: [radius, 0., 0., 0., (1. - radius * radius).sqrt()],
        p: [0., radius * omega, 0., 0., 0.],
    }
}

const AMPLITUDE: f64 = 1e-6;
const FLOOR: f64 = 1e-10;
const COLUMNS: &str = "plus_turns,minus_turns,asymmetry";

fn periods(d: &Dials) -> [Option<f64>; 3] {
    let a = optical_period(&d.a, FLOOR).ok();
    let b = optical_period(&d.b, FLOOR).ok();
    [a, b, a.zip(b).map(|(x, y)| (y - x) / (x + y))]
}

fn marks(d: &Dials) -> String {
    periods(d).map(num).join(",")
}

pub fn run(args: &[String]) -> Check {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    match words.as_slice() {
        [] | ["grid"] => square::grid(),
        ["slide"] => square::slide(),
        ["body"] => harbour::body(),
        ["report"] => report::compile("docs"),
        ["report", docs] => report::compile(docs),
        ["figure"] => report::figure("docs"),
        ["figure", docs] => report::figure(docs),
        ["strips"] => square::strips(),
        ["surface"] => harbour::surface(),
        ["grains"] => mobile::grains(),
        ["signals"] => mobile::signals(),
        ["free"] => mobile::free(),
        ["order"] => mobile::order(),
        ["relays"] => mobile::relays(),
        ["clocks"] => mobile::clocks(),
        ["waits"] => mobile::waits(),
        ["balance"] => mobile::balance(),
        ["ensemble"] => mobile::ensemble(),
        ["continuous"] => smooth::experiment(),
        ["recurrence"] => mobile::recurrence(),
        ["trace", args @ ..] if args.len() <= 1 => mobile::trace(args),
        _ => Err("invalid frames experiment (see sea help)".into()),
    }
}
