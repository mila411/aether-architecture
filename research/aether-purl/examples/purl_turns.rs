#![forbid(unsafe_code)]
mod common;
use aether_loom::lab::date;
use aether_purl::{
    lab::{thermal, RATE},
    press::{compare, floor, read, turn, Mode},
    Medium,
};
use std::fmt::Write;
fn main() {
    let run = common::Run::start();
    let mut out = String::from("seed,i,j,side,a,force_a,mode,k,b,ties,site,mark,force_b,result\n");
    let m = Medium::usual(RATE);
    for seed in 0..if run.small { 96 } else { 2048 } {
        let w = thermal(seed, 1.);
        let h = read(m, w, true);
        if h.result::<16>() != "repeat" {
            continue;
        }
        let i = h.first.unwrap().event.i;
        let r = h.second.unwrap();
        if floor(r) == 0. {
            continue;
        }
        for mode in [Mode::Axial, Mode::Light, Mode::Third] {
            for k in 1..32 {
                if run.small && k % 8 != 0 {
                    continue;
                }
                let q = turn(w, i, mode, k);
                assert_eq!(w.local(r.event.i), q.local(r.event.i));
                assert!((w.energy() - q.energy()).abs() < 1e-12);
                let other = read(m, q, false);
                let p = other.first.unwrap_or_default();
                let e = p.event;
                writeln!(
                    out,
                    "{seed},{i},{},{},{},{:.13e},{},{k},{},{},{},{},{:.13e},{}",
                    r.event.i,
                    r.event.side,
                    r.event.t,
                    floor(r),
                    mode.name(),
                    date(other.first.map(|_| e.t)),
                    e.ties,
                    date((e.ties == 1).then_some(e.i)),
                    e.side,
                    floor(p),
                    compare(h, other)
                )
                .unwrap();
            }
        }
    }
    run.write("turns", &out);
}
