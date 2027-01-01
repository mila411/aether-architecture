#![forbid(unsafe_code)]
mod common;
use aether_loom::lab::date;
use aether_purl::{
    lab::RATE,
    recoil::{follow, Arm, Fork, WINDOW},
    Medium,
};
use std::fmt::Write;
fn main() {
    let run = common::Run::start();
    let mut hold=String::from("seed,arm,initial,first,i,side,fork,s,ds,open,into,min,max,external,gap,floor,second,ties,j,sign,born,gone,result,away,multiple,k,mark,new,all,remote,error,sums\n");
    let mut loss = hold.clone();
    let m = Medium::usual(RATE);
    for seed in 0..if run.small { 32 } else { 2048 } {
        let Some(a) = Fork::first(m, seed) else {
            continue;
        };
        for (dest, start) in [(&mut hold, Some(a)), (&mut loss, a.lost(m))] {
            let Some(v) = start else { continue };
            let old = v.old;
            let loc = v.w.local(old.i);
            let ds = m.axial() * (loc.speeds[2][0] - loc.speeds[0][0]);
            for arm in [Arm::Live, Arm::Off, Arm::Supply] {
                let (end, c) = follow(m, v, arm, WINDOW, |_, _| {});
                let h = end.lab.history;
                let b = h.second.unwrap_or_default().event;
                let d = c.away.unwrap_or_default();
                write!(
                    dest,
                    "{seed},{},{},{},{},{},{},{:.10},{ds:.10},{},{:.12},{:.12},{:.12},{:.12},",
                    arm.name(),
                    h.initial,
                    old.t,
                    old.i,
                    old.side,
                    v.date,
                    loc.chord(),
                    date(c.open),
                    c.into,
                    c.low,
                    c.high,
                    c.labour
                )
                .unwrap();
                write!(
                    dest,
                    "{},{:.9e},{},{},{},{},{},{},{},",
                    date(h.gap),
                    h.floor,
                    date(h.second.map(|_| b.t)),
                    b.ties,
                    date((b.ties == 1).then_some(b.i)),
                    b.side,
                    date((b.ties == 1).then_some(b.at)),
                    h.old_gone,
                    h.result::<16>()
                )
                .unwrap();
                writeln!(
                    dest,
                    "{},{},{},{},{},{},{},{:.5e},{:.5e}",
                    date(c.away.map(|_| d.t)),
                    d.ties,
                    date((d.ties == 1).then_some(d.i)),
                    d.side,
                    date((d.ties == 1).then_some(d.at)),
                    c.all,
                    c.remote,
                    c.balance,
                    c.sums
                )
                .unwrap();
            }
        }
    }
    run.write("held", &hold);
    run.write("lost", &loss);
}
