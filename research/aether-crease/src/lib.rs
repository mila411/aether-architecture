#![forbid(unsafe_code)]
//! Crease. Motion in a line can change both the flight and the next drive.
//! The launch, wall and return coordinates label the same ray.
//! None of the media is told when a comparison or turn has succeeded.
pub type Result<T> = std::result::Result<T, &'static str>;
pub mod alias;
pub mod arms;
pub mod drive;
pub mod echo;
pub mod guide;
pub mod inertia;
pub mod instruments;
pub mod proof;
