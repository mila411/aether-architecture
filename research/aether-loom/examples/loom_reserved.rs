#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    lab::RATE,
    shuttle::{grid, row, selected, trial, Launch, KEYS},
};
use common::Run;
fn main() {
    let run = Run::start();
    let mut s = format!("{KEYS}\n");
    let c = selected();
    assert_eq!(grid()[c.id], c);
    for temp in [
        0.,
        1. / 65536.,
        1. / 4096.,
        1. / 256.,
        1. / 16.,
        1. / 4.,
        1.,
    ] {
        for seed in 8192..if temp == 0. {
            8193
        } else if run.small {
            8194
        } else {
            8704
        } {
            for k in [
                Launch::Both,
                Launch::Axial,
                Launch::Light,
                Launch::None,
                Launch::Reverse,
            ] {
                s += &row(c, seed, temp, k, trial(c, seed, temp, k, RATE));
            }
        }
    }
    run.write("reserved", &s);
}
