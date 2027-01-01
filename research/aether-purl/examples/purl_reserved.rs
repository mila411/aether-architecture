#![forbid(unsafe_code)]
mod common;
#[path = "common/criterion.rs"]
mod criterion;
use aether_purl::{design::SETTINGS, lab::RATE};
use criterion::pair;
fn main() {
    let run = common::Run::start();
    let mut out = criterion::header();
    for s in SETTINGS {
        if run.small && !matches!(s.seed, 915 | 80) {
            continue;
        }
        for rate in [RATE, 128, 256, 512] {
            pair(&mut out, s, 0, 0, rate);
        }
        for bits in [24, 16, 8, 4] {
            for seed in 49152..if run.small { 49154 } else { 49216 } {
                pair(&mut out, s, seed, bits, RATE);
            }
        }
    }
    run.write("reserved", &out);
}
