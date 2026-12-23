#![forbid(unsafe_code)]
//! A place lasts for one optical overlap. Only light leaves.
//! Names, interventions and comparisons across meetings live in the laboratory.

pub mod collector;
mod encounter;
pub mod optics;
mod pool;
mod radiance;
pub use radiance::Radiance;

pub use encounter::{energy, Encounter, Material, Mode, NORMAL};
pub use pool::{peak_bound, Draw, Pool};
