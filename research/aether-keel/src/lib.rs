#![forbid(unsafe_code)]
//! Keel. Give the two ends of a journey the momentum the light has lost.

pub mod balance;
pub mod bench;
pub mod mechanics;
pub mod ray;

pub type Result<T> = std::result::Result<T, &'static str>;
pub mod fixtures;
pub mod relay;
pub mod release;
pub mod survey;
