//! A Kelvin–Voigt slide at the common turning point of a bundle of
//! transverse waves. The independent variable q labels the incident
//! characteristic at the unextended fold. It is never sent to a hand.
use crate::Result;

/// Stiffness and resistance in units of excess round-trip delay.
/// For ordinary distance x the extension is z = 2 x / (1 - U²).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slide {
    pub stiffness: f64,
    pub drag: f64,
    /// The resistance is B v / (1 + skew v) in physical time.
    pub skew: f64,
}

impl Slide {
    pub const STANDARD: Self = Self {
        stiffness: 1.,
        drag: 1.,
        skew: 0.,
    };
    pub fn mount(self, u: f64) -> Result<Fold> {
        if !(0.0625..=32.).contains(&self.stiffness)
            || !(0.0625..=32.).contains(&self.drag)
            || !(-0.5..=0.5).contains(&u)
            || !(0.125..=0.875).contains(&((1. + u) * 0.5 + self.skew))
        {
            return Err("unsupported slide or drift");
        }
        Ok(Fold {
            law: self,
            alpha: (1. + u) / 2.,
            z: 0.,
            heat: 0.,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fold {
    law: Slide,
    alpha: f64,
    z: f64,
    heat: f64,
}

/// One linear piece of the trajectory. A velocity amplitude is multiplied
/// by gain and its duration by 1/gain, including during a recoil.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub before: f64,
    pub after: f64,
    pub gain: f64,
    pub heat: f64,
    pub speed: f64,
    pub residual: f64,
}
impl Piece {
    /// A clamped reference sends an undistorted strip onward.
    pub const FIXED: Self = Self {
        before: 0.,
        after: 0.,
        gain: 1.,
        heat: 0.,
        speed: 0.,
        residual: 0.,
    };
}
impl Fold {
    pub fn extension(self) -> f64 {
        self.z
    }
    pub fn heat(self) -> f64 {
        self.heat
    }
    pub fn stored(self) -> f64 {
        self.law.stiffness * self.z * self.z * 0.5
    }
    pub fn time(self, q: f64) -> f64 {
        q + self.alpha * self.z
    }

    // h = dz/dq. Solve K(z + h dq/2) + B h/(1 + (α + ε) h) = I/(1 + h).
    // On h > -1 the residual is strictly increasing. A positive
    // root cannot exceed I/B. A dark compression can be inadmissible.
    fn slope(self, width: f64, power: f64) -> Result<f64> {
        let Slide {
            stiffness: k,
            drag: b,
            skew,
        } = self.law;
        let a = self.alpha + skew;
        let drive = power - k * self.z;
        if drive == 0. {
            return Ok(0.);
        }
        let m = k * 0.5 * width;
        if power == 0. && k * self.z - m >= b / (1. - a) {
            return Err("release would overtake a wave");
        }
        let (mut lo, mut hi) = if drive > 0. {
            (0., power / b)
        } else {
            (-1., 0.)
        };
        let mut h = drive / (m + b + power);
        if h <= lo || h >= hi {
            h = (lo + hi) * 0.5;
        }
        for _ in 0..56 {
            let t = 1. + a * h;
            let r = 1. + h;
            let f = k * self.z + m * h + b * h / t - power / r;
            if f.abs() <= 2e-14 * (1. + k * self.z + power / r) {
                return Ok(h);
            }
            if f > 0. {
                hi = h
            } else {
                lo = h
            }
            let next = h - f / (m + b / (t * t) + power / (r * r));
            h = if next > lo && next < hi {
                next
            } else {
                (lo + hi) * 0.5
            };
        }
        Err("unresolved slide speed")
    }

    /// Advance one interval of constant incident power. On failure
    /// leave the old position and heat intact.
    pub fn scatter(&mut self, width: f64, power: f64) -> Result<Piece> {
        if !(width > 0. && width <= 0.125 && (0.0..=128.).contains(&power)) {
            return Err("invalid incident strip");
        }
        let h = self.slope(width, power)?;
        let dt = width * (1. + self.alpha * h);
        let speed = h / (1. + self.alpha * h);
        let gain = (1. + h).recip();
        let after = self.z + h * width;
        let heat = self.law.drag * speed * speed * dt / (1. + self.law.skew * speed);
        let strain = self.law.stiffness * (after + self.z) * h * width * 0.5;
        let residual = width * power * (1. - gain) - heat - strain;
        if !(dt > 0. && gain > 0. && gain.is_finite() && after >= 0. && residual.abs() < 1e-11) {
            return Err("unresolved pressure, energy or flight");
        }
        let step = Piece {
            before: self.z,
            after,
            gain,
            heat,
            speed,
            residual,
        };
        self.z = after;
        self.heat += heat;
        Ok(step)
    }
}
