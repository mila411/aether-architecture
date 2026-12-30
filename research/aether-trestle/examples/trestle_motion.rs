#![forbid(unsafe_code)]
//! First-sheet trajectories, interventions and independent preparations.
include!("book/row.rs");
#[path = "book/files.rs"]
mod files;
#[path = "book/motion.rs"]
mod motion;
#[path = "book/relief.rs"]
mod relief;
#[path = "book/terminal.rs"]
mod terminal;
use aether_trestle::bench::{fresh, History};
use files::{save, MESHES};
fn main() {
    let (dir, sample) = files::arguments();
    let v = fresh(History::Bare).unwrap().0.speed;
    motion::run(&dir, sample, v);
    relief::run(&dir, sample, v);
    terminal::run(&dir, sample, v)
}
