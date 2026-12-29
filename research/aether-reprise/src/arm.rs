//! Witness drives the same unit pointer only to release. Resolve its
//! free arc here so no heat or letter is inherited from a fixed stop.
use aether_harp::Result;
use aether_witness::{Load, Motion, Pointer, Shape, Travel};

#[derive(Clone, Copy, Debug)]
pub(crate) enum Arm {
    Drive(Pointer),
    Flight(Motion),
    Guide(Motion),
}

fn at(y: Motion, dt: f64) -> Motion {
    let w = Shape::calibrated().stiffness.sqrt();
    let (s, c) = (w * dt).sin_cos();
    Motion {
        x: y.x * c + y.v * s / w,
        v: y.v * c - y.x * w * s,
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Edge {
    Strike(Motion),
    Seat,
}
impl Arm {
    pub fn seated() -> Self {
        Self::Drive(Pointer::new(Shape::calibrated()).unwrap())
    }
    pub fn motion(self) -> Motion {
        match self {
            Self::Drive(p) => p.motion,
            Self::Flight(x) | Self::Guide(x) => x,
        }
    }
    pub fn ready(self) -> bool {
        matches!(self,Self::Drive(p) if p.phase==Travel::Driven && p.motion==Motion::default())
    }
    pub fn uses_pads(self) -> bool {
        matches!(self, Self::Flight(_))
    }
    pub fn guide(self) -> &'static str {
        match self {
            Self::Drive(_) => "drive",
            Self::Flight(_) => "flight",
            Self::Guide(_) => "guide",
        }
    }
    // Time only to the next physical boundary. The calculation is
    // repeated from the current motion, including on a missed pass.
    pub fn edge(self) -> Option<(f64, Edge)> {
        let g = Shape::calibrated();
        let w = g.stiffness.sqrt();
        match self {
            Self::Drive(_) => None,
            Self::Flight(y) => {
                let e = y.energy(1., g.stiffness);
                let (x, v) = if y.v >= 0. && e >= g.threshold() {
                    (g.roof, (2. * (e - g.threshold())).sqrt())
                } else {
                    (
                        g.lip,
                        -(2. * e - g.stiffness * g.lip * g.lip).max(0.).sqrt(),
                    )
                };
                let angle = y.v.atan2(w * y.x) - v.atan2(w * x);
                Some(((angle / w).max(0.), Edge::Strike(Motion { x, v })))
            }
            Self::Guide(y) => {
                let dt = if y.x == 0. {
                    std::f64::consts::PI / w
                } else {
                    (w * y.x.abs()).atan2(-y.v * y.x.signum()) / w
                };
                Some((dt, Edge::Seat))
            }
        }
    }
    /// A segment ends no later than a free crossing. The drive cannot
    /// release and reach a stop in one segment on the measured roads.
    pub fn coast(&mut self, s: &mut [f64; 2], h: f64) -> Result<f64> {
        match self {
            Self::Drive(p) => {
                let t = p.advance(s, h)?;
                if t.impact.is_some() {
                    return Err("subdivide the pointer release");
                }
                if p.phase == Travel::Free {
                    *self = Self::Flight(p.motion)
                }
                Ok(t.heat)
            }
            Self::Flight(y) | Self::Guide(y) => {
                *y = at(*y, h);
                Ok(0.)
            }
        }
    }
}
