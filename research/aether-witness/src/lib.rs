#![forbid(unsafe_code)]
//! A local reader whose *only* input is mechanical contact. The bench
//! can inspect the transfer after the fact. No record returns to the law.
pub mod bench;
pub mod carriage;
pub mod flyback;
pub mod hand;
pub mod pointer;
#[path = "../../aether-harp/src/split.rs"]
pub mod split;

use aether_harp::{Lamp, Reading, Result};
pub use carriage::Carriage;
pub use flyback::Flyback;
pub use hand::{Hand, Rub};
pub use pointer::{Catch, Pointer, Shape, Travel};
use split::Wheels;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Motion {
    pub x: f64,
    pub v: f64,
}
impl Motion {
    pub fn energy(self, m: f64, k: f64) -> f64 {
        0.5 * (m * self.v * self.v + k * self.x * self.x)
    }
    /// Exact segment for a linear spring around a fixed equilibrium.
    /// Use 2 sin²(u/2) to resolve a small motion close to the seat.
    fn arc(self, omega: f64, centre: f64, h: f64) -> Self {
        let u = h * omega;
        let (s, c) = u.sin_cos();
        let d = centre - self.x;
        Motion {
            x: self.x + (self.v / omega * s + 2. * d * (0.5 * u).sin().powi(2)),
            v: self.v * c + d * omega * s,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Transfer {
    /// Heat of all frictional and inelastic contacts on this interval.
    pub heat: f64,
    /// Independent signed work by the two shafts, including contact heat.
    pub work: [f64; 2],
    /// Diagnostics local to this interval, never fed into the next one.
    pub throw: Option<f64>,
    pub impact: Option<Impact>,
    pub stopped: [Option<f64>; 2],
    pub seated: [bool; 2],
}

#[derive(Debug, Clone, Copy)]
pub struct Impact {
    pub at: Catch,
    /// Time since the beginning of this mechanical interval, for the lab.
    pub offset: f64,
    /// Energy dissipated by one pointer, excluding its retained strain.
    pub heat: f64,
}

pub trait Load {
    fn energy(&self) -> f64;
    /// The pair of speeds here are the two moving shafts, not samples
    /// available to a downstream client. Changing them changes the lamp.
    fn advance(&mut self, shafts: &mut [f64; 2], h: f64) -> Result<Transfer>;
}

#[derive(Clone, Copy, Debug)]
pub struct LampEnd<L> {
    pub wheels: Wheels,
    pub load: L,
}

impl<L: Load> LampEnd<L> {
    pub fn new(initial: Lamp, load: L) -> Self {
        Self {
            wheels: Wheels::launch(initial),
            load,
        }
    }
    pub fn energy(&self) -> f64 {
        self.wheels.energy() + self.load.energy()
    }
    /// Harp tests its optical clutch again on every illuminated plane,
    /// including after an observer has emptied a shaft.
    pub fn absorb(&mut self, plane: &Reading, n: usize) -> Result<f64> {
        self.wheels.receive(plane, n)
    }
    pub fn move_for(&mut self, h: f64) -> Result<Transfer> {
        if !(h > 0. && h <= 0.125) {
            return Err("mechanical interval outside (0,1/8]");
        }
        let mut pair = [self.wheels.reference, self.wheels.moving];
        let r = self.load.advance(&mut pair, h)?;
        if pair.into_iter().any(|s| !(s >= 0. && s.is_finite())) {
            return Err("invalid shaft motion");
        }
        [self.wheels.reference, self.wheels.moving] = pair;
        Ok(r)
    }
    pub fn step(&mut self, plane: &Reading, n: usize) -> Result<Transfer> {
        self.absorb(plane, n)?;
        self.move_for(1. / n as f64)
    }
}
