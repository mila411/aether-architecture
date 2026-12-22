//! The instrument sees local magnitudes only. The inverse assumes one
//! standing, spatially symmetric sine-Gordon breather in the ruler component.
use std::f64::consts::TAU;

/// The fixed gain resolves a radian or a square root of normalized energy.
/// No length or bond count enters a mark.
pub const RESOLUTION: f64 = 4096.;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Mark(pub [u16; 3]);

/// Distance to the centre and instantaneous width, both relative to
/// the material's natural length. This is not a confidence interval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub distance: f64,
    pub width: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reading {
    Unresolved,
    Absent,
    Present(Shape),
}

impl Mark {
    pub fn encode(values: [f64; 3]) -> Option<Self> {
        let v = values.map(|x| (x * RESOLUTION).round());
        v.iter()
            .all(|n| (0.0..=65535.).contains(n))
            .then(|| Self(v.map(|n| n as u16)))
    }
    pub fn values(self) -> [f64; 3] {
        self.0.map(|n| f64::from(n) / RESOLUTION)
    }
    /// If the other point is a mirror birth on the opposite side of the
    /// same ruler, this one contact can estimate their separation.
    pub fn diameter(self) -> Option<Shape> {
        match self.read() {
            Reading::Present(s) => Some(Shape {
                distance: 2. * s.distance,
                ..s
            }),
            _ => None,
        }
    }
    pub fn read(self) -> Reading {
        infer(self.values())
    }
}

/// Invert one sample, including phases in which the ruler is contracting.
/// A vanishing signal cannot tell an absent structure from a remote one.
pub fn infer([q, kinetic, elastic]: [f64; 3]) -> Reading {
    if !(0. < q && q < TAU && kinetic >= 0. && elastic >= 0.) {
        return Reading::Unresolved;
    }
    let root_v = std::f64::consts::SQRT_2 * (q * 0.5).sin();
    let g = elastic / root_v;
    let k = kinetic / root_v;
    let s = (0.25 * q).sin().powi(2);
    let eta = (s * (1. + k * k) + (1. - s) * g * g).sqrt();
    if !(g < eta && eta < 1.) {
        return Reading::Unresolved;
    }
    let r = (g / eta).atanh();
    let u = (0.25 * q).tan() * r.cosh();
    if u <= 1. {
        return Reading::Absent;
    }
    Reading::Present(Shape {
        distance: r / eta,
        width: 2. * u.acosh() / eta,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    Smaller,
    Level,
    Larger,
}
impl Change {
    pub fn code(self) -> char {
        match self {
            Self::Smaller => '-',
            Self::Level => '=',
            Self::Larger => '+',
        }
    }
}
pub fn change(old: f64, new: f64) -> Change {
    if new > old * 1.10 {
        Change::Larger
    } else if old > new * 1.10 {
        Change::Smaller
    } else {
        Change::Level
    }
}
impl Shape {
    pub fn changes(self, later: Self) -> [Change; 2] {
        [
            change(self.distance, later.distance),
            change(self.width, later.width),
        ]
    }
    pub fn close(self, actual: Self) -> bool {
        (self.distance - actual.distance).abs() <= 0.2 && (self.width - actual.width).abs() <= 0.2
    }
}
/// A fresh process receives just these two triples, reconstructed at its
/// own site. Neither the input nor this function can name a previous site.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Input {
    pub trace: Option<Mark>,
    pub now: Option<Mark>,
}
impl Input {
    pub fn decision(self) -> Option<[Change; 2]> {
        if let (Reading::Present(a), Reading::Present(b)) = (self.trace?.read(), self.now?.read()) {
            Some(a.changes(b))
        } else {
            None
        }
    }
    pub fn reply(self) -> String {
        self.decision()
            .map(|a| a.map(Change::code).into_iter().collect())
            .unwrap_or_else(|| "??".into())
    }
}
