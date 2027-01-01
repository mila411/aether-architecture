#![forbid(unsafe_code)]
//! A third travelling elastic wave can carry motion out of a collapsing
//! chord. Its relative velocity also pushes on both supports. No part
//! of the motion is told whether any record ever existed.
use aether_loom::{bend::Bend, Line};
use std::f64::consts::FRAC_1_SQRT_2;

pub mod design;
mod flow;
pub mod lab;
pub mod part;
pub mod press;
pub mod recoil;
pub mod twins;
pub use flow::{Control, Exchange};

/// Scaled slope to the right and speed at the left end of that bond.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wave {
    pub r: f64,
    pub p: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sea<const N: usize> {
    pub line: Line<N>,
    pub wave: [Wave; N],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Medium {
    axial: f64,
    speed: f64,
    gain: f64,
    dt: f64,
}
impl Medium {
    pub fn new(axial: f64, speed: f64, gain: f64, rate: usize) -> Result<Self, &'static str> {
        if !(0.03125..=2.).contains(&axial)
            || !(0.03125..=2.).contains(&speed)
            || !(0.0..=8.).contains(&gain)
            || !(16..=4096).contains(&rate)
        {
            return Err("unsupported material or step");
        }
        Ok(Self {
            axial,
            speed,
            gain,
            dt: 1. / rate as f64,
        })
    }
    pub fn usual(rate: usize) -> Self {
        Self::new(0.25, 1., 2., rate).unwrap()
    }
    pub fn gain(&self) -> f64 {
        self.gain
    }
    pub fn axial(&self) -> f64 {
        self.axial
    }
    pub fn speed(&self) -> f64 {
        self.speed
    }
    pub fn dt(&self) -> f64 {
        self.dt
    }
}

// The eighth power makes the cut at s = 0 smooth through seven derivatives.
// The solver knows about compression only. No reference to a double well.
fn coupling(s: f64) -> f64 {
    if s >= 0. {
        return 0.;
    }
    let ratio = s * s / (1. + s * s);
    ratio.powi(4)
}
fn slope(s: f64) -> f64 {
    if s >= 0. {
        return 0.;
    }
    let d = 1. + s * s;
    8. * s * (s * s / d).powi(3) / (d * d)
}

/// Everything that fits on three consecutive points. The last outgoing
/// bond would require a fourth point. There is no such field here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Local {
    /// Two internal bonds in x,y,r order, then three velocities in a,b,p order.
    pub bonds: [[f64; 3]; 2],
    pub speeds: [[f64; 3]; 3],
}
impl Local {
    pub fn bend(&self) -> Bend {
        let [[x, y, _], [u, v, _]] = self.bonds;
        let [l, m, r] = self.speeds;
        let d = 0.5 * (y + v);
        Bend {
            a: 2. + x + u + 3. * d * d,
            b: d * (x - u),
            z: 0.5 * (y - v),
            v: m[1] - 0.5 * (l[1] + r[1]),
        }
    }
    pub fn chord(&self) -> f64 {
        2. + self.bonds[0][0] + self.bonds[1][0]
    }
    pub fn shear(&self) -> f64 {
        (self.speeds[2][2] - self.speeds[0][2]) * FRAC_1_SQRT_2
    }
    /// Signed axial force on the right support. The left sees its opposite.
    pub fn force(&self, m: Medium) -> f64 {
        m.gain * slope(self.chord()) * self.shear()
    }
    /// Rate of work done on the third wave by this chord.
    pub fn power(&self, m: Medium) -> f64 {
        -self.force(m) * m.axial * (self.speeds[2][0] - self.speeds[0][0])
    }
    pub fn side(&self) -> i8 {
        self.bend().shape().map_or(0, |s| s.side)
    }
    pub fn values(self) -> [f64; 15] {
        let mut v = [0.; 15];
        for (row, chunk) in self
            .bonds
            .into_iter()
            .chain(self.speeds)
            .zip(v.chunks_exact_mut(3))
        {
            chunk.copy_from_slice(&row);
        }
        v
    }
    pub fn from_values(v: [f64; 15]) -> Self {
        let row = |i: usize| [v[i], v[i + 1], v[i + 2]];
        Self {
            bonds: [row(0), row(3)],
            speeds: [row(6), row(9), row(12)],
        }
    }
}

impl<const N: usize> Sea<N> {
    pub fn resting(line: Line<N>) -> Self {
        Self {
            line,
            wave: [Wave::default(); N],
        }
    }
    /// Reversal of this velocity-dependent coupling reverses both old
    /// velocities and the third displacement. Its velocity stays fixed.
    pub fn reverse(&mut self) {
        self.line.reverse();
        for w in &mut self.wave {
            w.r = -w.r
        }
    }
    pub fn rotated(mut self, k: usize) -> Self {
        self.line = self.line.rotated(k);
        self.wave.rotate_right(k % N);
        self
    }
    pub fn third(&self) -> f64 {
        self.wave
            .iter()
            .map(|w| 0.5 * (w.r * w.r + w.p * w.p))
            .sum()
    }
    pub fn energy(&self) -> f64 {
        self.line.energy() + self.third()
    }
    pub fn sums(&self) -> [f64; 6] {
        let [x, y, a, b] = self.line.sums();
        [
            x,
            y,
            a,
            b,
            self.wave.iter().map(|w| w.r).sum(),
            self.wave.iter().map(|w| w.p).sum(),
        ]
    }
    pub fn local(&self, i: usize) -> Local {
        let l = (i + N - 1) % N;
        let r = (i + 1) % N;
        Local {
            bonds: [l, i].map(|j| {
                let q = self.line.0[j];
                [q.x, q.y, self.wave[j].r]
            }),
            speeds: [l, i, r].map(|j| {
                let q = self.line.0[j];
                [q.a, q.b, self.wave[j].p]
            }),
        }
    }
    pub fn distance(&self, other: &Self) -> f64 {
        let mut d = self.line.difference(&other.line);
        for (a, b) in self.wave.iter().zip(other.wave) {
            assert!(a.r.is_finite() && a.p.is_finite() && b.r.is_finite() && b.p.is_finite());
            d = d.max((a.p - b.p).abs()).max((a.r - b.r).abs());
        }
        d
    }
}
