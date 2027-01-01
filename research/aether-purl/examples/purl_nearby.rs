#![forbid(unsafe_code)]
mod common;
#[path = "common/criterion.rs"]
mod criterion;
use aether_purl::design::Setting;
use std::fmt::Write;

fn main() {
    let run = common::Run::start();
    let design = Setting::for_seed(1118).unwrap();
    let mut out = format!("divisor,{}", criterion::header());
    for seed in 65536..if run.small { 65537 } else { 65568 } {
        for factor in [1, 4, 16, 64, 256, 1024, 4096] {
            for rate in [128, 512, 2048] {
                if run.small && (factor != 1 && factor != 256 || rate != 128) {
                    continue;
                }
                if rate == 2048 && seed % 8 != 0 {
                    continue;
                }
                write!(out, "{factor},").unwrap();
                if factor == 1 {
                    criterion::pair(&mut out, design, seed, 24, rate);
                } else {
                    criterion::scaled(&mut out, design, seed, 24, rate, 1. / f64::from(factor));
                }
            }
        }
    }
    run.write("neighbourhood", &out);
}
