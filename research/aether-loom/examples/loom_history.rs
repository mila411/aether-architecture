#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    cross::{trace, Next, AFTER},
    lab::{date, First, RATE, SPEED},
    recoil::first,
};
use common::Run;
use std::fmt::Write;
fn place(t: Option<First>) -> String {
    let f = t.unwrap_or_default();
    format!(
        "{},{},{},{}",
        date(t.map(|q| q.t)),
        f.ties,
        date((f.ties == 1).then_some(f.i)),
        f.side
    )
}
fn m(t: Option<Next>) -> String {
    let Some(v) = t else {
        return "-1,0,-1,0,0,0".into();
    };
    format!(
        "{},{},{},{},{},{:.12}",
        v.t,
        v.ties,
        date((v.ties == 1).then_some(v.i)),
        v.a,
        v.b,
        v.near
    )
}
fn main() {
    let run = Run::start();
    let mut s=String::from("seed,initial,old,site,side,others,loose,collapse,quiet,next,ties,dest,new,far,ties_far,away,later,partner,error\n");
    let mut p=String::from("seed,old,site,side,height,alternative,cost,past,inception,collapse_a,collapse_b,quiet,bound,first_a,ties_a,to_a,side_a,first_b,ties_b,to_b,side_b");
    for name in ["short", "one", "two"] {
        write!(
            p,
            ",{name},ties_{name},site_{name},a_{name},b_{name},reserve_{name}"
        )
        .unwrap();
    }
    writeln!(p, ",error").unwrap();
    for seed in 0..if run.small { 16 } else { 2048 } {
        let Some(q) = first(seed, SPEED, RATE) else {
            continue;
        };
        let f = q.first;
        if f.ties != 1 {
            continue;
        }
        let r = trace(q, SPEED, RATE, AFTER);
        let a = r.later;
        writeln!(
            s,
            "{seed},{},{},{},{},{},{},{},{},{},{},{},{:.6e}",
            q.initial,
            f.t,
            f.i,
            f.side,
            q.others,
            date(a.loose),
            date(a.collapse),
            date(a.quiet),
            place(a.first),
            place(a.far),
            r.pair.is_some(),
            r.energy_error
        )
        .unwrap();
        if let Some(v) = r.pair {
            let old = q.state.bend(f.i);
            writeln!(
                p,
                "{seed},{},{},{},{:.12},{:.12},{:.6e},{},{},{},{},{},{:.12},{},{},{},{},{},{:.6e}",
                f.t,
                f.i,
                f.side,
                old.z,
                old.partner().unwrap(),
                v.error,
                v.past,
                v.inception,
                date(a.collapse),
                date(v.other_collapse),
                date(v.quiet),
                v.gap_bound,
                place(v.own),
                place(v.other),
                m(v.meet[0]),
                m(v.meet[1]),
                m(v.meet[2]),
                r.energy_error
            )
            .unwrap();
        }
    }
    run.write("elsewhere", &s);
    run.write("partners", &p);
}
