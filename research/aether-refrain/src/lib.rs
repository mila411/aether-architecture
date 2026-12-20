#![forbid(unsafe_code)]
//! Refrain. A point at which light can leave a response to other light.
//! The material has no read, write, delay, match or clock operation.
//! Both signed fields are admitted at every contact, including darkness.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

mod diffusion;
mod relay;
pub use relay::{Delivery, Relay};
mod state;
pub use state::Intervention;

/// Signed amplitudes at two orthogonal ports. Energy is the squared norm.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    pub x: f64,
    pub y: f64,
}

impl Light {
    pub const DARK: Self = Self { x: 0., y: 0. };

    pub fn energy(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    // The same reciprocal junction opens the two arms and recombines them.
    fn split(self) -> Self {
        Self {
            x: (self.x + self.y) * FRAC_1_SQRT_2,
            y: (self.x - self.y) * FRAC_1_SQRT_2,
        }
    }
}

/// Fractions are energy fractions per contact. Contact is the time unit.
/// Frequencies cover the positive half-band of a real field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub modes: usize,
    /// Motion converted to heat.
    pub loss: f64,
    /// Heat exported to a bath.
    pub cooling: f64,
    /// Gain in the squared participation of a warm band.
    pub response: f64,
    /// Exchange between the incident wave and the collective displacement.
    pub exchange: f64,
    /// Upper frequency in units of half a turn per contact.
    pub band: f64,
    /// Deterministic displacement of each frequency within its own bin.
    pub detune: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            modes: 96,
            loss: 0.10,
            cooling: 1. / 4096.,
            response: 3.,
            exchange: 1.,
            band: 1.,
            detune: 0.,
        }
    }
}

impl Material {
    fn validate(self) -> Result<(), &'static str> {
        if !(1..=4096).contains(&self.modes)
            || ![
                self.loss,
                self.cooling,
                self.exchange,
                self.band,
                self.detune,
            ]
            .iter()
            .all(|v| (0.0..=1.).contains(v))
            || !(0.0..=1e6).contains(&self.response)
        {
            return Err("invalid material");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mode {
    q: f64,
    p: f64,
    heat: f64,
}
impl Mode {
    fn motion(self) -> f64 {
        self.q * self.q + self.p * self.p
    }
}

#[derive(Clone, Copy, Debug)]
struct Rotation {
    sin: f64,
    cos: f64,
}

/// Only the two populations of modes evolve. Rotations describe their
/// common material. Weights are scratch space, overwritten before any use.
#[derive(Clone, Debug)]
pub struct Medium {
    material: Material,
    arms: [Vec<Mode>; 2],
    rotations: Vec<Rotation>,
    weights: Vec<f64>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stock {
    pub motion: f64,
    pub heat: f64,
}

impl Stock {
    pub fn total(self) -> f64 {
        self.motion + self.heat
    }
}

/// Optical exit and a separate laboratory calorimeter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Exit {
    pub light: Light,
    pub cooled: f64,
}

impl Medium {
    pub fn new(material: Material) -> Result<Self, &'static str> {
        material.validate()?;
        let n = material.modes;
        let rotations = (0..n)
            .map(|i| {
                // A fixed irregular quadrature, independent of contact order.
                let offset = material.detune * 0.49 * ((i + 1) as f64 * 2.399963229728653).sin();
                let angle = PI * material.band * (i as f64 + 0.5 + offset) / n as f64;
                let (sin, cos) = angle.sin_cos();
                Rotation { sin, cos }
            })
            .collect();
        Ok(Self {
            material,
            arms: std::array::from_fn(|_| vec![Mode::default(); n]),
            rotations,
            weights: vec![0.; n],
        })
    }

    pub fn stock(&self) -> Stock {
        let mut stock = Stock::default();
        for m in self.arms.iter().flatten() {
            stock.motion += m.motion();
            stock.heat += m.heat;
        }
        stock
    }

    /// No event count, schedule or historical input is consulted.
    pub fn step(&mut self, input: Light) -> Result<Exit, &'static str> {
        if !(0.0..=1e6).contains(&input.energy()) {
            return Err("invalid or excessive incident energy");
        }
        Ok(self.contact(input))
    }

