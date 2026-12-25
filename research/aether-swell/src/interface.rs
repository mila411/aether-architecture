//! Projections for comparison with conventional processes. The
//! mechanical and optical laws never depend on these records.
use crate::{
    enclosure::{Certificate, Interval, SCALE},
    shaft::Route,
    Result,
};

pub fn presence(velocity: f64) -> Result<i32> {
    if !velocity.is_finite() {
        return Err("nonfinite velocity");
    }
    Ok(if velocity == 0. { 0 } else { 2 })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reader {
    Order,
    Contrast,
}
impl Reader {
    /// A single reading with no age, strength, event count or prior.
    /// Naming a waveform from the result requires external calibration.
    pub fn read(self, [a, b]: [f64; 2]) -> Result<&'static str> {
        if [a, b].iter().any(|v| !v.is_finite() || *v < 0.) {
            return Err("expected nonnegative powers");
        }
        Ok(match self {
            Self::Order if a > b => "left",
            Self::Order if b > a => "right",
            Self::Order => "even",
            Self::Contrast if (a - b).abs() > 0.125 => "high",
            Self::Contrast => "low",
        })
    }
}

fn count(x: Interval) -> Result<u128> {
    if x.low / SCALE != x.high / SCALE || (x.low > 0 && x.low % SCALE == 0) || x.low > x.high {
        return Err("no certificate for a unique number of turns");
    }
    Ok(x.low / SCALE)
}
/// No party inside the medium knows its lifetime travel. This reporter
/// exposes only one W per completed pitch to an external audit stream.
pub fn turns(c: Certificate, route: Route) -> Result<[u128; 2]> {
    let first = if route == Route::Locked {
        0
    } else {
        count(c.first)?
    };
    let b = if route == Route::Coupled {
        c.second
    } else {
        c.locked_second
    };
    Ok([first, count(b)?])
}
