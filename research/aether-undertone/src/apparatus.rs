//! External apparatus. Sites and links never import this module.
//! The period, exposure, illumination and release times are supplied.
use super::Material;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

pub const EXPOSURE: usize = 328;
pub const SPAN: usize = 65_536;
pub const PERIOD: usize = 30;
pub const FIELD: f64 = 15. / 8.;
pub const PEAK: f64 = 3. / 128.;
pub const WINDOW: usize = 64 * PERIOD;

pub fn specimen() -> Material {
    Material {
        sites: 12,
        loss: 1. / 64.,
        left: 0.25,
        ..Default::default()
    }
}

pub fn lamp() -> [f64; PERIOD] {
    std::array::from_fn(|k| PEAK * (TAU * (k as f64 / PERIOD as f64)).sin())
}

pub fn single_lamp() -> [f64; PERIOD] {
    lamp().map(|x| x * FRAC_1_SQRT_2)
}

/// Passive, one-way optical path with an independent input at its far end.
/// Only light in flight occupies the delay. Splitting happens at arrival.
#[derive(Clone, Debug)]
pub struct Guide {
    path: Vec<f64>,
    cursor: usize,
    t: f64,
    r: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Junction {
    pub input: f64,
    pub rejected: f64,
}

impl Guide {
    pub fn new(delay: usize, transmission: f64) -> Result<Self, &'static str> {
        if !(1..=4096).contains(&delay) || !(0.0..=1.).contains(&transmission) {
            return Err("need delay 1..4096 and field transmission in [0, 1]");
        }
        Ok(Self {
            path: vec![0.; delay],
            cursor: 0,
            t: transmission,
            r: (1. - transmission * transmission).sqrt(),
        })
    }

    pub fn couple(&mut self, emitted: f64, local: f64) -> Result<Junction, &'static str> {
        if ![emitted, local].into_iter().all(|x| x.abs() <= 500.) {
            return Err("invalid guide input");
        }
        let old = std::mem::replace(&mut self.path[self.cursor], emitted);
        self.cursor = (self.cursor + 1) % self.path.len();
        Ok(Junction {
            input: self.t * old + self.r * local,
            rejected: self.r * old - self.t * local,
        })
    }

    pub fn energy(&self) -> f64 {
        self.path.iter().map(|x| x * x).sum()
    }
}

/// Integrals over two intervals of a reflected beam. Observational only.
/// The caller supplies zero-based offsets in a SPAN-contact record.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reading {
    pub earlier: f64,
    pub last: f64,
    pub earlier_in: f64,
    pub last_in: f64,
}

impl Reading {
    pub fn collect(&mut self, k: usize, input: f64, output: f64) {
        if (SPAN - 5 * WINDOW..SPAN - 4 * WINDOW).contains(&k) {
            self.earlier_in += input * input;
            self.earlier += output * output;
        }
        if (SPAN - WINDOW..SPAN).contains(&k) {
            self.last_in += input * input;
            self.last += output * output;
        }
    }

    pub fn fractions(&self) -> Option<[f64; 2]> {
        (self.earlier_in > 0. && self.last_in > 0.)
            .then(|| [self.earlier / self.earlier_in, self.last / self.last_in])
    }
}
