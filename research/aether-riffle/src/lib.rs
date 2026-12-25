#![forbid(unsafe_code)]
//! A state consists only of local populations. Directions exist between
//! a collision and the next arrival. The population law has no random
//! seed, slot identity, event log, clock reading or stored launch pattern.

mod gas;
pub use gas::{Cell, Field, Mixer, Outcomes, FOUR, SIX};
pub mod bed;
pub mod four;
pub mod hand;
pub mod passage;
pub mod retention;
pub mod shell;
