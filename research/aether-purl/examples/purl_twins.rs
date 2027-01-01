#![forbid(unsafe_code)]
mod common;
use aether_loom::lab::date;
use aether_purl::{
    lab::{observe, thermal, Audit, END, RATE, READ},
    recoil::{follow, Arm, Fork},
    twins::{replay, verdict, Swap},
    Medium,
};
use std::fmt::Write;
fn kept(screen: &Audit<16>, i: usize) -> i8 {
    let p = screen.screen.spot[i];
    if p.keeps(READ) {
        p.side
    } else {
        0
    }
}
fn main() {
    let run = common::Run::start();
    let mut out=String::from("seed,i,j,side,first,gap,second,swap,change,initial,visit,count,visit_site,visit_side,birth,sign,clear,result,equal,anchor_error,window,force,error\n");
    let mut cause=String::from("seed,j,side,tick,old,open,into,held,off,supply,after,after_into,after_off,after_supply,partner,turned\n");
    let m = Medium::usual(RATE);
    for seed in 0..if run.small { 32 } else { 2048 } {
        let w = thermal::<16>(seed, 1.);
        let mut anchor = w;
        let (h, _) = observe(m, w, END, |t, q, a| {
            if a.history.second.is_some_and(|r| r.event.t == t) {
                anchor = *q;
            }
        });
        if h.result::<16>() != "repeat" {
            continue;
        }
        let f = h.first.unwrap().event;
        let g = h.second.unwrap().event;
        let t = g.t;
        let j = g.i;
        let start = Fork::first(m, seed).unwrap();
        let compare = |p: Fork, arm: Arm| {
            let (v, c) = follow(m, p, arm, t - p.date, |_, _| {});
            (kept(&v.lab, j), c)
        };
        let (live, c) = compare(start, Arm::Live);
        assert_eq!(live, g.side);
        let off = compare(start, Arm::Off).0;
        let supply = compare(start, Arm::Supply).0;
        let after = start.lost(m);
        let (late, a, b) = if let Some(v) = after {
            (
                compare(v, Arm::Live).1.into,
                compare(v, Arm::Off).0,
                compare(v, Arm::Supply).0,
            )
        } else {
            (0., 0, 0)
        };
        let mut alt = start;
        let partner = alt.w.line.partner(f.i);
        let mut turn = 0;
        if let Some(line) = partner {
            alt.w.line = line;
            // Score the specified far hold, not the old chord's continued streak.
            turn = compare(alt, Arm::Live).0;
        }
        writeln!(
            cause,
            "{seed},{j},{},{t},{},{},{:.12},{live},{off},{supply},{},{late:.12},{a},{b},{},{turn}",
            g.side,
            f.i,
            date(c.open),
            c.into,
            date(after.map(|z| z.date)),
            partner.is_some()
        )
        .unwrap();
        let p = replay(m, anchor, anchor, g);
        assert_eq!(p.lab.history.result::<16>(), "repeat");
        assert!(p.start.distance(&w) < 1e-5);
        for choice in [Swap::Axial, Swap::Light, Swap::Third, Swap::All] {
            let b = choice.change(anchor, j);
            let equal = anchor.local(j) == b.local(j);
            assert!(equal);
            assert!((b.energy() - anchor.energy()).abs() < 1e-12);
            let q = replay(m, b, anchor, g);
            let history = q.lab.history;
            let a = history.first.unwrap_or_default().event;
            let err = q.end.distance(&b);
            writeln!(out,"{seed},{},{j},{},{},{},{t},{},{:.10},{},{},{},{},{},{},{},{},{},{equal},{:.8e},{:.8e},{:.8e},{:.8e}",f.i,g.side,f.t,h.gap.unwrap(),choice.name(),anchor.distance(&b),history.initial,date(history.first.map(|_|a.t)),a.ties,date((a.ties==1).then_some(a.i)),a.side,date((a.ties==1).then_some(a.at)),kept(&q.lab,j),q.initial_clear,verdict(&q.lab,g),err,q.max_local,q.max_force,q.bound_error).unwrap();
        }
    }
    run.write("twins", &out);
    run.write("causes", &cause);
}
