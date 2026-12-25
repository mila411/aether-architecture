//! Paid readers on two incident characteristics. The contact has
//! access to velocities only. A Fourier representation integrates the
//! response to an unperturbed incoming train, including cold starts.
use crate::{
    crossing::power,
    loop_line::{incident, Shape, BIAS, CONTRAST},
    Result,
};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    Proportional,
    Quartic,
    Mixed,
    Calibrated,
}
#[derive(Clone, Copy, Debug)]
pub struct Ports {
    pub incident: f64,
    pub through: f64,
    pub absorbed: [f64; 2],
}

impl Tap {
    /// A static optical splitter. Each reservoir also loses power at
    /// the rate Q / tau on an independent outgoing line.
    pub fn ports(self, v: [f64; 2], fraction: f64) -> Result<Ports> {
        if !(0.0..=1.).contains(&fraction) || v.iter().any(|x| !x.is_finite() || x.abs() > 64.) {
            return Err("invalid reading or tap strength");
        }
        let [r, l] = v;
        let incident = power(v);
        let fourth = |x: f64| x * x * (x * x / 36.).min(1.);
        let absorbed = match self {
            Self::Proportional => [r * r / 2., l * l / 2.],
            Self::Quartic => [fourth(r), fourth(l)],
            Self::Mixed => {
                // One common mode, divided equally. The other mode
                // escapes. Do not pass its power into either store.
                let each = fourth((r + l) / 2.);
                [each, each]
            }
            Self::Calibrated => {
                // A deliberately tuned phase comparison. It sees
                // neither a shape label nor a clock nor a sign of D.
                let x = ((r + l).abs() / 2. - BIAS).clamp(-1., 1.);
                let d = ((r - l) / (2. * CONTRAST)).clamp(-1., 1.);
                let j = ((8. * x.powi(4) - 8. * x * x + 1.) * (2. * d * d - 1.)).clamp(-1., 1.);
                [incident * (1. + j) / 8., incident * (1. - j) / 8.]
            }
        }
        .map(|x| fraction * x);
        let through = incident - absorbed[0] - absorbed[1];
        Ok(Ports {
            incident,
            through,
            absorbed,
        })
    }
}

// Two harmonics in the velocity. The calibrated response reaches
// harmonic twelve. Thirty-two points integrate the coefficients exactly
// up to floating-point rounding, even with an unknown incident phase.
const DEGREE: usize = 12;
#[derive(Clone, Debug, Default)]
struct Spectrum {
    dc: f64,
    harmonics: [[f64; 2]; DEGREE],
}
impl Spectrum {
    fn add(&mut self, phase: f64, weighted: f64) {
        self.dc += weighted;
        for (i, [a, b]) in self.harmonics.iter_mut().enumerate() {
            let (s, c) = (phase * (i + 1) as f64).sin_cos();
            *a += 2. * weighted * c;
            *b += 2. * weighted * s;
        }
    }
    fn steady(&self, tau: f64, angle: f64) -> f64 {
        let mut value = self.dc;
        for (i, [a, b]) in self.harmonics.iter().enumerate() {
            let k = (i + 1) as f64;
            let y = k * tau;
            let (s, c) = (k * angle).sin_cos();
            value += ((a - y * b) * c + (b + y * a) * s) / (1. + y * y);
        }
        value
    }
    fn integral(&self, phase: f64, age: f64) -> f64 {
        let mut value = age * self.dc;
        for (i, [a, b]) in self.harmonics.iter().enumerate() {
            let k = (i + 1) as f64;
            let (s, c) = (k * (phase + age * 0.5)).sin_cos();
            value += 2. * (a * c + b * s) * (k * age * 0.5).sin() / k;
        }
        value
    }
}

#[derive(Clone, Debug)]
pub struct Train {
    tau: f64,
    incoming: Spectrum,
    pumps: [Spectrum; 2],
}
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// Present optical output powers, the only observable used for comparison.
    pub rates: [f64; 2],
    /// Energy audit from birth up to this reading.
    pub incident: f64,
    pub through: f64,
    pub stored: [f64; 2],
    pub radiated: [f64; 2],
}
impl Reading {
    pub fn gap(self) -> f64 {
        self.rates[0] - self.rates[1]
    }
}
impl Train {
    /// Evaluate a fresh installation on periodic prefilled lines. A
    /// finite line suffices up to the first return. Longer records use
    /// a longer preparation, with the corresponding incident energy.
    pub fn new(shape: Shape, contrast: f64, tap: Tap, fraction: f64, tau: f64) -> Result<Self> {
        if !(0.03125..=1024.).contains(&tau) {
            return Err("invalid relaxation time");
        }
        if tap == Tap::Calibrated && contrast.abs() > CONTRAST {
            return Err("outside calibrated polynomial range");
        }
        let mut line = Self {
            tau,
            incoming: Spectrum::default(),
            pumps: Default::default(),
        };
        for i in 0..32 {
            let phase = TAU * f64::from(i) / 32.;
            let z = tap.ports(incident(shape, contrast, phase)?, fraction)?;
            line.incoming.add(phase, z.incident / 32.);
            for (pump, v) in line.pumps.iter_mut().zip(z.absorbed) {
                pump.add(phase, v / 32.)
            }
        }
        Ok(line)
    }
    pub fn mean(&self) -> [f64; 2] {
        self.pumps.each_ref().map(|p| p.dc)
    }

    pub fn cold(&self, phase: f64, age: f64) -> Result<Reading> {
        if !(-TAU..=TAU).contains(&phase) || !(0.0..=8192.).contains(&age) {
            return Err("invalid initial phase or age");
        }
        let incident = self.incoming.integral(phase, age);
        let absorbed = self.pumps.each_ref().map(|p| p.integral(phase, age));
        let rates = self.pumps.each_ref().map(|p| {
            p.steady(self.tau, phase + age) - p.steady(self.tau, phase) * (-age / self.tau).exp()
        });
        let stored = rates.map(|x| x * self.tau);
        Ok(Reading {
            rates,
            incident,
            through: incident - absorbed[0] - absorbed[1],
            stored,
            radiated: [absorbed[0] - stored[0], absorbed[1] - stored[1]],
        })
    }
}
