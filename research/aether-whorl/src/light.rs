//! Initial data along the guides. All samples can be laid down before
//! constructing the receiver. No generator sees the receiving rotor.
use crate::{contact::INERTIA, Pair, Result};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, TAU};

pub const LENGTH: f64 = 8.;
pub const SPIN: f64 = 5.;
pub const REACH: f64 = 0.3;
pub const DIAGONAL: Pair = Pair(FRAC_1_SQRT_2, FRAC_1_SQRT_2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past {
    Positive,
    Negative,
    Empty,
    Linear,
    Curl,
    ReverseCurl,
}
impl Past {
    /// A mirrored closed excursion, darkness or a simple forward source.
    pub fn field(self, t: f64) -> Pair {
        let x = t / LENGTH;
        match self {
            Self::Empty => Pair::ZERO,
            Self::Linear => DIAGONAL * 0.45,
            Self::Curl | Self::ReverseCurl => {
                let d = if self == Self::Curl { 1. } else { -1. };
                Pair::axis(d * TAU * x) * 0.45
            }
            Self::Positive => stroke(x, SPIN),
            Self::Negative => stroke(x, -SPIN),
        }
    }
}

/// Invert one specified closed excursion once, with the nominal inertia.
/// The physical receiver is free to have a different response.
fn stroke(x: f64, s: f64) -> Pair {
    let a = REACH;
    let r = 4. * a * x * (1. - x);
    let v = 4. * a * (1. - 2. * x) / LENGTH;
    let omega = s * x.powi(3) * (-60. + x * (195. + x * (-204. + 70. * x)));
    let theta = s * LENGTH * x.powi(4) * (-15. + x * (39. + x * (-34. + 10. * x)));
    let k = 210. * INERTIA * s / (16. * a * a);
    let psi = theta / 2. + k * x * (x / 2. - 3. / 7.);
    let rate = omega / 2. + k / LENGTH * (x - 3. / 7.);
    Pair(v, r * rate).rotate(theta + psi)
}

/// A fixed ray, a rotating optical copy of its two signed readings, or
/// one of two co-rotating rays. Each has unit power on each guide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beam {
    Fixed(f64),
    Copy,
    FollowPositive,
    FollowNegative,
}
impl Beam {
    pub const STRAIGHT: Self = Self::Fixed(FRAC_PI_4);
    pub fn profile(self, length: f64, n: usize) -> Result<Line> {
        Line::validate(length, n)?;
        match self {
            Self::Fixed(a) => {
                if !a.is_finite() || a.abs() > 20. {
                    return Err("invalid polarization");
                }
                Line::sample(length, n, |_| Pair::axis(a))
            }
            _ => {
                let h = length / (2 * n) as f64;
                let mut path = Template::default();
                let mut light = Vec::with_capacity(2 * n + 1);
                for j in 0..=2 * n {
                    let angle = match self {
                        Self::Copy => FRAC_PI_4 + path.offset,
                        Self::FollowPositive => path.follow,
                        Self::FollowNegative => -path.follow,
                        Self::Fixed(_) => unreachable!(),
                    };
                    light.push(Pair::axis(angle));
                    if j < 2 * n {
                        path = path.step(j as f64 * h, h)
                    }
                }
                Ok(Line { length, light })
            }
        }
    }
}

/// Source-side quadrature only. Lab coordinates along a constant ray
/// and its perpendicular remove all trigonometry from the copy ODE.
/// The last component integrates an unrelated, analytic spin profile.
#[derive(Clone, Copy)]
struct Template {
    radius: Pair,
    spin: f64,
    difference: f64,
    offset: f64,
    follow: f64,
}
impl Default for Template {
    fn default() -> Self {
        Self {
            radius: Pair::ZERO,
            spin: SPIN,
            difference: -2. * SPIN,
            offset: 0.,
            follow: 0.,
        }
    }
}
impl Template {
    fn rate(self, t: f64) -> Self {
        let r = self.radius;
        Self {
            radius: Pair(1., 0.) + r.turn() * self.spin,
            spin: -(2. * r.1 + r.norm2() * self.spin) / INERTIA,
            difference: -r.norm2() * self.difference / INERTIA,
            offset: self.difference,
            follow: SPIN * (-t.powi(3) / (3. * INERTIA)).exp(),
        }
    }
    fn add(self, b: Self, h: f64) -> Self {
        Self {
            radius: self.radius + b.radius * h,
            spin: self.spin + b.spin * h,
            difference: self.difference + b.difference * h,
            offset: self.offset + b.offset * h,
            follow: self.follow + b.follow * h,
        }
    }
    fn step(self, t: f64, h: f64) -> Self {
        let a = self.rate(t);
        let b = self.add(a, h / 2.).rate(t + h / 2.);
        let c = self.add(b, h / 2.).rate(t + h / 2.);
        let d = self.add(c, h).rate(t + h);
        self.add(a, h / 6.)
            .add(b, h / 3.)
            .add(c, h / 3.)
            .add(d, h / 6.)
    }
}

/// A finite piece of a travelling field, including midpoints.
/// Adjacent pieces can disagree at an edge of zero measure.
#[derive(Clone, Debug)]
pub struct Line {
    length: f64,
    light: Vec<Pair>,
}
impl Line {
    fn validate(length: f64, n: usize) -> Result<()> {
        if !length.is_finite()
            || length <= 0.
            || length > 16.
            || n == 0
            || n > 262144
            || length * 32. > n as f64
        {
            return Err("invalid optical length or resolution");
        }
        Ok(())
    }
    pub fn sample(length: f64, n: usize, mut wave: impl FnMut(f64) -> Pair) -> Result<Self> {
        Self::validate(length, n)?;
        let light = (0..=2 * n)
            .map(|i| wave(length * (i as f64 / (2 * n) as f64)))
            .collect::<Vec<_>>();
        if light.iter().any(|x| !x.finite() || x.norm2() > 100.) {
            return Err("invalid light");
        }
        Ok(Self { length, light })
    }
    pub fn rotated(&self, angle: f64) -> Self {
        Self {
            length: self.length,
            light: self.light.iter().map(|x| x.rotate(angle)).collect(),
        }
    }
    pub fn length(&self) -> f64 {
        self.length
    }
    pub fn samples(&self) -> &[Pair] {
        &self.light
    }
    pub fn panels(&self) -> usize {
        self.light.len() / 2
    }
    pub fn step(&self) -> f64 {
        self.length / self.panels() as f64
    }
}
