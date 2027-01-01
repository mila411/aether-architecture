#![forbid(unsafe_code)]
//! The terminal sign tests are conditional constructions, not prevalence estimates.
mod common;
use aether_notch::{
    study::{tick, Watch},
    twins::{distance, rewind, twin},
    Design, Machine, TEMP,
};
use common::Run;
use std::fmt::Write;
fn main() {
    let run = Run::start();
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    let mut original = w.warm(1206, TEMP, false);
    let r = Watch::finish(&w, &mut original);
    assert!(r.stored() && r.first == Some(370) && r.first_ridge == Some(1049));
    let mut s=String::from("guard,seed,flips,energy,q0,p0,start,ready,first,peak,swept,max_work,work,ridge_tick,crossings,side,stored,stable,delta,clean,error\n");
    let n = if run.small { 1 } else { 128 };
    for guard in [-1, 0, 12, 36] {
        for seed in 16384..16384 + n {
            let (end, nflip) = twin(&w, &original, guard, seed);
            let a = rewind(&w, &end);
            let ready = a.side(d) == 0 && a.confined(d);
            let mut y = a.clone();
            let r = Watch::finish(&w, &mut y);
            let delta = distance(&y, &end);
            let clean = ready && r.clean_gap() && r.stored() && delta < 1e-8;
            writeln!(s,"{guard},{seed},{nflip},{:.12},{:.12},{:.12},{},{ready},{},{:.12},{:.12},{:.12},{:.12},{},{},{},{},{},{delta:.6e},{clean},{:.6e}",
                a.energy(d),a.ink.q,a.ink.p,a.side(d),tick(r.first),r.peak,r.swept,r.max_work(),r.work(&y),tick(r.first_ridge),r.crossings,y.side(d),r.stored(),r.stable,r.error).unwrap();
        }
    }
    run.write("twins", &s);
}
