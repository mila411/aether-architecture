#![forbid(unsafe_code)]
//! Test the return path and report the boundaries of the chosen examples.
include!("book/row.rs");
#[path = "book/files.rs"]
mod files;
#[path = "book/limits.rs"]
mod limits;
#[path = "book/returns.rs"]
mod returns;

use aether_trestle::bench::{fresh, History};
use files::{save, MESHES};

fn main() {
    let (dir, sample) = files::arguments();
    let v = fresh(History::Bare).unwrap().0.speed;
    returns::run(&dir, sample, v);
    limits::run(&dir, sample, v);
}
