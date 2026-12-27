#![forbid(unsafe_code)]
//! A mass can strike twice without knowing that it has struck once.
pub mod contact;
pub use aether_chime::{line::Line, Result};

pub fn width(n: usize) -> Result<f64> {
    if !(64..=4096).contains(&n) || !n.is_power_of_two() {
        return Err("use a power of two from 64 to 4096");
    }
    Ok(1. / n as f64)
}
pub mod instrument;
pub mod lab;
pub mod loopback;
pub mod observer;
pub mod orbit;
