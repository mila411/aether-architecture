//! A laboratory lower bound on retention, conditional on no further work.
//! See BOUND.md for the fixed-travel hypothesis and the two squares.
use crate::{lab::pair, lab::Score, Chamber, Fibre, Result, A, B, C};

/// A sufficient budget for future samples. Origin, reach and rate
/// refer to the chamber at the start of the bound.
#[derive(Clone, Copy, Debug)]
pub struct Reserve {
    pub origin: f64,
    pub energy: f64,
    pub reach: f64,
    pub rate: f64,
    springs: [f64; 3],
    shears: [f64; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct Envelope {
    /// Lower bound in the direction of the old signed strain.
    pub centre: f64,
    /// Upper bound on absolute displacement at either end.
    pub ends: f64,
    /// Lower bound on mechanical energy PLUS minimum rearrangement cost.
    /// At positive rate the mechanical contribution can fall below it.
    pub floor: f64,
}
impl Envelope {
    pub fn holds(self) -> bool {
        self.centre > 1. && self.ends < 1.
    }
}
const W: [f64; 3] = [0.5, -1., -0.5];
impl Reserve {
    pub fn new(w: &Chamber) -> Result<Self> {
        let t = w.total();
        let m = w.materials();
        let mut reach = 0.;
        let mut rate = 0.;
        for (path, sections) in w.fibre().into_iter().zip(w.sections()) {
            if path.swell != 0. || path.compliance != 0. {
                return Err("the retention bound requires fixed transit");
            }
            let length = 2. * w.h() * sections.len() as f64;
            reach += length / (2. * w.z);
            rate += length * path.rate * (1. + path.soft) / (2. * w.z);
        }
        for (x, k) in W.into_iter().zip(m) {
            if k.spring <= 0. {
                return Err("the retention bound needs three positive springs");
            }
            reach += x * x / k.spring;
        }
        if !t.mechanical.is_finite()
            || !t.charge.is_finite()
            || t.charge * t.charge / (2. * reach) > t.mechanical + 1e-9 * (1. + t.mechanical)
        {
            return Err("invalid strain budget");
        }
        Ok(Self {
            origin: t.charge,
            energy: t.mechanical,
            reach,
            rate,
            springs: m.map(|x| x.spring),
            shears: m.map(|x| x.shear),
        })
    }
    /// The result covers EVERY step up to the horizon, including step zero.
    /// The pad covers small rounding variation, not certified interval arithmetic.
    pub fn through(self, time: u32) -> Envelope {
        let d = self.reach + 0.5 * self.rate * f64::from(time);
        let lambda = self.origin.abs() / d;
        let floor = 0.5 * self.origin.abs() * lambda;
        let twice = 2. * (self.energy + 1e-9 * (1. + self.energy) - floor);
        let at = |i: usize| {
            let a = W[i].abs() / self.springs[i];
            let r = (twice * (self.springs[i].recip() + self.shears[i].recip() - a * a / d)).sqrt();
            (lambda * a, r)
        };
        let upper = |i| {
            let (c, r) = at(i);
            c + r
        };
        let (c, r) = at(B);
        Envelope {
            centre: c - r,
            ends: upper(A).max(upper(C)),
            floor,
        }
    }
    /// Last consecutive whole unit of this sufficient test, capped by the caller.
    /// Expanding ellipsoids make the test monotone.
    pub fn guaranteed(self, cap: u32) -> Option<u32> {
        if !self.through(0).holds() {
            return None;
        }
        let (mut lo, mut hi) = (0, cap);
        while lo < hi {
            let t = lo + (hi - lo).div_ceil(2);
            if self.through(t).holds() {
                lo = t
            } else {
                hi = t - 1
            }
        }
        Some(lo)
    }
}

/// Common preparation. A zero denominator denotes a perfectly elastic road.
pub fn release(q: usize, denom: u32, hot: bool, both: bool) -> Result<(Chamber, Score)> {
    let left = Fibre {
        rate: if denom == 0 {
            0.
        } else {
            1. / f64::from(denom)
        },
        soft: if hot { 15. } else { 0. },
        ..Fibre::default()
    };
    let right = if both { left } else { Fibre::ideal() };
    let mut w = Chamber::new(pair(-1, 1, 0, 0., "near")?, q, [left, right])?;
    let mut s = Score::new(&w);
    for n in 1..=32 * 64 * q {
        let u = w.advance()?;
        s.observe(n, &w, &u);
        if n % (64 * q) == 0 {
            s.checkpoint(n, &w)?
        }
    }
    Ok((w, s))
}
