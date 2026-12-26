//! Challenge the reader that sees every whole turn, including its
//! place and age. The fit is a laboratory operation on separate trials.
use crate::{
    contact::Mount,
    light::{Line, Past, LENGTH},
    release::{Query, Silence, WIDTH},
    trial::{pass, Reading},
    Result,
};

pub const SHORTENED: f64 = LENGTH * 1023. / 1024.;

#[derive(Clone, Copy, Debug)]
pub enum OldLight {
    Shortened,
    Tilt { at: usize, radians: f64 },
}
impl OldLight {
    /// No later inquiry. The second control keeps every old input power
    /// and changes just the polarization of the remaining launch.
    pub fn alone(self, n: usize) -> Result<Reading> {
        if !(256..=16384).contains(&n) {
            return Err("unsupported resolution");
        }
        let wave = |t| Past::Positive.field(t);
        let lines = match self {
            Self::Shortened => vec![Line::sample(SHORTENED, 8 * n, wave)?],
            Self::Tilt { at, radians } => {
                if !(1..8).contains(&at) || !radians.is_finite() || radians.abs() > 0.1 {
                    return Err("invalid change to the old light");
                }
                let t = at as f64;
                vec![
                    Line::sample(t, at * n, wave)?,
                    Line::sample(LENGTH - t, (8 - at) * n, |u| wave(t + u).rotate(radians))?,
                ]
            }
        };
        pass(Mount::FREE, 0., &lines, |_| {})
    }
    pub fn width(self) -> f64 {
        match self {
            Self::Shortened => SHORTENED,
            Self::Tilt { .. } => LENGTH,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Receipt {
    pub site: &'static str,
    pub age: f64,
}
impl Receipt {
    pub fn only(r: Reading, width: f64) -> Result<Self> {
        let w = r.end.ledger().work;
        let d = Silence::after(r.end)?;
        let f = d.limit();
        if !width.is_finite() || width <= 0. || w.0.max(w.1) >= 1. || f.0.max(f.1) >= 2. {
            return Err("more than one possible turn");
        }
        let (site, time) = d.sole()?.ok_or("no whole turn")?;
        Ok(Self {
            site,
            age: width + time,
        })
    }
}

/// Bracket the amplitude for a single new inquiry after the intact past.
/// No amplitude selection or adjustment occurs inside a run.
pub fn match_age(
    old: OldLight,
    profile: Query,
    mut lo: f64,
    mut hi: f64,
    n: usize,
) -> Result<(f64, Receipt, Receipt)> {
    let target = Receipt::only(old.alone(n)?, old.width())?;
    let launch = |e| -> Result<Receipt> {
        let r = profile.illuminate(Past::Positive, e, Mount::FREE, n)?;
        let x = Receipt::only(r, LENGTH + WIDTH)?;
        if x.site != target.site {
            return Err("different sites");
        }
        Ok(x)
    };
    if lo >= hi || launch(lo)?.age <= target.age || launch(hi)?.age >= target.age {
        return Err("unbracketed age");
    }
    for _ in 0..38 {
        let mid = (lo + hi) / 2.;
        if launch(mid)?.age > target.age {
            lo = mid
        } else {
            hi = mid
        }
    }
    let e = (lo + hi) / 2.;
    let x = launch(e)?;
    if (x.age - target.age).abs() > 1e-7 * target.age {
        return Err("unresolved fit");
    }
    Ok((e, target, x))
}
