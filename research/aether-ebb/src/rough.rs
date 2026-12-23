//! A bounded initial velocity with no limit at one phase. Every dyadic
//! interior has unit amplitude. The yield stress is one. Microscopic work
//! has no first onset, even though a positive stroke has a first date.
use crate::{flux::root, Arc, Field, Result};

#[derive(Debug, Default, Clone, Copy)]
pub struct Exposure {
    pub open: usize,
    pub power: f64,
    pub work: f64,
}

fn per_width(r: f64) -> f64 {
    // r = time / width. Integrate the local excess power from r=1/4.
    // The factored expression is regular immediately after opening.
    let d = r - 0.25;
    d * ((1. + d) / (6. * (0.5 + d).powi(2)) - 1. / 12.)
}

/// External section through the exact solution. The infinite tail
/// already below threshold integrates as a geometric series.
pub fn exposure(t: f64) -> Result<Exposure> {
    if !t.is_finite() || t < 0. {
        return Err("invalid section time");
    }
    let mut out = Exposure::default();
    if t == 0. {
        return Ok(out);
    }
    let mut w = 0.5;
    loop {
        let r = t / w;
        if r >= 0.75 {
            out.work += w / 6.;
            return Ok(out);
        }
        if r >= 0.25 {
            out.open += 1;
            out.power += ((r + 0.25).recip().powi(3) - 1.) / 12.;
            out.work += w * per_width(r);
        }
        w *= 0.5;
        if w == 0. {
            return Err("unresolved section");
        }
    }
}

/// An independent load at each shock. A stroke cannot use another
/// shock's work. The laboratory orders the paid strokes after the fact.
/// The price, never a drawing resolution, gives the lowest active width.
pub fn strokes(price: f64) -> Result<Vec<f64>> {
    if !(price > 0. && price.is_finite()) {
        return Err("positive price required");
    }
    let mut w = 0.5;
    let mut due = vec![];
    while w / 12. >= price {
        let mut n = 1;
        while n as f64 * price <= w / 12. {
            if due.len() >= 1_000_000 {
                return Err("stroke list outside range");
            }
            let target = n as f64 * price / w;
            let r = if target == 1. / 12. {
                0.75
            } else {
                0.25 + root(Some(0.5), |d| per_width(0.25 + d) >= target)?
            };
            due.push(w * r);
            n += 1;
        }
        w *= 0.5;
    }
    due.sort_by(f64::total_cmp);
    Ok(due)
}

/// For comparison only. Replace the unrepresented portion by rest.
pub fn truncate(n: u32) -> Result<Field> {
    if n > 52 {
        return Err("truncation outside precision");
    }
    let mut w = 2f64.powi(-(n as i32));
    let mut v = vec![Arc {
        width: w,
        start: 0.,
        finish: 0.,
    }];
    while w < 1. {
        v.extend([
            Arc {
                width: w / 4.,
                start: 0.,
                finish: 1.,
            },
            Arc {
                width: w / 2.,
                start: 1.,
                finish: -1.,
            },
            Arc {
                width: w / 4.,
                start: -1.,
                finish: 0.,
            },
        ]);
        w *= 2.;
    }
    Field::new(v)
}
