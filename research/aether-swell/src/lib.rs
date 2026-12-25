#![forbid(unsafe_code)]
//! Swell. Continuous contacts. A peak, a detector reading and a
//! completed displacement belong to different measurements.
//! Neither a clock edge nor a completion enters a constitutive law.
pub type Result<T> = std::result::Result<T, &'static str>;

pub mod crossing;
pub mod ellipse;
pub mod enclosure;
pub mod fork;
pub mod interface;
pub mod loop_line;
pub mod melt;
pub mod rack;
pub mod resonator;
pub mod shaft;
pub mod source;
pub mod tap;
