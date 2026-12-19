//! Common receiver geometry and quadrature for the plasticity and
//! annealing experiments. See ../docs/notes/PLASTICITY.md and ../docs/notes/ANNEALING.md.
use super::{
    medium::{EDGE, GAIN, PROBE_WORK, Y},
    plastic::{Result, Setup},
};
use aether_optics::{ElasticSheet, FrozenOptics, LightProbes};
use std::io::Write;
const X: [usize; 4] = [7, 11, 15, EDGE];
pub const READ_TIME: f64 = 32.;
pub const PROBES: &str = "background,input,half_a,half_b,band_a,band_b,peak_a,peak_b,at_a,at_b,\
x7_a,x7_b,x11_a,x11_b,x15_a,x15_b,x19_a,x19_b";

#[derive(Clone, Copy, Default)]
pub struct Reading {
    half: [f64; 2],
    band: [f64; 2],
    peak: [f64; 2],
    at: [f64; 2],
    exposure: [[f64; 2]; 4],
}

impl Reading {
    pub fn row(self, out: &mut impl Write) -> Result<()> {
        for v in self
            .half
            .into_iter()
            .chain(self.band)
            .chain(self.peak)
            .chain(self.at)
            .chain(self.exposure.into_iter().flatten())
        {
            write!(out, ",{v}")?;
        }
        writeln!(out)?;
        Ok(())
    }
}

pub trait Pulses<const M: usize> {
    fn advance(&mut self) -> Result<()>;
    fn rates(&self, point: [f64; 2]) -> Option<[f64; M]>;
    fn power(&self, x: usize, y: usize) -> Option<[f64; M]>;
}

impl<const M: usize, const N: usize> Pulses<M> for (ElasticSheet<N>, LightProbes<M>) {
    fn advance(&mut self) -> Result<()> {
        Ok(self.1.advance(&mut self.0)?)
    }
    fn rates(&self, point: [f64; 2]) -> Option<[f64; M]> {
        Some(self.1.at(&self.0, point)?.rate)
    }
    fn power(&self, x: usize, y: usize) -> Option<[f64; M]> {
        self.1.absorption_power(&self.0, x, y)
    }
}

impl<const M: usize> Pulses<M> for FrozenOptics<M> {
    fn advance(&mut self) -> Result<()> {
        Ok(self.advance()?)
    }
    fn rates(&self, point: [f64; 2]) -> Option<[f64; M]> {
        Some(self.at(point)?.rate)
    }
    fn power(&self, x: usize, y: usize) -> Option<[f64; M]> {
        self.absorption_power(x, y)
    }
}

pub fn measure<const M: usize>(
    t: Setup,
    light: &mut impl Pulses<M>,
    join: usize,
) -> Result<[Reading; M]> {
    let scale = t.scale;
    let s = scale as f64;
    let work = PROBE_WORK * s * s;
    let mut r = [Reading::default(); M];
    let end = t.ticks(READ_TIME)?;
    for k in 0..=end {
        if k != 0 {
            light.advance()?;
        }
        let dt = t.dt * if k == 0 || k == end { 0.5 } else { 1. };
        for (line, x) in X.into_iter().enumerate() {
            for (side, y) in Y.into_iter().enumerate() {
                let rates = light
                    .rates([x as f64 * s, y * s])
                    .ok_or("station outside sheet")?;
                for (p, rate) in r.iter_mut().zip(rates) {
                    let level = rate.abs() / GAIN;
                    p.exposure[line][side] += dt * level * level;
                    if k >= join && x == EDGE && level > p.peak[side] {
                        p.peak[side] = level;
                        p.at[side] = k as f64 * t.dt;
                    }
                }
            }
        }
        for y in 0..=14 * scale {
            let mut absorbed = [0.; M];
            for x in EDGE * scale..=24 * scale {
                let power = light.power(x, y).ok_or("missing absorber")?;
                for (total, v) in absorbed.iter_mut().zip(power) {
                    *total += v * (s * dt) / work;
                }
            }
            for (side, center) in [4, 10].into_iter().enumerate() {
                let distance = y.abs_diff(center * scale);
                let band = if distance < 2 * scale {
                    1.
                } else if distance == 2 * scale {
                    0.5
                } else {
                    0.
                };
                let half = if y == 7 * scale {
                    0.5
                } else if (y < 7 * scale) == (side == 0) {
                    1.
                } else {
                    0.
                };
                for (p, v) in r.iter_mut().zip(absorbed) {
                    p.half[side] += v * half;
                    p.band[side] += v * band;
                }
            }
        }
    }
    Ok(r)
}