    fn contact(&mut self, input: Light) -> Exit {
        let inc = input.split();
        let mut output = Exit::default();
        for (arm, (u, out)) in self
            .arms
            .iter_mut()
            .zip([(inc.x, &mut output.light.x), (inc.y, &mut output.light.y)])
        {
            let (v, export) = scatter(self.material, &self.rotations, arm, &mut self.weights, u);
            *out = v;
            output.cooled += export;
        }
        output.light = output.light.split();
        output
    }
}

/// Contact is an orthogonal reflection in the plane formed by one
/// incident channel and the instantaneous bright displacement.
/// Motion perpendicular to that displacement is left alone.
fn scatter(
    law: Material,
    spin: &[Rotation],
    arm: &mut [Mode],
    weights: &mut [f64],
    input: f64,
) -> (f64, f64) {
    let mut norm = 0.;
    let mut overlap = 0.;
    let mut cooled = 0.;
    let gain = law.response * law.modes as f64;
    for (m, w) in arm.iter().zip(weights.iter_mut()) {
        let susceptibility = 1. + gain * m.heat;
        *w = susceptibility.sqrt();
        norm += susceptibility;
        overlap += *w * m.q;
        cooled += law.cooling * m.heat;
    }
    let scale = norm.sqrt().recip();
    let bright = overlap * scale;
    let s = law.exchange.sqrt();
    let c = (1. - law.exchange).sqrt();
    let output = s * bright - c * input;
    let change = (s * input + (c - 1.) * bright) * scale;
    let remain = (1. - law.loss).sqrt();
    for ((m, r), w) in arm.iter_mut().zip(spin).zip(weights.iter()) {
        m.q += change * w;
        m.heat = (1. - law.cooling) * m.heat + law.loss * m.motion();
        let (q, p) = (m.q, m.p);
        m.q = remain * (q * r.cos + p * r.sin);
        m.p = remain * (p * r.cos - q * r.sin);
    }
    (output, cooled)
}

/// A single flight cell between two separately exposed samples. The
/// first Y field pays for the next X input. All other exits stay outside.
#[derive(Clone, Debug)]
pub struct Tandem {
    first: Medium,
    second: Medium,
    in_flight: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Transit {
    pub first_x: f64,
    pub second: Light,
    pub cooled: f64,
}

impl Tandem {
    pub fn new(first: Medium, second: Medium) -> Self {
        Self {
            first,
            second,
            in_flight: 0.,
        }
    }

    pub fn energy(&self) -> f64 {
        self.first.stock().total() + self.in_flight * self.in_flight + self.second.stock().total()
    }

    pub fn step(&mut self, input: Light) -> Result<Transit, &'static str> {
        let a = self.first.step(input)?;
        let b = self.second.contact(Light {
            x: self.in_flight,
            y: 0.,
        });
        self.in_flight = a.light.y;
        Ok(Transit {
            first_x: a.light.x,
            second: b.light,
            cooled: a.cooled + b.cooled,
        })
    }
}

/// A terminal consumes the field. Only its energy reaches the discriminator.
/// Every sample is judged, including consecutive bright and late samples.
#[derive(Clone, Copy, Debug)]
pub struct Eye(f64);

impl Eye {
    pub fn new(threshold: f64) -> Result<Self, &'static str> {
        if threshold.is_finite() && threshold > 0. {
            Ok(Self(threshold))
        } else {
            Err("the receiver needs a finite positive threshold")
        }
    }
    pub fn sees(self, energy: f64) -> Result<bool, &'static str> {
        if !energy.is_finite() || energy < 0. {
            return Err("invalid optical receipt");
        }
        Ok(energy >= self.0)
    }
}
