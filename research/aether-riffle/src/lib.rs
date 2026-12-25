#![forbid(unsafe_code)]
//! Riffle rebuilds signed motion at each meeting. The main collision
//! law stores only local sums. It has no seed, slot identity, clock,
//! history or target. The mirror, partial retention, distinct population
//! experiments and analytic continuum are explicitly separate controls.

mod gas;
pub use gas::{Cell, Field, Mixer, Outcomes, FOUR, SIX};
pub mod bed;
pub mod contact;
pub mod continuous;
pub mod four;
pub mod hand;
pub mod passage;
pub mod retention;
pub mod shell;
