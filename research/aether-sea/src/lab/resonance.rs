//! Offers and answer keys live here, outside the two-body law.
use crate::{lab::replay, Check};
use aether_sea::origin::resonance::{Grain, Imprint, Law, Meeting};
use aether_sea::prepare::draw;
use aether_sea::Result;

mod double;
mod free;
mod memory;
mod readout;
mod space;
mod twins;

const N: usize = 24;
const UNITS: u16 = 4;
type Pair = [usize; 2];

// Calibrated on the first 32 preparations only.
fn matched_law() -> Law {
    Law {
        gain: 1.08,
        threshold: 0.30,
        selective: false,
        ..Law::default()
    }
}

fn meet(pool: &mut [Grain], pair: Pair, law: Law) -> Result<Meeting> {
    let [a, b] = pool
        .get_disjoint_mut(pair)
        .map_err(|_| "invalid laboratory pair")?;
    law.meet(a, b)
}

fn pick(seed: &mut u64, n: usize) -> usize {
    ((draw(seed) + 0.5) * n as f64) as usize
}

// Uniform distinct handles, with no access to the medium or any past.
fn next(seed: &mut u64, n: usize) -> Pair {
    let a = pick(seed, n);
    let b = pick(seed, n - 1);
    [a, b + usize::from(b >= a)]
}

fn shuffle(seed: &mut u64, ids: &mut [usize]) {
    for i in (1..ids.len()).rev() {
        ids.swap(i, pick(seed, i + 1));
    }
}

pub fn run(args: &[String]) -> Check {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    match words.as_slice() {
        [] | ["memory"] => memory::matched()?,
        ["stream"] => memory::stream()?,
        ["space"] => space::persistence()?,
        ["pulse"] => space::pulse(false)?,
        ["indirect"] => space::pulse(true)?,
        ["double"] => double::run()?,
        ["free"] => free::run()?,
        ["compare"] => readout::compare()?,
        ["report", rest @ ..] if rest.len() <= 1 => replay::compile(
            rest.first().copied().unwrap_or("docs"),
            include_str!("resonance/observatory.html"),
            &[
                "resonance/witness",
                "resonance/remnant",
                "resonance/duration",
                "resonance/runout",
                "resonance/memory",
                "resonance/stream",
                "resonance/space",
                "resonance/pulse",
                "resonance/indirect",
                "resonance/twins",
                "resonance/double",
                "resonance/free",
                "resonance/gain",
            ],
            |path, name| replay::table(path, name, None),
        )?,
        ["twins"] => twins::trials()?,
        ["gain"] => twins::gain()?,
        ["duration"] => twins::duration()?,
        ["runout"] => twins::runout()?,
        [case @ ("witness" | "remnant"), rest @ ..] if rest.len() <= 1 => {
            twins::witness(rest.first().copied(), None, *case == "remnant")?
        }
        ["trace", side, "remnant", rest @ ..] if rest.len() <= 1 => {
            twins::witness(rest.first().copied(), Some(side), true)?
        }
        ["trace", side, rest @ ..] if rest.len() <= 1 => {
            twins::witness(rest.first().copied(), Some(side), false)?
        }
        _ => return Err("unknown resonance trial or arguments, see sea help".into()),
    }
    Ok(())
}
