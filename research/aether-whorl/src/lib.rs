#![forbid(unsafe_code)]
//! Whorl. A junction can give away its orientation while it works.
//! The input to the mechanical law is a transverse velocity, never a date,
//! threshold, prescribed projection, polarity label or desired motion.

pub mod contact;
pub mod enclose;
pub mod late;
pub mod light;
mod pair;
pub mod release;
pub mod trial;
pub use pair::Pair;
pub type Result<T> = std::result::Result<T, &'static str>;
