#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    lab::RATE,
    shuttle::{grid, row, trial, Launch, KEYS},
};
use common::Run;
fn main() {
    let run = Run::start();
    let mut s = format!("{KEYS}\n");
    for c in grid() {
        if run.small && !c.id.is_multiple_of(233) {
            continue;
        }
        let v = trial(c, 0, 0., Launch::Both, RATE);
        s += &row(c, 0, 0., Launch::Both, v);
    }
    run.write("screen", &s);
}
