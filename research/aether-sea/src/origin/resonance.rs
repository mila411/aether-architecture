//! Two-body dynamics with no handles, addresses or persistent ports.
//!
//! Where [super::Cloud] stores a partner, each particle here retains only
//! a superposition of damped mechanical modes. All particles use the same
//! spectrum. No mode is allocated to a particle, pair or occurrence.
//!
//! ```
//! use aether_sea::origin::resonance::{Grain, Law};
//! let mut left = Grain::new(3)?;
//! let mut right = left.clone();
//! let law = Law::default();
//! assert_eq!(left.overlap(&right).in_phase, 0.);
//! law.meet(&mut left, &mut right)?;
//! assert!(left.overlap(&right).in_phase > 0.);
//! # Ok::<(), &'static str>(())
//! ```
use super::{excite, light, rotation, Device, Exposure, Optics, PULSE};
use crate::Result;
use std::f64::consts::TAU;

const MODES: usize = 6;
const KICK: f64 = 0.002;
const FLOOR: f64 = KICK * KICK * 0.2;
const LEAK: f64 = 0.025;

/// Which vibration is left at the two ends of an encounter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Imprint {
    /// Both grains receive the same coherent mean of the two motions.
    Shared,
    /// Control with only a grain's own motion.
    Own,
    /// Leave no new vibration.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub imprint: Imprint,
    /// Amplitude retained in a full encounter, from zero to one inclusive.
    pub retention: f64,
    /// Couple the strength of contact to the pre-contact overlap.
    pub selective: bool,
    /// Enable light for everyone, regardless of observer status.
    pub light: bool,
    /// Small-signal gain and forcing of a local, saturating mode.
    pub gain: f64,
    pub drive: f64,
    /// Absolute amplitude required to release a second probe at a crest.
    pub threshold: f64,
    /// Hold the paid displacement on its first crossing until a crest.
    /// Otherwise test only the instantaneous amplitude at the crest.
    pub latch: bool,
}

