#![forbid(unsafe_code)]
//! Ebb. Piecewise affine light in cyclic phase order. A straight portion
//! is a description of a continuum, never a participant in a draw.
mod cascade;
pub use cascade::Cascade;
mod client;
pub use client::Standby;
mod energy;
mod field;
mod flux;
mod gauge;
pub use gauge::{gauge, Deformation};
mod meter;
mod mill;
mod minima;
pub use meter::{Account, Join, Meter, Pulse, Stroke};
pub use mill::{mill, Turn, Yield};
pub mod preparation;
mod press;
pub use press::{press, Output as PressOutput};
pub mod rough;
mod sections;
pub use field::{Arc, Field, Flight};
pub use flux::Flux;

/// Failure to resolve an event is distinct from an unbounded flight.
pub type Result<T> = std::result::Result<T, &'static str>;
