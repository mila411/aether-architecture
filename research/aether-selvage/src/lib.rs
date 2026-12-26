#![forbid(unsafe_code)]
//! Selvage. Two transverse guides push a common moving comparator.
//! All output load histories start at birth. No clock enters the contact.
pub mod arc;
pub mod experiment;
pub mod eye;
pub mod law;
pub mod load;
pub mod solver;
pub mod source;
pub use aether_whorl::Pair;
pub type Result<T> = std::result::Result<T, &'static str>;
