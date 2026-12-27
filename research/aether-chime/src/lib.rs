#![forbid(unsafe_code)]
//! A returning field has to pay for itself. No messages travel beside it.
pub mod end;
pub mod line;

pub use aether_yoke::order::CATCH;
pub use aether_yoke::{Result, COST, STROKE};
pub const MARGIN: f64 = 1e-5;

pub(crate) fn spacing(n: usize) -> Result<f64> {
    if !n.is_power_of_two() || !(64..=4096).contains(&n) {
        return Err("use 64 to 4096 strips per unit, in powers of two");
    }
    Ok(1. / n as f64)
}

pub mod bench;
pub mod rocker;
pub mod series;

pub mod duet;

pub mod arm;
pub mod drive;

pub mod listen;

pub mod wire;
