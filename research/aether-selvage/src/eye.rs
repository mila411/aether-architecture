//! A reader of six positions only. Frames arrive at a constant but
//! unknown cadence. No material, absolute age, incident light, rate,
//! retarded age or work ledger is part of this interface.
use crate::{Pair, Result};

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub x: [Pair; 2],
    pub angle: Pair,
}
impl Pose {
    pub fn values(self) -> [f64; 6] {
        [
            self.x[0].0,
            self.x[0].1,
            self.x[1].0,
            self.x[1].1,
            self.angle.0,
            self.angle.1,
        ]
    }
    pub fn from_values(v: [f64; 6]) -> Result<Self> {
        if !v.iter().all(|x| x.is_finite() && x.abs() <= 1024.) {
            return Err("invalid position");
        }
        Ok(Self {
            x: [Pair(v[0], v[1]), Pair(v[2], v[3])],
            angle: Pair(v[4], v[5]),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    pub arm: usize,
    pub samples: usize,
    pub points: [Pair; 2],
    pub drift: f64,
}

/// Two rates in units per *sample*. The unknown time scale cancels.
fn rates(window: &[Pose], arm: usize) -> Pair {
    let increment = |v: fn(Pose) -> Pair| {
        ((v(window[3]) - v(window[1])) * 8. - (v(window[4]) - v(window[0]))) * (1. / 12.)
    };
    let Pair(w, u) = increment(|p| p.angle);
    let mid = window[2];
    let beta = mid.angle.1;
    let [b, c] = mid.x;
    let (dx, d) = if arm == 0 {
        (increment(|p| p.x[0]), c.rotate(beta) * (w / 2.))
    } else {
        (
            increment(|p| p.x[1]),
            (c.turn() * u - b.rotate(-beta) * w) * 0.5,
        )
    };
    Pair((dx + d).norm2().sqrt(), d.norm2())
}

fn fit(a: Pair, point: Pair) -> Option<f64> {
    let p = (point.1 - a.1) / (a.0 - point.0);
    let intercept = a.1 + p * a.0;
    if !(p > 1. && intercept > 0.) {
        return None;
    }
    let speed = 1. - 2. * p * p / ((p - 1.) * intercept);
    (speed.abs() < 1.).then_some(speed)
}

#[test]
fn reject_a_negative_sonic_fit() {
    // p=2, b=4 would require the platform to move at the wave speed.
    assert_eq!(fit(Pair(0.875, 2.25), Pair(0.75, 2.5)), None);
    assert_eq!(fit(Pair(0.875, 6.25), Pair(0.75, 6.5)), Some(0.));
}

/// A reading assumes one flat, uninterrupted incident speed on the
/// first active arm. A non-flat cause can produce a plausible wrong
/// answer. The result is conditional on that material experiment.
pub fn infer(movie: &[Pose]) -> Option<Estimate> {
    let begin = movie
        .iter()
        .position(|p| p.x[0].norm2() + p.x[1].norm2() > 1e-24)?;
    let first = movie[begin];
    let arm = usize::from(first.x[1].norm2() > first.x[0].norm2());
    let frames = movie.get(begin..)?;
    let Pair(z0, d0) = rates(frames.get(..5)?, arm);
    if !(z0 > 0. && d0 <= 1e-12 * z0 * z0) {
        return None;
    }
    let mut first = None;
    for (i, window) in frames.windows(5).enumerate().skip(1) {
        let Pair(z, d) = rates(window, arm);
        let x = z / z0;
        if x < 0.98 {
            return None;
        }
        let r = d / (z0 * z0);
        if !(x < 1. && r > 0.00008) {
            continue;
        }
        let point = Pair(x, r / (1. - x));
        let a = *first.get_or_insert(point);
        if r < 0.00035 || a.0 - x < 0.00001 {
            continue;
        }
        let speed = fit(a, point)?;
        return Some(Estimate {
            arm,
            samples: begin + i + 5,
            points: [a, point],
            drift: if arm == 0 { speed } else { -speed },
        });
    }
    None
}
