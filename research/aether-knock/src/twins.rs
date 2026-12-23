//! Two paid optical preparations. All tuning belongs to the laboratory.
use crate::medium::{Law, Light, Line, Rotor};
use crate::record::Sample;
use std::f64::consts::{FRAC_PI_4, PI, TAU};

pub const BONDS: usize = 14;
pub const GAIN: u32 = 4096;
pub const DEADLINE: usize = 3;

pub fn material() -> Law {
    Law {
        exposure: 1.,
        overlap: 1. / 128.,
        ..Law::default()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Setting {
    pub site: usize,
    pub alpha: f64,
}

impl Setting {
    pub fn beams(self) -> Light {
        Light::new(16. * self.alpha.cos(), 16. * self.alpha.sin())
    }
}

/// Choose the split of a previous paid drive. No slot inside the medium
/// can call this routine or count how many times a rotor turned.
pub fn aim(law: Law, site: usize, angle: f64) -> Setting {
    let reached = |alpha| {
        law.meet(Rotor::default(), Setting { site, alpha }.beams())
            .after
            .q
    };
    let (mut lo, mut hi) = (0., FRAC_PI_4);
    assert!(angle >= 0. && angle <= reached(hi));
    for _ in 0..55 {
        let mid = (lo + hi) * 0.5;
        if reached(mid) < angle {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Setting { site, alpha: hi }
}
pub fn aligned(law: Law) -> [Setting; 2] {
    [aim(law, 2, 3. * PI), aim(law, 3, 2.5 * PI)]
}

#[derive(Clone, Debug)]
pub struct Prepared {
    pub line: Line,
    pub drive: Light,
    pub paid: f64,
    pub collected: f64,
    pub removed: f64,
    pub first: Rotor,
    pub former_turns: f64,
}

/// Illuminate a resting loop from its mouths. After one further contact,
/// hand the entire line to the next instrument. Removal is optional.
pub fn prepare(law: Law, setting: Setting, collect: bool) -> Prepared {
    let mut line = Line::new(BONDS, law);
    let mut paid = 0.;
    let mut collected = 0.;
    let drive = setting.beams();
    let site = setting.site;
    assert!((1..=BONDS / 2).contains(&site));
    let mut first = Rotor::default();
    for t in 0..=BONDS - site {
        let x = Light::new(
            if t == BONDS - 2 * site { drive.a } else { 0. },
            if t == 0 { drive.b } else { 0. },
        );
        paid += x.energy();
        collected += line
            .observe(x, false, |i, c| {
                if t == BONDS - site - 1 && site == i {
                    first = c.after
                }
            })
            .energy();
    }
    let removed = if collect { line.drain() } else { 0. };
    Prepared {
        line,
        drive,
        paid,
        collected,
        removed,
        first,
        former_turns: first.q / TAU,
    }
}

/// Set the price of the common question once for both worlds.
pub fn matched_probe(law: Law, ghost: Setting) -> f64 {
    let past = prepare(law, ghost, true);
    let state = past.line.motion()[ghost.site - 1];
    -law.meet(state, Light::DARK).out.b
}

pub fn listen(mut line: Line, x: f64, count: usize) -> Vec<Sample> {
    crate::bench::expose(&mut line, count, |past| {
        if past.is_empty() {
            Light::new(x, 0.)
        } else {
            Light::DARK
        }
    })
}
pub fn changed(a: &[Sample], b: &[Sample], gain: Option<u32>) -> Option<usize> {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).position(|(&a, &b)| match gain {
        None => a.values().map(f64::to_bits) != b.values().map(f64::to_bits),
        Some(k) => a.read(k).expect("sample in range") != b.read(k).expect("sample in range"),
    })
}
