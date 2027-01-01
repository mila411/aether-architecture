#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    lab::{date, RATE, SPEED},
    recoil::{first, follow},
};
use common::Run;
use std::fmt::Write;
fn main() {
    let run = Run::start();
    let mut s=String::from("seed,initial,t,ties,at,side,others,a,b,z,v,reserve,arm,loose,collapse,flat,work,given,at_loss,error\n");
    for seed in 0..if run.small { 8 } else { 2048 } {
        let Some(q) = first(seed, SPEED, RATE) else {
            continue;
        };
        let f = q.first;
        if f.ties != 1 {
            continue;
        }
        let h = q.state.bend(f.i);
        for (label, amount, duration) in [
            ("free", 0., 0),
            ("half", 0.5, 8 * RATE),
            ("off", 1., 8 * RATE),
            ("brief", 1., RATE),
        ] {
            let r = follow(q, SPEED, RATE, amount, duration, 8, |_| {});
            writeln!(s,"{seed},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{label},{},{},{},{:.12},{:.12},{:.12},{:.6e}",q.initial,f.t,f.ties,f.i,f.side,q.others,h.a,h.b,h.z,h.v,f.depth,date(r.loose),date(r.collapse),date(r.flat),r.bill,r.cost,r.at_loss,r.err).unwrap();
        }
    }
    run.write("reaction", &s);
}
