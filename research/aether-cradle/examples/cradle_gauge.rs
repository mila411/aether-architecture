#![forbid(unsafe_code)]
//! Check directional claims against direct energy transfer, including
//! a chamber in which the substep order changes during the reading.
mod common;
use aether_cradle::{lab::Source, sight::Reading, Cradle, Flow, Setting};
use common::Run;
use std::fmt::Write;
const GRID: [f64; 7] = [0., 1e-8, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2];
#[derive(Clone, Copy, Default)]
struct Score {
    naive: f64,
    stable: f64,
    lo: f64,
    hi: f64,
    known_lo: f64,
    known_hi: f64,
    first: usize,
    second: usize,
    lost: usize,
    active: usize,
    forced: usize,
    blind: usize,
    identified: usize,
    risk: f64,
}
fn trial(rate: usize, order: &str, case: &str, out: &mut String) {
    let rigs = [false, true].map(|swapped| {
        Cradle::new(Setting {
            swapped,
            rate,
            ..Setting::default()
        })
        .unwrap()
    });
    let scales = rigs.each_ref().map(|w| w.scale());
    let w = &rigs[0];
    let warm = w.warm(0, 20.);
    let mut x = if case == "blank" {
        warm.clone()
    } else {
        w.write(&warm, Source::Like, 20., true)
    };
    let mut scores = [Score::default(); GRID.len()];
    let start = w.received(&x);
    let g = w.gauge();
    let mut truth = 0.;
    for t in 0..128 * rate {
        let swapped = match order {
            "hand" => false,
            "probe" => true,
            "mixed" => t % 3 == 1,
            _ => unreachable!(),
        };
        let k = usize::from(swapped);
        let p = Reading::at(&x);
        let mut flow = Flow::default();
        rigs[k].metered(&mut x, &mut flow);
        let v = flow.net();
        truth += v;
        let q = Reading::at(&x);
        for (step, s) in GRID.into_iter().zip(&mut scores) {
            let a = p.round(step);
            let b = q.round(step);
            let raw = scales[k].infer(a, b).net();
            let stable = g.estimate(a, b, swapped);
            let known = g.bound(a, b, step, Some(swapped)).unwrap();
            let any = g.bound(a, b, step, None).unwrap();
            s.naive += raw;
            s.stable += stable;
            s.lo += any.low;
            s.hi += any.high;
            s.known_lo += known.low;
            s.known_hi += known.high;
            s.identified += usize::from(g.bound(a, b, step, Some(!swapped)).is_none());
            s.risk = s.risk.max(known.low - v).max(v - known.high);
            assert!(any.low <= known.low && any.high >= known.high);
            if v.abs() > 1e-9 {
                s.active += 1;
                s.first += usize::from(raw.abs() > 1e-9 && raw * v < 0.);
                s.second += usize::from(stable.abs() > 1e-9 && stable * v < 0.);
                s.lost += usize::from(stable.abs() <= 1e-9);
                s.forced += usize::from(known.sign().is_some());
                if let Some(dir) = any.sign() {
                    assert!(f64::from(dir) * v > 0.);
                    s.blind += 1;
                }
            }
        }
    }
    assert!((w.received(&x) - start - truth).abs() < 1e-8);
    for (q, s) in GRID.into_iter().zip(scores) {
        assert!(s.risk < 1e-11);
        writeln!(out,"{case},{rate},{order},{q:.8},{},{},{truth:.12},{:.12},{:.12},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.6e}",128*rate,
            s.active,s.naive,s.stable,s.first,s.second,s.lost,s.forced,s.blind,s.identified,s.known_lo,s.known_hi,s.lo,s.hi,s.risk).unwrap();
    }
}
fn main() {
    let run = Run::start();
    let mut out=String::from("case,rate,order,quantum,ticks,active,truth,raw,stable,raw_flips,stable_flips,silent,forced,unknown,identified,lower,upper,either_low,either_high,miss\n");
    for rate in [8, 16, 32, 64, 128, 256, 512] {
        if run.small && !matches!(rate, 32 | 512) {
            continue;
        }
        for order in ["hand", "probe", "mixed"] {
            for case in ["like", "blank"] {
                if run.small && case == "blank" {
                    continue;
                }
                trial(rate, order, case, &mut out);
            }
        }
    }
    run.write("intervals", &out);
}
