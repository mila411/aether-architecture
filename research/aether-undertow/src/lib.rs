#![forbid(unsafe_code)]
//! A closed kinetic aether. The light is a projection of the current motion.
//! All coordinates, speeds, energies and displacements are dimensionless.
//! Analytic flight and the sampled controls are deliberately separate.

mod field;
mod sheet;

pub use field::{Launch, Profile, Reading};
pub use sheet::Sheet;

mod mouth;
pub use mouth::{Channel, Mouth, Opening, Run, Transfer};

mod current;
pub use current::Current;

mod directions;
pub use directions::{central_wave, compound_wave};

pub mod exchange;
pub mod rotor;

mod curve;
pub use curve::Bend;
