//! A pair of equal masses at every point of the strip. Translation is
//! cyclic with zero net impulse. Only the relative variables evolve.
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spring {
    Free,
    Harmonic {
        omega: f64,
    },
    /// A spring with clearance. It is slack through q = gap.
    Pad {
        gap: f64,
        omega: f64,
    },
    /// Harmonic pair with the slack pad in parallel. The extra stiffness
    /// is mu * pad^2, so the frequencies add in quadrature on contact.
    Guarded {
        omega: f64,
        gap: f64,
        pad: f64,
    },
    /// Minima at ±d. Omega is the small-amplitude angular frequency
    /// at either minimum, not the frequency of a large excursion.
    Wells {
        d: f64,
        omega: f64,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Instrument {
    pub spring: Spring,
    /// Reduced mass per unit length. Each mass is 2 mu h.
    pub mu: f64,
    pub gear: f64,
    pub yield_speed: f64,
}

impl Default for Instrument {
    fn default() -> Self {
        Self {
            spring: Spring::Harmonic {
                omega: std::f64::consts::FRAC_PI_4,
            },
            mu: 1.,
            gear: 1.,
            yield_speed: 0.125,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pair {
    pub q: f64,
    pub p: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Exchange {
    /// Impulse on the back skin per length. The front receives its negative.
    pub j: f64,
    /// Impulse per length from the skins on the internal degree of freedom.
    pub drive: f64,
    pub work: f64,
    pub actual: f64,
    pub gain: f64,
    pub residual: f64,
    pub unresolved: bool,
}

impl Instrument {
    pub fn validate(self, h: f64) -> Result<()> {
        if !(h > 0.
            && h <= 0.125
            && (0.001..=1000.).contains(&self.mu)
            && self.gear.abs() <= 128.
            && (0. ..=1.).contains(&self.yield_speed))
        {
            return Err("invalid receiver");
        }
        if let Spring::Pad { gap, .. } | Spring::Guarded { gap, .. } = self.spring {
            if !(0. ..=10.).contains(&gap) {
                return Err("invalid pad clearance");
            }
        }
        if let Spring::Guarded { omega, pad, .. } = self.spring {
            if !(pad > 0. && h * omega.hypot(pad) <= 0.5) {
                return Err("invalid extra spring or step");
            }
        }
        if let Spring::Wells { d, .. } = self.spring {
            if !(1e-7..=1.).contains(&d) {
                return Err("invalid well spacing");
            }
        }
        if self.spring != Spring::Free && !(self.omega() > 0. && h * self.omega() <= 0.5) {
            return Err("resolve at least 4 pi samples per small rotation");
        }
        Ok(())
    }
    pub fn initial(self) -> Pair {
        Pair {
            q: match self.spring {
                Spring::Wells { d, .. } => -d,
                _ => 0.,
            },
            p: 0.,
        }
    }
    pub fn omega(self) -> f64 {
        match self.spring {
            Spring::Free => 0.,
            Spring::Harmonic { omega }
            | Spring::Pad { omega, .. }
            | Spring::Guarded { omega, .. }
            | Spring::Wells { omega, .. } => omega,
        }
    }
    pub fn barrier(self) -> Option<f64> {
        match self.spring {
            Spring::Wells { d, omega } => Some(self.mu * (omega * d).powi(2) / 8.),
            _ => None,
        }
    }
    pub fn pad_density(self, q: f64) -> f64 {
        match self.spring {
            Spring::Pad { omega, gap }
            | Spring::Guarded {
                pad: omega, gap, ..
            } => self.mu * (omega * (q - gap).max(0.)).powi(2) * 0.5,
            _ => 0.,
        }
    }
    pub fn potential(self, q: f64) -> f64 {
        match self.spring {
            Spring::Free => 0.,
            Spring::Harmonic { omega } => self.mu * (omega * q).powi(2) * 0.5,
            Spring::Pad { .. } => self.pad_density(q),
            Spring::Guarded { omega, .. } => {
                self.mu * (omega * q).powi(2) * 0.5 + self.pad_density(q)
            }
            // Do not manufacture a well at the saddle by rounding d*d/d.
            Spring::Wells { d, omega } => {
                let q = q.abs();
                self.mu * (omega * (((q - d) / d) * (q + d))).powi(2) / 8.
            }
        }
    }
    pub fn density(self, x: Pair) -> f64 {
        x.p * x.p / (2. * self.mu) + self.potential(x.q)
    }

    /// Inside a disconnected well a sub-barrier state cannot cross
    /// the saddle. A later contact can still pay the difference.
    /// Treat values within 32 relative machine epsilons as unresolved.
    pub fn confined(self, x: Pair) -> i32 {
        if x.q != 0.
            && self
                .barrier()
                .is_some_and(|b| b - self.density(x) > 32. * f64::EPSILON * b)
        {
            if x.q > 0. {
                1
            } else {
                -1
            }
        } else {
            0
        }
    }

    pub fn gain(self, u: f64) -> f64 {
        if self.yield_speed == 0. {
            self.gear
        } else if u.abs() <= self.yield_speed {
            0.
        } else {
            self.gear * (1. - self.yield_speed / u.abs())
        }
    }
    /// A power-conserving pair of velocity couplings, frozen gain for
    /// one contact. No clock, previously delivered work or barrier flag.
    /// Validate the material and h once when preparing the apparatus.
    pub fn meet(self, x: &mut Pair, u: f64, h: f64) -> Result<Exchange> {
        if !(u.is_finite() && h > 0. && h.is_finite()) {
            return Err("invalid incident speed or step");
        }
        let old = *x;
        let a = self.gain(u);
        if a == 0. && old == self.initial() {
            return Ok(Exchange::default());
        }
        let l = 2. * self.mu + (h * a).powi(2);
        let rhs = 2. * old.p + h * a * u;
        let v = match self.spring {
            Spring::Free => rhs / l,
            Spring::Harmonic { omega } => {
                let k = self.mu * omega * omega;
                (rhs - h * k * old.q) / (l + 0.5 * h * h * k)
            }
            Spring::Pad { gap, omega }
            | Spring::Guarded {
                gap, pad: omega, ..
            } => {
                // Include a parallel linear spring in the exact linear solve.
                // While slack this is bit for bit the unguarded solution.
                let (rhs, l) = if let Spring::Guarded { omega: base, .. } = self.spring {
                    let k = self.mu * base * base;
                    (rhs - h * k * old.q, l + 0.5 * h * h * k)
                } else {
                    (rhs, l)
                };
                // For V=k[x]_+^2/2 use the exact secant across the corner.
                // In either direction that slope is nonnegative and its
                // derivative in the new coordinate is bounded by k/2.
                // Thus the iteration contracts by at most (h omega)^2/4.
                let k = self.mu * omega * omega;
                let x = old.q - gap;
                let mut v = rhs / l;
                let mut converged = false;
                for _ in 0..32 {
                    let y = (old.q + h * v) - gap;
                    let df = if x <= 0. && y <= 0. {
                        0.
                    } else if x >= 0. && y >= 0. {
                        0.5 * k * (x + y)
                    } else {
                        0.5 * k * x.max(y).powi(2) / (x - y).abs()
                    };
                    let next = (rhs - h * df) / l;
                    let scale =
                        rhs.abs() + h * df.abs() + l * v.abs() + h * k * (x.abs() + y.abs() + gap);
                    if next == v || (next - v).abs() * l <= 16. * f64::EPSILON * scale {
                        v = next;
                        converged = true;
                        break;
                    }
                    v = next;
                }
                if !converged {
                    return Err("pad contact did not settle");
                }
                v
            }
            Spring::Wells { d, omega } => {
                // (V(s)-V(q))/(s-q) is polynomial even when s=q.
                // Its derivative with respect to s is at least -mu*w²/4.
                let b = self.mu * omega * omega / (8. * d * d);
                let q = old.q;
                let mut v = rhs / l;
                let mut solved = false;
                for _ in 0..32 {
                    let s = q + h * v;
                    let z = (s - d) * (s + d) + (q - d) * (q + d);
                    let force = h * b * (q + s) * z;
                    let f = (l * v - rhs) + force;
                    let slope = l + h * h * b * (z + 2. * s * (q + s));
                    if !(slope > 0. && f.is_finite() && slope.is_finite()) {
                        return Err("invalid receiver root");
                    }
                    let correction = f / slope;
                    let next = v - correction;
                    let scale = rhs.abs()
                        + force.abs()
                        + l * v.abs()
                        + h * b * (q.abs() + s.abs() + d).powi(3);
                    if f.abs() <= 16. * f64::EPSILON * scale {
                        solved = true;
                        break;
                    }
                    v = next;
                }
                if !solved {
                    return Err("receiver root did not settle");
                }
                v
            }
        };
        let j = h * a * v;
        let drive = h * a * (u - j);
        let next = Pair {
            q: old.q + h * v,
            p: 2. * self.mu * v - old.p,
        };
        let work = j * (u - j);
        let before = self.density(old);
        let after = self.density(next);
        let actual = after - before;
        let residual = (actual - work).abs();
        if !(next.q.is_finite()
            && next.p.is_finite()
            && after.is_finite()
            && residual
                <= 2e-11_f64 * (before + after + work.abs() + self.barrier().unwrap_or(0.)) + 1e-29)
        {
            return Err("unbalanced receiver step");
        }
        *x = next;
        Ok(Exchange {
            j,
            drive,
            work,
            actual,
            gain: a,
            residual,
            unresolved: work != 0. && (next == old || actual == 0.),
        })
    }
}
