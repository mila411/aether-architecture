#![forbid(unsafe_code)]
//! Shuttle. A finite instrument has two local present moments.
//! The medium transports fields. No clock reading travels with them.
pub mod bridge;
pub mod clock;
pub mod combined;
pub mod echo;
pub mod flight;
pub mod pairing;
pub mod resolution;
pub mod shuttle;
pub mod thermal;
pub use aether_selvage::Pair;
pub type Result<T> = std::result::Result<T, &'static str>;
