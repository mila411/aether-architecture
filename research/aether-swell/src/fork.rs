//! A source can be doubled, a path can be doubled, or a record can
//! be doubled. This is the optical part only. The source cross-sections
//! and both downstream ports are kept distinct.
use crate::{rack::sech2, Result};
use std::f64::consts::FRAC_1_SQRT_2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Single,
    Split,
    Independent,
    Reversed,
}
#[derive(Clone, Copy, Debug)]
pub struct Rays {
    pub sources: [f64; 2],
    pub arms: [f64; 2],
    pub ports: [f64; 2],
}
pub const AMPLITUDE: f64 = 1.08;
fn splitter([a, b]: [f64; 2]) -> [f64; 2] {
    [(a + b) * FRAC_1_SQRT_2, (a - b) * FRAC_1_SQRT_2]
}
fn launched(kind: Origin, separation: f64, t: f64) -> [f64; 2] {
    let a = AMPLITUDE * sech2(t);
    match kind {
        Origin::Single | Origin::Split => [a, 0.],
        Origin::Independent | Origin::Reversed => {
            let b = AMPLITUDE * sech2(t - separation);
            [
                FRAC_1_SQRT_2 * a,
                FRAC_1_SQRT_2 * if kind == Origin::Independent { b } else { -b },
            ]
        }
    }
}
/// Time is a coordinate along pre-existing characteristics. The
/// translated solutions extend through the entire negative half-line.
pub fn at(kind: Origin, separation: f64, t: f64) -> Result<Rays> {
    if !(0.0..=12.).contains(&separation) || !(-128.0..=128.).contains(&t) {
        return Err("outside the fork observation range");
    }
    let sources = launched(kind, separation, t);
    let early = launched(kind, separation, t - 4.);
    let arms = match kind {
        Origin::Single => splitter(early),
        Origin::Split => {
            let late = launched(kind, separation, t - 4. - separation);
            [splitter(early)[0], splitter(late)[1]]
        }
        Origin::Independent | Origin::Reversed => early,
    };
    Ok(Rays {
        sources,
        arms,
        ports: splitter(arms),
    })
}

/// Distinct maxima of the bright port of the split or matched pair.
/// In y=tanh(t-midpoint)^2 the profile is proportional to
/// (1-y)(1+c y)/(1-c y)^2 where c=tanh(separation/2)^2.
pub fn peaks(separation: f64) -> Result<Vec<f64>> {
    at(Origin::Split, separation, 0.)?;
    let center = 4. + separation * 0.5;
    let c = (separation * 0.5).tanh().powi(2);
    if c <= 1. / 3. {
        return Ok(vec![center]);
    }
    let offset = ((3. * c - 1.) / (c * (3. - c))).sqrt().atanh();
    Ok(vec![center - offset, center + offset])
}