impl Default for Law {
    fn default() -> Self {
        Self {
            imprint: Imprint::Shared,
            retention: 0.9,
            selective: true,
            light: true,
            gain: 1.16,
            drive: 0.22,
            threshold: 0.72,
            latch: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mode(f64, f64);

impl Mode {
    fn norm(self) -> f64 {
        self.0 * self.0 + self.1 * self.1
    }
    fn rotate(self, phase: f64, keep: f64) -> Self {
        let (s, c) = phase.sin_cos();
        Self(
            keep * (self.0 * c - self.1 * s),
            keep * (self.1 * c + self.0 * s),
        )
    }
}

type Wake = [Mode; MODES];

fn power(wake: &Wake) -> f64 {
    wake.iter().map(|m| m.norm()).sum()
}

/// Simultaneously rotating both ends of a harmonic leaves this unchanged.
/// Inner product and signed phase difference, regularised near silence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlap {
    pub in_phase: f64,
    pub quadrature: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Source {
    #[default]
    Quiet,
    /// A first blue flash excites a mechanically driven shutter.
    Primed(f64),
    Spent,
}

/// All persistent state. Moving this value or copying it creates no
/// reference to any world, other grain, event log or random number stream.
#[derive(Clone, Debug, PartialEq)]
pub struct Grain {
    free: u16,
    spin: f64,
    angle: f64,
    swept: f64,
    reserve: f64,
    wake: Wake,
    source: Source,
    lamp: Optics,
}

/// External readout for conservation tests and matched controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Balance {
    pub free: f64,
    pub spin: f64,
    pub kinetic: f64,
    pub reserve: f64,
    pub vibration: f64,
    pub shutter: f64,
    pub fuel: f64,
    pub light: f64,
    pub heat: f64,
}

impl Balance {
    pub fn total(self) -> f64 {
        self.free
            + self.kinetic
            + self.reserve
            + self.vibration
            + self.shutter
            + self.fuel
            + self.light
            + self.heat
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meeting {
    /// Measured before changing either endpoint.
    pub overlap: Overlap,
    pub load: f64,
    /// Fraction transferred by the optical exchange for one lit input.
    /// With two lit inputs the outgoing field also includes interference.
    pub transmission: f64,
    /// Optical energy absorbed by each endpoint in this contact, even in darkness.
    pub absorbed: [f64; 2],
    /// Local shutter amplitudes just before any emission or discharge.
    pub shutter: [f64; 2],
    pub flashes: [Option<Exposure>; 2],
}

impl Grain {
    pub fn new(units: u16) -> Result<Self> {
        if !(1..=256).contains(&units) {
            return Err("expected 1..256 units per grain");
        }
        Ok(Self {
            free: units,
            spin: 0.,
            angle: 0.,
            swept: 0.,
            reserve: 0.,
            wake: [Mode::default(); MODES],
            source: Source::Quiet,
            lamp: Optics::default(),
        })
    }

    pub fn overlap(&self, other: &Self) -> Overlap {
        let mut dot = 0.;
        let mut cross = 0.;
        for (&Mode(x, y), &Mode(u, v)) in self.wake.iter().zip(&other.wake) {
            dot += x * u + y * v;
            cross += x * v - y * u;
        }
        let d = ((FLOOR + power(&self.wake)) * (FLOOR + power(&other.wake))).sqrt();
        Overlap {
            in_phase: (dot / d).clamp(-1., 1.),
            quadrature: (cross / d).clamp(-1., 1.),
        }
    }

    /// Zero only the hidden mechanical vibrations, debiting them to heat.
    /// This is an explicit intervention, never an automatic reset.
    pub fn relax(&mut self) {
        self.lamp.heat += power(&self.wake);
        self.wake = [Mode::default(); MODES];
    }

    /// True once further contacts can no longer supply a new angular kick.
    pub fn saturated(&self) -> bool {
        self.free == 0
    }

    /// Laboratory equality test for the fields, detectors and sources,
    /// excluding the heat bath and mechanical shutter.
    pub fn same_optics(&self, other: &Self) -> bool {
        self.lamp.same_signal(&other.lamp)
    }

    pub fn hand(&self) -> [f64; 2] {
        [self.spin, self.angle]
    }

    pub fn shutter(&self) -> f64 {
        if let Source::Primed(x) = self.source {
            x
        } else {
            0.
        }
    }

    pub fn balance(&self) -> Balance {
        Balance {
            free: 0.5 * f64::from(self.free),
            spin: self.spin,
            kinetic: 0.5 * self.spin * self.spin,
            reserve: self.reserve,
            vibration: power(&self.wake),
            shutter: (self.shutter() * PULSE).powi(2),
            fuel: self.lamp.fuel,
            light: self.lamp.energy(),
            heat: self.lamp.heat,
        }
    }

    fn capture(&mut self) {
        self.free -= 1;
        self.lamp.fuel += 0.125;
        self.reserve += 0.125;
    }

    fn turn(&mut self, load: f64) -> (f64, bool) {
        let delta = rotation(self.spin, load);
        self.angle = (self.angle + delta).rem_euclid(TAU);
        if self.free == 0 {
            self.swept += delta.abs();
            if self.swept >= 3. * TAU {
                self.swept -= TAU;
                return (delta, true);
            }
        }
        (delta, false)
    }

    // Free rotation of the surviving vibration, followed by coherent
    // local forcing. Pay for the cross term as well as the new amplitude.
    fn ring(&mut self, delta: f64, keep: f64, drive: Wake) {
        let old = power(&self.wake);
        let mut after = self.wake;
        for (k, (m, kick)) in self.wake.iter_mut().zip(drive).enumerate() {
            *m = m.rotate(0.08 * (k + 1) as f64 * delta, keep);
            after[k] = Mode(m.0 + kick.0, m.1 + kick.1);
        }
        let residual = power(&self.wake);
        self.lamp.heat += (old - residual).max(0.);
        let cost = power(&after) - residual;
        if self.reserve >= cost {
            self.reserve -= cost;
            self.wake = after;
        }
    }

    fn respond(
        &mut self,
        law: Law,
        lag: f64,
        load: f64,
        ready: bool,
        crest: bool,
    ) -> (f64, f64, Option<Exposure>) {
        let x = self.shutter();
        if matches!(self.source, Source::Primed(_)) && (!law.latch || x.abs() < law.threshold) {
            // The gain acts over an encounter. Its work comes from the
            // finite mechanical reserve. Both signs can open the shutter.
            let next = x + load * ((law.gain * x + law.drive * lag).tanh() - x);
            let work = (next * next - x * x) * PULSE * PULSE;
            if work <= self.reserve {
                self.reserve -= work;
                self.source = Source::Primed(next);
            }
        }
        let sample = self.shutter();
        let again = sample.abs() >= law.threshold;
        let device = if !law.light {
            Device::Dark
        } else if again {
            Device::Repeat
        } else {
            Device::Natural.local(self.spin)
        };
        let loss = self.lamp.sample(ready, device, self.spin);
        let Some(e) = crest.then(|| self.lamp.emit(device)).flatten() else {
            return (sample, loss, None);
        };
        if e.sent[1] > 0. {
            self.source = if again {
                self.lamp.heat += (self.shutter() * PULSE).powi(2);
                Source::Spent
            } else {
                Source::Primed(0.)
            };
        }
        (sample, loss, Some(e))
    }
}

fn forcing(angle: f64, load: f64) -> Wake {
    let h = KICK * load / (MODES as f64).sqrt();
    std::array::from_fn(|k| {
        let (s, c) = ((k + 1) as f64 * angle).sin_cos();
        Mode(h * c, h * s)
    })
}

impl Law {
    fn validate(self) -> Result {
        let valid = (0.0..=1.0).contains(&self.retention)
            && (0.0..=4.0).contains(&self.gain)
            && (0.0..=4.0).contains(&self.drive)
            && 0.0 < self.threshold
            && self.threshold <= 1.0;
        if !valid {
            return Err("invalid retention, gain, drive or threshold");
        }
        Ok(())
    }

    /// An ordered opportunity is the only primitive supplied by the caller.
    /// Its orientation sets the sign of the kick when both ends have fuel.
    /// Thereafter swapping the ends swaps the outputs. Nothing can look up
    /// whether these two values have previously met.
    pub fn meet(self, a: &mut Grain, b: &mut Grain) -> Result<Meeting> {
        self.validate()?;
        let overlap = a.overlap(b);
        let capture = a.free > 0 && b.free > 0;
        let load = if capture || !self.selective {
            1.
        } else {
            LEAK + (1. - LEAK) * overlap.in_phase.max(0.).powi(2)
        };
        if capture {
            [a.spin, b.spin] = excite(a.spin, b.spin);
            a.capture();
            b.capture();
        }

        let ready_a = a.swept >= 2. * TAU;
        let ready_b = b.swept >= 2. * TAU;
        let (da, ca) = a.turn(load);
        let (db, cb) = b.turn(load);
        let (u, v) = match self.imprint {
            Imprint::None => ([Mode::default(); MODES], [Mode::default(); MODES]),
            Imprint::Own => (forcing(a.angle, load), forcing(b.angle, load)),
            Imprint::Shared => {
                let p = forcing(a.angle, load);
                let q = forcing(b.angle, load);
                let mean =
                    std::array::from_fn(|k| Mode((p[k].0 + q[k].0) * 0.5, (p[k].1 + q[k].1) * 0.5));
                (mean, mean)
            }
        };
        let keep = self.retention.powf(load);
        a.ring(da, keep, u);
        b.ring(db, keep, v);
        let transmission = light::exchange(&mut a.lamp, &mut b.lamp, load);
        let (xa, loss_a, ea) = a.respond(self, overlap.quadrature, load, ready_a, ca);
        let (xb, loss_b, eb) = b.respond(self, -overlap.quadrature, load, ready_b, cb);
        Ok(Meeting {
            overlap,
            load,
            transmission,
            absorbed: [loss_a, loss_b],
            shutter: [xa, xb],
            flashes: [ea, eb],
        })
    }
}
