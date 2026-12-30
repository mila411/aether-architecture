#![forbid(unsafe_code)]
//! Comparisons with fixed supports and the two floating scales.
#[path = "book/files.rs"]
mod files;
#[path = "book/previous.rs"]
mod previous;
#[path = "book/rulers.rs"]
mod rulers;
use aether_trestle::bench::{fresh, History};
use files::{save, MESHES};
fn main() {
    let (dir, sample) = files::arguments();
    rulers::run(&dir, sample);
    let (s, _) = fresh(History::Bare).unwrap();
    previous::run(&dir, sample, s.speed)
}
