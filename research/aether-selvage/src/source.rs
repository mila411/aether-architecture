//! The first receiver is Whorl itself. Its two outgoing *vectors* enter
//! the two feeders once. An ideal matched termination takes each return.
//! No preparation clock or profile label reaches the moving contact.
use crate::{Pair, Result};
use aether_whorl::{
    contact::{Mount, Rotor, INERTIA},
    light::{Line, Past, LENGTH},
    release::WIDTH,
    trial::pass,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Level,
    Reversed,
    Closed,
    Clipped,
    Crossed,
}
impl Stroke {
    pub fn name(self) -> &'static str {
        match self {
            Self::Level => "level",
            Self::Reversed => "reversed",
            Self::Closed => "closed",
            Self::Clipped => "clipped",
            Self::Crossed => "crossed",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub past: Past,
    pub stroke: Stroke,
    pub amplitude: f64,
    /// A separate guide on the original rotor, attached from birth.
    pub witness: f64,
}
impl Source {
    pub const LEVEL: Self = Self {
        past: Past::Positive,
        stroke: Stroke::Level,
        amplitude: 0.125,
        witness: 0.,
    };
    pub const REVERSED: Self = Self {
        stroke: Stroke::Reversed,
        ..Self::LEVEL
    };
    pub fn prepare(self, n: usize) -> Result<Light> {
        self.make(n, 1., 0.)
    }
    /// Laboratory test of the position reader. Taper changes both
    /// incident components of the straight drive by the same fraction.
    pub fn calibration(n: usize, strength: f64, taper: f64, rotation: f64) -> Result<Light> {
        if !(0.25..=2.).contains(&strength) || !(-0.1..=0.1).contains(&taper) {
            return Err("invalid straight drive");
        }
        Self {
            stroke: Stroke::Crossed,
            ..Self::LEVEL
        }
        .make(n, strength, taper)?
        .turn_c(rotation)
    }
    fn make(self, n: usize, strength: f64, taper: f64) -> Result<Light> {
        if !(64..=2048).contains(&n)
            || !matches!(self.past, Past::Positive | Past::Negative)
            || !(0.0..=0.25).contains(&self.witness)
            || !(1. / 256. ..=0.25).contains(&self.amplitude)
        {
            return Err("unsupported launch");
        }
        let mount = Mount::new(INERTIA, self.witness)?;
        let old = if self.stroke == Stroke::Clipped {
            LENGTH - 0.125
        } else {
            LENGTH
        };
        let mut pieces = if self.stroke == Stroke::Crossed {
            vec![Line::sample(1., n, |t| {
                Pair(1., -1.) * (strength * (1. - taper * t))
            })?]
        } else {
            vec![Line::sample(old, 8 * n, |t| self.past.field(t))?]
        };
        if matches!(self.stroke, Stroke::Level | Stroke::Reversed) {
            let f = Pair(self.amplitude, 0.);
            pieces.push(Line::sample(WIDTH / 2., n / 2, |_| f)?);
            pieces.push(Line::sample(WIDTH / 2., n / 2, |_| {
                if self.stroke == Stroke::Level {
                    f
                } else {
                    f * (-1.)
                }
            })?);
        }
        let mut strips: Vec<Strip> = Vec::new();
        let reading = pass(mount, 0., &pieces, |frame| {
            if frame.panel == 0 {
                strips.push(Strip {
                    start: frame.age,
                    end: frame.age + pieces[frame.part].length(),
                    points: Vec::new(),
                });
            }
            let g = frame.rotor.contact(frame.incident).exit;
            let n = Pair::axis(frame.rotor.motion().angle);
            strips[frame.part].points.push([n.turn() * g.0, n * (-g.1)]);
        })?;
        // Only this analytic control is known to have zero lever for
        // all future ages. Never promote the integrator residual to light.
        let exact = self.stroke == Stroke::Closed && self.witness == 0.;
        let rotor = reading.end;
        let rest = if exact {
            Pair::ZERO
        } else {
            rotor.tail()?.separate
        };
        let supply = rotor.ledger().separate + rest;
        let rate = if exact {
            0.
        } else {
            (rotor.motion().q.norm2() + self.witness.powi(2)) / INERTIA
        };
        Ok(Light {
            strips,
            rotor,
            supply,
            rate,
            exact,
            rotation: 0.,
        })
    }
}

#[derive(Clone, Debug)]
struct Strip {
    start: f64,
    end: f64,
    points: Vec<[Pair; 2]>,
}
impl Strip {
    fn sample(&self, i: usize, t: f64) -> Pair {
        // Cubic interpolation stays entirely on one side of every edge.
        let n = self.points.len() - 1;
        let r = ((t - self.start) / (self.end - self.start)).clamp(0., 1.) * n as f64;
        let j = (r as usize).saturating_sub(1).min(n - 3);
        let x = r - j as f64 - 1.;
        let p = &self.points[j..j + 4];
        p[0][i] * (-x * (x - 1.) * (x - 2.) / 6.)
            + p[1][i] * ((x + 1.) * (x - 1.) * (x - 2.) / 2.)
            + p[2][i] * (-(x + 1.) * x * (x - 2.) / 2.)
            + p[3][i] * ((x + 1.) * x * (x - 1.) / 6.)
    }
}

#[derive(Clone, Debug)]
pub struct Light {
    strips: Vec<Strip>,
    rotor: Rotor,
    supply: Pair,
    rate: f64,
    exact: bool,
    rotation: f64,
}
impl Light {
    pub fn last(&self) -> f64 {
        self.strips.last().unwrap().end
    }
    pub fn end(&self) -> Rotor {
        self.rotor
    }
    pub fn supply(&self) -> Pair {
        self.supply
    }
    pub fn trapped(&self) -> f64 {
        if self.exact {
            self.rotor.kinetic()
        } else {
            0.
        }
    }
    pub fn decay(&self) -> f64 {
        self.rate
    }
    /// Change the preparation on feeder C in a separate comparison.
    pub fn turn_c(mut self, delta: f64) -> Result<Self> {
        if !(-16.0..=16.).contains(&delta) {
            return Err("invalid input rotation");
        }
        self.rotation = delta;
        Ok(self)
    }
    pub(crate) fn edge(&self, p: usize) -> Option<f64> {
        if p == 0 {
            Some(0.)
        } else {
            self.strips.get(p - 1).map(|s| s.end)
        }
    }
    pub(crate) fn sample(&self, i: usize, p: usize, t: f64) -> Pair {
        let field = if p == 0 {
            Pair::ZERO
        } else if let Some(strip) = self.strips.get(p - 1) {
            strip.sample(i, t)
        } else if self.exact {
            Pair::ZERO
        } else {
            let m = self.rotor.motion();
            let u = (t - self.last()).max(0.);
            let delta = (-self.rate * u).exp_m1();
            let angle = m.angle - m.spin * delta / self.rate;
            let spin = m.spin * (-self.rate * u).exp();
            let n = Pair::axis(angle);
            if i == 0 {
                n.turn() * (m.q.0 * spin)
            } else {
                n * (-m.q.1 * spin)
            }
        };
        if i == 1 && self.rotation != 0. {
            field.rotate(self.rotation)
        } else {
            field
        }
    }
    /// Launch velocities per unit source time. At a front use the value on its right.
    pub fn field(&self, age: Pair) -> Result<[Pair; 2]> {
        if !age.finite() {
            return Err("invalid retarded ages");
        }
        Ok(std::array::from_fn(|i| {
            let t = if i == 0 { age.0 } else { age.1 };
            let p = if t < 0. {
                0
            } else {
                1 + self.strips.partition_point(|s| s.end <= t)
            };
            self.sample(i, p, t)
        }))
    }
}
