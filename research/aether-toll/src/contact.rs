//! A preloaded, overdamped striker. The moving body retains just x and v.
//! Neither its local clock nor the outcome of a previous blow is an input.
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub mass: f64,
    pub throw: f64,
    pub preload: f64,
    pub stiffness: f64,
    pub drag: f64,
    /// Velocity ratio of the side guide. The front guide has unit ratio.
    pub side: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            mass: 0.125,
            throw: 0.0625,
            preload: 0.125,
            stiffness: 1.,
            drag: 0.,
            side: 1.,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    pub x: f64,
    pub v: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Impact {
    /// Relative to this strip. This travel time is never fed to the mass.
    pub offset: f64,
    pub speed: f64,
    pub energy: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Strip {
    pub after: Motion,
    pub out: [f64; 2],
    pub die: Option<Impact>,
    pub seat: Option<Impact>,
    pub peak: f64,
    pub drag: f64,
    /// Outgoing energy in the part orthogonal to each strip mean.
    pub spread: [f64; 2],
    pub defect: f64,
}
impl Strip {
    pub fn impact_energy(&self) -> f64 {
        self.die.map_or(0., |x| x.energy) + self.seat.map_or(0., |x| x.energy)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    law: Material,
    slow: f64,
    fast: f64,
}

/// Integral of exp(-r t), including the free translation mode.
fn area(r: f64, t: f64) -> f64 {
    if r == 0. {
        t
    } else {
        -(-r * t).exp_m1() / r
    }
}

impl Material {
    pub fn energy(self, p: Motion) -> f64 {
        self.preload * p.x + 0.5 * (self.mass * p.v * p.v + self.stiffness * p.x * p.x)
    }
    pub fn lift(self) -> f64 {
        self.energy(Motion {
            x: self.throw,
            v: 0.,
        })
    }
    pub fn contact(self) -> Result<Contact> {
        let d = 1. + self.side * self.side + self.drag;
        let discr = d * d - 4. * self.mass * self.stiffness;
        if !((0.015625..=1.).contains(&self.mass)
            && (0.0078125..=1.).contains(&self.throw)
            && (0.0..=2.).contains(&self.preload)
            && (0.0..=8.).contains(&self.stiffness)
            && (0.0..=4.).contains(&self.side)
            && (0.0..=8.).contains(&self.drag)
            && discr >= 0.01)
        {
            return Err("expected a resolved overdamped material");
        }
        let den = d + discr.sqrt();
        Ok(Contact {
            law: self,
            slow: 2. * self.stiffness / den,
            fast: den / (2. * self.mass),
        })
    }
}

#[derive(Clone, Copy)]
struct Flight {
    start: Motion,
    a: f64,
    b: f64,
    slow: f64,
    fast: f64,
}

impl Flight {
    fn at(self, t: f64) -> Motion {
        Motion {
            x: self.start.x + self.a * area(self.slow, t) + self.b * area(self.fast, t),
            v: self.a * (-self.slow * t).exp() + self.b * (-self.fast * t).exp(),
        }
    }
    fn integral_v2(self, t: f64) -> f64 {
        self.a * self.a * area(2. * self.slow, t)
            + 2. * self.a * self.b * area(self.slow + self.fast, t)
            + self.b * self.b * area(2. * self.fast, t)
    }
    /// Two real poles give at most one reversal under a constant incident field.
    fn turn(self, t: f64) -> Option<f64> {
        if self.start.v * self.a >= 0. {
            return None;
        }
        let z = (-self.b / self.a).ln() / (self.fast - self.slow);
        (0. < z && z < t).then_some(z)
    }
    fn until(self, time: f64, limit: f64) -> (Motion, f64, Option<bool>, f64) {
        let turn = self.turn(time);
        let mut peak = self.start.x;
        let mut lo = 0.;
        for hi in turn.into_iter().chain([time]) {
            let p = self.at(hi);
            peak = peak.max(p.x.min(limit));
            let upper = p.x >= limit;
            if (!upper && p.x > 0.) || (p.x == 0. && p.v >= 0.) || (p.x == limit && p.v <= 0.) {
                lo = hi;
                continue;
            }
            if turn == Some(hi) && (p.x == 0. || p.x == limit) {
                lo = hi;
                continue;
            }
            let target = if upper { limit } else { 0. };
            let mut right = hi;
            for _ in 0..55 {
                let mid = (lo + right) * 0.5;
                if mid == lo || mid == right {
                    break;
                }
                if (self.at(mid).x - target) * if upper { 1. } else { -1. } >= 0. {
                    right = mid;
                } else {
                    lo = mid;
                }
            }
            let impact = Motion {
                x: target,
                v: self.at(right).v,
            };
            return (impact, right, Some(upper), peak);
        }
        (self.at(time), time, None, peak)
    }
}

impl Contact {
    pub fn material(&self) -> Material {
        self.law
    }
    pub(crate) fn valid_motion(&self, p: Motion) -> bool {
        (0.0..=self.law.throw).contains(&p.x)
            && p.v.abs() <= 64.
            && !(p.x == 0. && p.v < 0. || p.x == self.law.throw && p.v > 0.)
    }
    pub fn advance(&self, mut p: Motion, input: [f64; 2], h: f64) -> Result<Strip> {
        let m = self.law;
        if !((1. / 4096. ..=1. / 64.).contains(&h)
            && input.iter().all(|x| x.abs() <= 32.)
            && self.valid_motion(p))
        {
            return Err("invalid striker input");
        }
        let start = p;
        let force = 2. * (input[0] + m.side * input[1]) - m.preload;
        let mut strip = Strip {
            peak: p.x,
            ..Strip::default()
        };
        let mut elapsed = 0.;
        let mut square = 0.;
        while elapsed < h {
            let net = force - m.stiffness * p.x;
            if p.v == 0. && (net == 0. || p.x == 0. && net < 0. || p.x == m.throw && net > 0.) {
                break;
            }
            let a = (net / m.mass - self.slow * p.v) / (self.fast - self.slow);
            let path = Flight {
                start: p,
                a,
                b: p.v - a,
                slow: self.slow,
                fast: self.fast,
            };
            let (end, t, stop, peak) = path.until(h - elapsed, m.throw);
            strip.peak = strip.peak.max(peak);
            square += path.integral_v2(t);
            p = end;
            let Some(upper) = stop else { break };
            elapsed += t;
            let slot = if upper {
                &mut strip.die
            } else {
                &mut strip.seat
            };
            if slot.is_some() || !(t > 0. && if upper { p.v > 0. } else { p.v < 0. }) {
                return Err("unresolved contact");
            }
            *slot = Some(Impact {
                offset: elapsed,
                speed: p.v.abs(),
                energy: 0.5 * m.mass * p.v * p.v,
            });
            // A perfectly inelastic normal impact. The applied force decides
            // whether the mass now sticks or departs in the same strip.
            p.v = 0.;
        }
        strip.after = p;
        let u = (p.x - start.x) / h;
        strip.out = [u - input[0], m.side * u - input[1]];
        strip.drag = m.drag * square;
        let spread = (square - h * u * u).max(0.);
        strip.spread = [spread, m.side * m.side * spread];
        let power = |v: [f64; 2]| v[0] * v[0] + v[1] * v[1];
        strip.defect = h * (power(input) - power(strip.out)) + m.energy(start)
            - m.energy(p)
            - strip.impact_energy()
            - strip.drag
            - strip.spread.iter().sum::<f64>();
        if !(strip.defect.abs() < 2e-11 && square >= -1e-13 && (0.0..=m.throw).contains(&p.x)) {
            return Err("unbalanced contact");
        }
        Ok(strip)
    }
}
