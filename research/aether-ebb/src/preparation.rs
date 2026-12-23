//! Specified inputs. No part of the solver consults a recipe or a
//! reference time to decide when the next meeting will happen.
use crate::{Arc, Field, Result};

/// Equal slopes. The bias changes the widths of the rising portions.
pub fn fork(delta: f64) -> Result<Field> {
    if !(delta.is_finite() && delta.abs() < 3.) {
        return Err("bias outside (-3,3)");
    }
    let a = (3. + delta) / 2.;
    let b = (3. - delta) / 2.;
    Field::new(vec![
        Arc {
            width: a,
            start: -a,
            finish: a,
        },
        Arc {
            width: 1.5,
            start: a,
            finish: -b,
        },
        Arc {
            width: b,
            start: -b,
            finish: b,
        },
        Arc {
            width: 1.5,
            start: b,
            finish: -a,
        },
    ])
}

/// Two disjoint disturbances. The rising and falling limbs each
/// have unit width. Neither can reach a jump above one on its own.
pub fn pair(gap: f64) -> Result<Field> {
    if !(0. ..=6.).contains(&gap) {
        return Err("gap outside [0,6]");
    }
    Field::new(
        [
            (1., 0., 1.),
            (1., 1., 0.),
            (gap, 0., 0.),
            (1., 0., -1.),
            (1., -1., 0.),
            (6. - gap, 0., 0.),
        ]
        .into_iter()
        .filter(|p| p.0 > 0.)
        .map(|(width, start, finish)| Arc {
            width,
            start,
            finish,
        })
        .collect(),
    )
}

/// Launch a signed second harmonic, allow it to move without crossing,
/// then add the same fundamental in either case. Return only the two
/// sampled profiles for external energy accounting. The solver receives
/// their pointwise sum. Reflection and repetition preserve exact zeros.
pub fn waves(n: usize, sign: f64, age: f64) -> Result<(Vec<f64>, Vec<f64>)> {
    use std::f64::consts::TAU;
    if !(8..=65536).contains(&n) || n % 4 != 0 || sign.abs() != 1. || !(0. ..0.5).contains(&age) {
        return Err("need a multiple of four, a sign and age in [0,1/2)");
    }
    let mut old = vec![0.; n];
    let mut fresh = vec![0.; n];
    for i in 1..=n / 4 {
        let x = TAU * i as f64 / n as f64;
        fresh[i] = -x.sin();
        fresh[n - i] = -fresh[i];
        fresh[n / 2 - i] = fresh[i];
        fresh[n / 2 + i] = -fresh[i];
        if i < n / 4 {
            // Invert x=b+age*u(b) on the increasing characteristic map.
            let (mut lo, mut hi) = (0., TAU / 4.);
            if age == 0. {
                (lo, hi) = (x, x);
            }
            loop {
                let b = (lo + hi) / 2.;
                if b == lo || b == hi {
                    old[i] = sign * (2. * b).sin();
                    break;
                }
                if b + age * sign * (2. * b).sin() < x {
                    lo = b;
                } else {
                    hi = b;
                }
            }
            old[n / 2 - i] = -old[i];
            old[n / 2 + i] = old[i];
            old[n - i] = -old[i];
        }
    }
    Ok((old, fresh))
}

/// Redistribute the positive bases of four triangles on period twelve.
/// The first knot is 1-2b ahead of the laboratory aperture. The field
/// contains no sampling site, horizon or listening instrument.
pub fn aperture(b: f64) -> Result<Field> {
    if !(-0.125..=0.125).contains(&b) {
        return Err("aperture imbalance outside range");
    }
    let mut v = vec![];
    for (m, a) in [(1. + b, 1.), (1., -1.), (1. - b, 1.), (1., -1.)] {
        v.push(Arc {
            width: m,
            start: 0.,
            finish: a,
        });
        v.push(Arc {
            width: m,
            start: a,
            finish: 0.,
        });
    }
    v.push(Arc {
        width: 4.,
        start: 0.,
        finish: 0.,
    });
    Field::new(v)
}

/// Matched velocity distributions. Reflect just the interior of the
/// positive half and extend both profiles by odd symmetry.
pub fn reordered(reverse: bool) -> Result<Field> {
    let (a, b) = if reverse { (3., 2.) } else { (2., 3.) };
    Field::through(10., &[0., 1., a, b, 1., 0., -1., -b, -a, -1.])
}
