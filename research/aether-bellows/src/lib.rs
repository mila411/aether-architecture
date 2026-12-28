#![forbid(unsafe_code)]
//! Bellows. A reflection takes place inside a moving surface.
pub mod anvil;
mod load;
mod motion;
pub mod optics;
pub mod press;
pub mod trio;
pub use load::Load;
pub use motion::{Body, Ledger, Light, Motion};
pub type Result<T> = std::result::Result<T, &'static str>;
