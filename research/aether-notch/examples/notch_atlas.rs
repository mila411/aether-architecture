#![forbid(unsafe_code)]
//! Every setting and phase from the first sweep, without reranking rows.
mod common;
use aether_notch::{
    study::{old, tick, Watch},
    Design, Machine,
};
use common::Run;
use std::fmt::Write;

fn main() {
    let run = Run::start();
    let mut result=String::from("phase,lever,omega,ridge,bare,plain,plain_first,plain_swept,peak,when,swept,first,last,first_ridge,crossings,outer,held,side,captured,tail,stable,longest,ink,work,max_work,pen_in,pen_back,error\n");
    let mut cases = 0;
    let seed = 159;
    let bare = Machine::new(Design::default().detached()).unwrap();
    let unladen = Watch::finish(&bare, &mut old(&bare, seed, -1));
    assert_eq!(unladen.first, Some(727));
    for g in [0.0625, 0.125, 0.25, 0.375, 0.5, 0.75, 1., 1.5] {
        if run.small && g != 0.5 {
            continue;
        }
        for omega in [0.25, 0.5, 0.75, 1., 1.25, 1.5, 2., 3.] {
            if run.small && omega != 1. {
                continue;
            }
            let d = Design {
                lever: g,
                omega,
                ..Design::default()
            };
            let linear = Machine::new(d.middle()).unwrap();
            for phase in -1..16 {
                if run.small && !(-1..=2).contains(&phase) {
                    continue;
                }
                let start = old(&linear, seed, phase);
                let plain = Watch::finish(&linear, &mut start.clone());
                for ridge in [0.5, 0.625, 0.75, 1., 1.25] {
                    let d = Design { ridge, ..d };
                    let w = Machine::new(d).unwrap();
                    let mut x = start.clone();
                    assert_eq!(x.side(d), 0);
                    assert!(x.confined(d));
                    let r = Watch::finish(&w, &mut x);
                    if r.crossings == 0 {
                        assert_eq!(plain.peak, r.peak);
                    }
                    writeln!(result,"{phase},{g},{omega},{ridge},{:.12},{:.12},{},{:.12},{:.12},{},{:.12},{},{},{},{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e}",
                      unladen.peak,plain.peak,tick(plain.first),plain.swept,r.peak,r.when,r.swept,tick(r.first),tick(r.last),tick(r.first_ridge),r.crossings,tick(r.first_outer),tick(r.first_held),x.side(d),r.stored(),r.hold,r.stable,r.longest,x.record_energy(d),r.work(&x),r.max_work(),r.pen.sent,r.pen.back,r.error.max(plain.error)).unwrap();
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, if run.small { 20 } else { 5440 });
    run.write("atlas", &result);
}
