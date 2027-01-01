#![forbid(unsafe_code)]
//! Can the whole chamber be too poor to pay for one visit?
mod common;
use aether_notch::{
    study::{tick, Watch},
    Design, Machine, World, TEMP,
};
use common::Run;
use std::{f64::consts::TAU, fmt::Write};

fn row(s: &mut String, seed: u64, case: &str, w: &Machine, mut x: World) {
    let d = w.design();
    let e = x.energy(d);
    // This is the energy of *everything*, including the new mass.
    assert!(e < 0.5 && x.side(d) == 0);
    let a = x.ink;
    let p = x.line.speed(aether_cradle::F);
    let ready = x.confined(d);
    let r = Watch::finish(w, &mut x);
    assert!(r.clean_gap() && r.swept <= (2. * e).sqrt() + 1e-9);
    writeln!(s,"{case},{seed},{},{e:.12},{:.12},{:.12},{:.12},{p:.12},{ready},{:.12},{:.12},{:.12},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.6e}",
       d.ridge,(2.*e).sqrt(),a.q,a.p,r.swept,r.max_work(),r.work(&x),tick(r.first_ridge),r.crossings,tick(r.first_held),x.side(d),r.stored(),
       r.hold,r.stable,x.record_energy(d),r.pen.sent,r.pen.back,r.error).unwrap();
}
fn main() {
    let run = Run::start();
    let mut s=String::from("case,seed,ridge,energy,ceiling,q0,p0,f_speed,ready,swept,max_work,work,ridge_tick,crossings,held,side,stored,tail,stable,ink,pen_in,pen_back,error\n");
    let d = Design::default();
    let small = Design {
        ridge: d.ridge / 8.,
        ..d
    };
    let w = Machine::new(small).unwrap();
    let high = Machine::new(d).unwrap();
    let bare = Machine::new(d.detached()).unwrap();
    let mut count = 0;
    for seed in 0..2048 {
        if run.small && !matches!(seed, 0 | 1206 | 1978) {
            continue;
        }
        let x = w.warm(seed, TEMP / 64., false);
        assert!(x.energy(small) < 0.5);
        if x.side(small) == 0 && x.confined(small) {
            count += 1;
            row(&mut s, seed, "scaled", &w, x.clone());
            row(&mut s, seed, "fixed", &high, x);
        }
    }
    assert_eq!(count, if run.small { 3 } else { 649 });
    // Deliberately concentrate energy in two speeds. This is a
    // mechanical reachability test, never an equilibrium frequency.
    for i in 0..64 {
        if run.small && ![0, 8, 16, 24].contains(&i) {
            continue;
        }
        let (f, r) = (TAU * i as f64 / 64.).sin_cos();
        let a = (2.0_f64 * 0.48).sqrt();
        let mut x = high.cold();
        let mut v = x.line.values().to_vec();
        v[2 * aether_cradle::F + 1] = a * f;
        x.line = d.line().unwrap().state(v).unwrap();
        x.ink.p = a * r;
        row(&mut s, i, "focus", &high, x.clone());
        row(&mut s, i, "free", &bare, x);
    }
    run.write("ceiling", &s);
}
