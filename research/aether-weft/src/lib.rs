#![forbid(unsafe_code)]
//! Weft. A site contains transverse populations. There is no incident
//! direction, source, clock, particle label or choice in a collision.
//! The instruments and comparison with fresh choices are separate.
pub mod elastic;
pub mod evidence;
pub mod gaps;
mod motion;
pub mod string;
pub use motion::{Cell, Material, Pocket, Site, A, B, EMPTY, HEAD, PAIR, UNIT};
pub mod harvest;
pub mod reading;
pub mod relay;
mod ring;
pub use ring::{Orbit, Ring};
pub type Result<T> = std::result::Result<T, &'static str>;
