#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    lab::RATE,
    shuttle::{grid, row, trial, Launch, KEYS},
};
use common::Run;
// Ranked by the minimum cold reserve in screen.csv. The archive
// checker redoes the ranking. No example reads any CSV input.
const SHORTLIST: [usize; 24] = [
    2001, 1788, 1103, 782, 1111, 1752, 1856, 667, 765, 778, 894, 1902, 1097, 779, 774, 1864, 1064,
    1780, 983, 2005, 992, 1989, 974, 1886,
];
fn main() {
    let run = Run::start();
    let mut s = format!("{KEYS}\n");
    let grid = grid();
    for &i in SHORTLIST
        .iter()
        .take(if run.small { 2 } else { SHORTLIST.len() })
    {
        let cfg = grid[i];
        for temp in [1. / 4096., 1. / 256.] {
            for seed in 4096..if run.small { 4098 } else { 4112 } {
                let v = trial(cfg, seed, temp, Launch::Both, RATE);
                s += &row(cfg, seed, temp, Launch::Both, v);
            }
        }
    }
    run.write("train", &s);
}
