//! Equal-energy alternatives at release. The sites, dates and reports
//! label experiments. They never enter the autonomous law.
use super::{
    lab::{substeps, Audit, History, Report, Ring, END},
    Medium,
};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    Axial,
    Light,
    Third,
}
impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Axial => "axial",
            Self::Light => "light",
            Self::Third => "third",
        }
    }
}

/// Rotate only two relative velocity components on a single triple.
/// A uniform translation is orthogonal to both.
pub fn turn(mut w: Ring, i: usize, mode: Mode, k: usize) -> Ring {
    assert!(i < 16 && k < 32);
    let sites = [(i + 15) % 16, i, (i + 1) % 16];
    let v = sites.map(|j| match mode {
        Mode::Axial => w.line.0[j].a,
        Mode::Light => w.line.0[j].b,
        Mode::Third => w.wave[j].p,
    });
    let u = (v[0] - v[2]) * FRAC_1_SQRT_2;
    let z = (2. * v[1] - v[0] - v[2]) / 6f64.sqrt();
    let (s, c) = (TAU * k as f64 / 32.).sin_cos();
    let a = ((c - 1.) * u - s * z) * FRAC_1_SQRT_2;
    let b = (s * u + (c - 1.) * z) / 6f64.sqrt();
    for (j, d) in sites.into_iter().zip([a - b, 2. * b, -a - b]) {
        match mode {
            Mode::Axial => w.line.0[j].a += d,
            Mode::Light => w.line.0[j].b += d,
            Mode::Third => w.wave[j].p += d,
        }
    }
    w
}

/// Stop the *laboratory* at its first or second report. The local
/// force has acted on the chord throughout, even before any report.
pub fn read(m: Medium, mut w: Ring, two: bool) -> History {
    let mut a = Audit::default();
    for t in 0..=END {
        let lo = if t == 0 {
            f64::INFINITY
        } else {
            a.interval(m, &mut w, substeps(m))
        };
        a.observe(t, m, &w, lo);
        if a.history.second.is_some() || (!two && a.history.first.is_some()) {
            break;
        }
    }
    a.history
}
/// Positive and negative values are signed minima in magnitude over a
/// whole sampled hold. Zero includes sign changes and zero reaction.
pub fn floor(r: Report) -> f64 {
    if r.min > 0. {
        r.min
    } else if r.max < 0. {
        r.max
    } else {
        0.
    }
}
pub fn compare(a: History, b: History) -> &'static str {
    if a.result::<16>() != "repeat" {
        return "past";
    }
    let right = a.second.unwrap();
    if b.initial > 0 {
        return "initial";
    }
    let Some(left) = b.first else { return "none" };
    if left.event.ties != 1 {
        return "tie";
    }
    if left.event.i != right.event.i {
        return "site";
    }
    if left.event.side != right.event.side {
        return "side";
    }
    let f = floor(right);
    let g = floor(left);
    if f == 0. || g == 0. {
        return "mixed";
    }
    if f * g > 0. {
        return "same";
    }
    if f > 0. {
        "out"
    } else {
        "in"
    }
}
