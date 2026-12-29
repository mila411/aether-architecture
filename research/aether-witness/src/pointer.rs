//! A differential drives a pointer up to a one-way lip. Thereafter
//! the pointer can reach the roof or fall back and strike the lip.
use crate::{Impact, Load, Motion, Transfer};
use aether_harp::Result;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Catch {
    Lip,
    Roof,
}
impl Catch {
    pub fn word(self) -> &'static str {
        match self {
            Self::Lip => "LIP",
            Self::Roof => "ROOF",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Travel {
    #[default]
    Driven,
    Free,
    Held(Catch),
}

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub mass: f64,
    pub stiffness: f64,
    pub reference: f64,
    pub drive: f64,
    pub lip: f64,
    pub roof: f64,
    /// Perfectly symmetric parallel linkage. All copies take the same
    /// displacement. They act on one pair of shafts at the same instant.
    pub copies: u8,
}
impl Shape {
    /// Midpoint in free-flight energy on the two calibration histories.
    pub fn calibrated() -> Self {
        Self {
            roof: 3.652916731650427e-2,
            ..Self::open()
        }
    }

    pub fn open() -> Self {
        Self {
            mass: 1.,
            stiffness: 0.4,
            reference: 0.45,
            drive: 1.,
            lip: 0.01,
            roof: 1.,
            copies: 1,
        }
    }
    pub fn threshold(self) -> f64 {
        0.5 * self.stiffness * self.roof * self.roof
    }
    fn gain(self) -> f64 {
        0.5 * f64::from(self.copies) * (self.reference * self.reference + self.drive * self.drive)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    pub motion: Motion,
    pub phase: Travel,
    shape: Shape,
}
impl Pointer {
    pub fn new(shape: Shape) -> Result<Self> {
        let g = shape;
        if !((0.25..=4.).contains(&g.mass)
            && (0.1..=4.).contains(&g.stiffness)
            && (0. ..=2.).contains(&g.drive)
            && (0. ..=2.).contains(&g.reference)
            && (1..=8).contains(&g.copies)
            && (1e-5..=0.1).contains(&g.lip)
            && g.roof > g.lip
            && g.roof <= 1.)
        {
            return Err("invalid throw geometry");
        }
        Ok(Self {
            motion: Motion::default(),
            phase: Travel::Driven,
            shape: g,
        })
    }
    pub(crate) fn set_roof(&mut self, height: f64) -> Result<()> {
        if self.phase != Travel::Driven
            || self.motion != Motion::default()
            || !(height > self.shape.lip && height <= 1.)
        {
            return Err("cannot move roof");
        }
        self.shape.roof = height;
        Ok(())
    }
    pub fn shape(self) -> Shape {
        self.shape
    }
    pub fn stored(self) -> f64 {
        self.motion.energy(self.shape.mass, self.shape.stiffness)
    }
    pub fn landing(self) -> Option<Catch> {
        if let Travel::Held(c) = self.phase {
            Some(c)
        } else {
            None
        }
    }
}

// Solve on a monotone segment, including a turn *inside* the interval.
// The allowed geometry and h keep omega h below pi/2. A single arc
// can reverse once. An endpoint test alone could miss a grazing hit.
fn event(y: Motion, omega: f64, centre: f64, h: f64, lo: f64, hi: f64) -> Option<(f64, f64)> {
    let at = |u| y.arc(omega, centre, u);
    let end = at(h);
    let (mut from, mut to, edge) = if y.v > 0. && end.v <= 0. {
        let turn = y.v.atan2(omega * (y.x - centre)) / omega;
        if at(turn).x >= hi {
            (0., turn, hi)
        } else if end.x <= lo {
            (turn, h, lo)
        } else {
            return None;
        }
    } else if y.v < 0. && end.v >= 0. {
        let turn = (-y.v).atan2(omega * (centre - y.x)) / omega;
        if at(turn).x <= lo {
            (0., turn, lo)
        } else if end.x >= hi {
            (turn, h, hi)
        } else {
            return None;
        }
    } else if end.x >= hi && end.v >= 0. {
        (0., h, hi)
    } else if end.x <= lo && end.v <= 0. {
        (0., h, lo)
    } else {
        return None;
    };
    for _ in 0..55 {
        let mid = (from + to) * 0.5;
        let reached = if edge == hi {
            at(mid).x >= hi
        } else {
            at(mid).x <= lo
        };
        if reached {
            to = mid
        } else {
            from = mid
        }
    }
    Some((to.min(h), edge))
}
impl Load for Pointer {
    fn energy(&self) -> f64 {
        self.stored() * f64::from(self.shape.copies)
    }
    fn advance(&mut self, s: &mut [f64; 2], h: f64) -> Result<Transfer> {
        let g = self.shape;
        let n = f64::from(g.copies);
        let mut flow = Transfer::default();
        let mut left = h;
        // A lip crossing can be followed by a landing within one step.
        for _ in 0..3 {
            if left <= 0. || self.landing().is_some() {
                return Ok(flow);
            }
            let y = self.motion;
            let coupled = self.phase == Travel::Driven;
            let (k, centre, lo, hi) = if coupled {
                let d = g.drive * s[1] - g.reference * s[0];
                if y == Motion::default() && d <= 0. {
                    return Ok(flow);
                }
                let k = g.stiffness + g.gain();
                (k, (d + g.gain() * y.x) / k, 0., g.lip)
            } else {
                (g.stiffness, 0., g.lip, g.roof)
            };
            let w = (k / g.mass).sqrt();
            // At a free turning point many adjacent times can round to
            // the same height. An exact energy tie reaches the stop at
            // the turn with zero speed. A position root alone would
            // manufacture a small positive impact.
            let grazing = !coupled && y.v >= 0. && self.stored() == g.threshold();
            let hit = if grazing {
                let turn = y.v.atan2(w * y.x) / w;
                (turn <= left).then_some((turn, hi))
            } else {
                let ceiling = if !coupled && self.stored() < g.threshold() {
                    f64::INFINITY
                } else {
                    hi
                };
                event(y, w, centre, left, lo, ceiling)
            };
            let dt = hit.map_or(left, |e| e.0);
            let mut next = y.arc(w, centre, dt);
            if let Some((_, target)) = hit {
                next.x = target;
                if grazing {
                    next.v = 0.
                }
            }
            if coupled {
                let dx = next.x - y.x;
                let j = n * g.reference * dx;
                let l = n * g.drive * dx;
                flow.work[0] -= j * (s[0] + 0.25 * j);
                flow.work[1] += l * (s[1] - 0.25 * l);
                s[0] += j / 2.;
                s[1] -= l / 2.;
                if s[0] < 0. || s[1] < 0. {
                    return Err("pointer reversed a shaft");
                }
            }
            self.motion = next;
            left -= dt;
            if hit.is_none() {
                return Ok(flow);
            }
            if coupled && next.x == hi {
                flow.throw = Some(self.stored());
                self.phase = Travel::Free;
            } else {
                let heat = 0.5 * g.mass * next.v * next.v;
                flow.heat += n * heat;
                self.motion.v = 0.;
                if !coupled {
                    let at = if next.x == hi {
                        Catch::Roof
                    } else {
                        Catch::Lip
                    };
                    self.phase = Travel::Held(at);
                    flow.impact = Some(Impact {
                        at,
                        offset: h - left,
                        heat,
                    });
                    return Ok(flow);
                }
            }
        }
        Err("unresolved stop")
    }
}
