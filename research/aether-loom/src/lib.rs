#![forbid(unsafe_code)]
//! A periodic elastic line. The transverse field is the light in this model.
//! There is no site for a reader or a record in the equations.
//! The preparation and conditional measurements live outside the time step.
pub mod bend;
pub mod cross;
pub mod flight;
mod flow;
pub mod lab;
pub mod prepare;
pub mod probe;
pub mod reader;
pub mod recoil;
pub mod shuttle;

/// Forward differences of longitudinal and transverse displacement
/// on a bond, and mass-scaled velocities at its left end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub a: f64,
    pub b: f64,
}
impl Point {
    pub fn stretch(self) -> f64 {
        self.x + 0.5 * self.y * self.y
    }
    pub fn energy(self) -> f64 {
        0.5 * (self.stretch().powi(2) + self.y * self.y + self.a * self.a + self.b * self.b)
    }
    pub fn kinetic(self) -> f64 {
        0.5 * (self.a * self.a + self.b * self.b)
    }
}

/// No time, addresses, preferred sign, record, or history.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line<const N: usize>(pub [Point; N]);
impl<const N: usize> Line<N> {
    pub fn straight() -> Self {
        assert!(N >= 6);
        Self([Point::default(); N])
    }
    pub fn energy(&self) -> f64 {
        self.0.iter().map(|z| z.energy()).sum()
    }
    /// The two closures and the two mass-scaled total momenta.
    pub fn sums(&self) -> [f64; 4] {
        let mut s = [0.; 4];
        for v in &self.0 {
            for (t, w) in s.iter_mut().zip([v.x, v.y, v.a, v.b]) {
                *t += w;
            }
        }
        s
    }
    pub fn rotated(&self, d: usize) -> Self {
        let mut s = *self;
        s.0.rotate_right(d % N);
        s
    }
    pub fn reflected(&self) -> Self {
        Self(self.0.map(|v| Point {
            y: -v.y,
            b: -v.b,
            ..v
        }))
    }
    pub fn reverse(&mut self) {
        for p in &mut self.0 {
            p.a = -p.a;
            p.b = -p.b;
        }
    }
    pub fn difference(&self, other: &Self) -> f64 {
        let mut gap = 0.0_f64;
        for (a, b) in self.0.iter().zip(other.0.iter()) {
            for x in [a.x - b.x, a.y - b.y, a.a - b.a, a.b - b.b] {
                assert!(x.is_finite());
                gap = gap.max(x.abs());
            }
        }
        gap
    }
    /// Infimum of H for a two-minimum conditional potential.
    pub fn floor() -> f64 {
        assert!(N >= 6);
        N as f64 / (N - 2) as f64
    }
}
/// The acoustic speed ratio is the inverse square root of the axial mass.
/// The transverse mass and the two stiffness scales are one.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    speed: f64,
    step: f64,
}
impl Motion {
    pub fn new(speed: f64, rate: usize) -> Result<Self, &'static str> {
        if !(0.03125..=2.).contains(&speed) || !(16..=4096).contains(&rate) {
            return Err("unsupported speed or integration rate");
        }
        Ok(Self {
            speed,
            step: 1. / rate as f64,
        })
    }
    pub fn speed(&self) -> f64 {
        self.speed
    }
}
/// A laboratory intervention at a specified vertex. One removes the
/// axial contribution of the bend. Zero leaves the natural flow.
#[derive(Clone, Copy, Debug)]
pub struct Relief {
    pub at: usize,
    pub fraction: f64,
}

/// Instantaneous accounting returned to the laboratory. No feedback.
#[derive(Clone, Copy, Debug)]
pub struct Exchange<const N: usize> {
    pub labour: f64,
    pub left: [f64; N],
    pub right: [f64; N],
}
impl<const N: usize> Default for Exchange<N> {
    fn default() -> Self {
        Self {
            labour: 0.,
            left: [0.; N],
            right: [0.; N],
        }
    }
}
