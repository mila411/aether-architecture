//! Construct two finite, stationary input profiles *before* exposing
//! the second apparatus. A score contains ray coordinates and source
//! velocities only. It cannot read the first apparatus during replay.
use super::{record, Flight, Frame, Installation, Material, Pair, Rays, Result};
use crate::eye::Pose;

#[derive(Clone, Debug)]
struct Cell {
    age: [f64; 5],
    velocity: [Pair; 5],
}
impl Cell {
    fn at(&self, s: f64) -> Pair {
        let mut value = Pair::ZERO;
        for j in 0..5 {
            let mut c = 1.;
            for k in 0..5 {
                if k != j {
                    c *= (s - self.age[k]) / (self.age[j] - self.age[k])
                }
            }
            value = value + self.velocity[j] * c;
        }
        value
    }
}

#[derive(Clone, Debug, Default)]
struct Line {
    cells: Vec<Cell>,
    length: f64,
    energy: f64,
}
impl Line {
    fn append(&mut self, unit: f64, velocity: [Pair; 9], slope: [f64; 9]) -> Result<()> {
        let mut age = [self.length; 5];
        let density = |k: usize| velocity[k].norm2() * slope[k];
        for j in 0..4 {
            let k = 2 * j;
            age[j + 1] = age[j] + unit * (slope[k] + 4. * slope[k + 1] + slope[k + 2]) / 3.;
            if age[j + 1] <= age[j] {
                return Err("unresolved source cell");
            }
            self.energy += unit * (density(k) + 4. * density(k + 1) + density(k + 2)) / 3.;
        }
        self.length = age[4];
        self.cells.push(Cell {
            age,
            velocity: std::array::from_fn(|j| velocity[j * 2]),
        });
        Ok(())
    }
    fn at(&self, s: f64) -> Pair {
        let s = s.clamp(0., self.length);
        let index = self.cells.partition_point(|cell| cell.age[4] < s);
        self.cells[index].at(s)
    }
}

const MOBILITY: f64 = 1. / 128.;
#[derive(Clone, Debug)]
pub struct Score([Line; 2]);
impl Rays for Score {
    fn boundary(&self, i: usize, part: usize) -> Option<f64> {
        match part {
            0 => Some(0.),
            1 => Some(self.0[i].length),
            _ => None,
        }
    }
    fn wave(&self, i: usize, part: usize, s: f64) -> Pair {
        if part == 1 {
            self.0[i].at(s)
        } else {
            Pair::ZERO
        }
    }
}
impl Score {
    pub fn supply(&self) -> Pair {
        Pair(self.0[0].energy, self.0[1].energy)
    }
    pub fn lengths(&self) -> Pair {
        Pair(self.0[0].length, self.0[1].length)
    }
    pub fn source(&self, s: Pair) -> Result<[Pair; 2]> {
        if !s.finite() {
            return Err("invalid launch age");
        }
        Ok(std::array::from_fn(|i| {
            let t = if i == 0 { s.0 } else { s.1 };
            if (0.0..self.0[i].length).contains(&t) {
                self.0[i].at(t)
            } else {
                Pair::ZERO
            }
        }))
    }
    pub fn play(
        &self,
        m: Material,
        n: usize,
        decimals: u32,
        check: impl FnMut(Frame),
    ) -> Result<Vec<Pose>> {
        record(self, m, n, decimals, check)
    }
}

/// High root, even on the dark side of a jump.
fn factor(speed2: f64, d: f64) -> Result<f64> {
    let f = |k: f64| 1. - k - MOBILITY * (speed2 / k + d / (2. - k));
    if !(f(0.5) > 0. && f(1.) <= 0.) {
        return Err("missing inverse bracket");
    }
    let (mut a, mut b) = (0.5, 1.);
    for _ in 0..52 {
        let mid = (a + b) / 2.;
        if f(mid) > 0. {
            a = mid
        } else {
            b = mid
        }
    }
    Ok((a + b) / 2.)
}

/// A flat, oblique two-arm preparation on a moving platform. The
/// amplitudes are unit magnitude. The first arrival on each arm is
/// preceded by a stationary contact on that arm.
pub fn compose(m: Material, turn: f64, n: usize) -> Result<(Material, Score)> {
    if !(64..=2048).contains(&n)
        || m.start != Pair::ZERO
        || m.length != Pair(1., 1.)
        || m.mobility != Pair(1., 1.)
        || m.inverse != Pair(10., 10.)
        || m.drift.abs() > 0.375
    {
        return Err("unsupported target");
    }
    let light = crate::source::Source::calibration(512, 1., 0., turn)?;
    let mut score = Score([Line::default(), Line::default()]);
    let mut flight = Flight {
        m,
        light: &light,
        piece: [0; 2],
        meter: Installation::SEPARATE,
    };
    let mut f = Frame {
        motion: m.birth()?,
        ..Frame::default()
    };
    while flight.piece != [2, 2] {
        if f.time > 12. {
            return Err("missing last front");
        }
        let parts = flight.piece;
        let end = flight.advance(f, 1. / n as f64)?;
        let interval = Flight {
            piece: parts,
            ..flight
        };
        let h = (end.time - f.time) / 8.;
        let mut rates = [[Pair::ZERO; 9]; 2];
        let mut slopes = [[0.; 9]; 2];
        for j in 0..9 {
            let p = interval.step(f, j as f64 * h)?;
            let c = interval.rate(p, p.time)?;
            let v = c.change.stretch + Pair(m.drift, -m.drift);
            let s = p.launch(m);
            for i in 0..2 {
                if parts[i] != 1 {
                    continue;
                }
                let (u, w, t) = if i == 0 {
                    (m.drift, v.0, s.0)
                } else {
                    (-m.drift, v.1, s.1)
                };
                let a = light.sample(i, 1, t) * ((1. - w) / (1. - u));
                let d = c.return_wave[i].norm2() * (1. + w).powi(2);
                let k = factor(a.norm2(), d)?;
                rates[i][j] = a * (1. / k);
                slopes[i][j] = k;
            }
        }
        for i in 0..2 {
            if parts[i] == 1 {
                score.0[i].append(h, rates[i], slopes[i])?
            }
        }
        f = end;
    }
    let stationary = Material {
        mobility: Pair(MOBILITY, MOBILITY),
        ..m.stationary_twin()?
    };
    Ok((stationary, score))
}
