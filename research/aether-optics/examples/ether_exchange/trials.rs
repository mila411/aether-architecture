//! Balanced held-out pairs. An integer index selects a deterministic list
//! of independent nuisance settings. Nothing here reaches the reader.
use super::world::{Lamp, LAMPS};

pub const OLD: f64 = 0.9;
pub use super::judge::VARIATIONS as PROBES;

pub fn reference(k: usize) -> [Lamp; 2] {
    let mut lamps = LAMPS;
    if k == 0 {
        return lamps;
    }
    let variable = (k - 1) / 2;
    let sign = if k % 2 == 1 { -1. } else { 1. };
    let lamp = &mut lamps[variable % 2];
    match variable / 2 {
        0 => lamp.angle *= 1. + sign * 0.01,
        1 => lamp.width *= 1. + sign * 0.01,
        2 => lamp.alarm += sign * 0.025,
        3 => lamp.skew += sign * 0.025,
        _ => unreachable!(),
    }
    lamps
}

// Base-b radical inverses, independent of any library RNG.
fn choice(mut i: usize, base: usize) -> f64 {
    let mut scale = 1.;
    let mut x = 0.;
    while i != 0 {
        scale /= base as f64;
        x += scale * (i % base) as f64;
        i /= base;
    }
    2. * x - 1.
}
pub fn offsets(index: usize) -> [f64; 8] {
    [2, 3, 5, 7, 11, 13, 17, 19].map(|b| choice(index + 21, b))
}

pub fn sample(group: &str, index: usize) -> [Lamp; 2] {
    let mut lamps = LAMPS;
    let [gain, size, when, shift] = match group {
        "dim" => [0.0001, 0., 0., 0.],
        "gain" => [0.05, 0., 0., 0.],
        "strong" => [0.25, 0., 0., 0.],
        "width" => [0.05, 0.008, 0., 0.],
        "time" => [0.05, 0., 0.035, 0.],
        "loose" => [0.05, 0.008, 0.035, 0.025],
        _ => unreachable!(),
    };
    let delta = offsets(index);
    for k in 0..2 {
        lamps[k].angle *= 1. + gain * delta[k];
        lamps[k].width *= 1. + size * delta[k + 2];
        lamps[k].alarm += when * delta[k + 4];
        lamps[k].skew += shift * delta[k + 6];
    }
    lamps
}
