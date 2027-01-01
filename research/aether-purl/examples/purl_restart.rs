#![forbid(unsafe_code)]
//! Hand the exact state at the first gap to a laboratory with an empty
//! ledger. Compare every later integration endpoint, including all six
//! physical fields. There is only one physical history in this test.
mod common;
use aether_loom::lab::date;
use aether_purl::{
    lab::{substeps, thermal, Audit, END, RATE},
    press::read,
    Medium,
};
use std::fmt::Write;
fn main() {
    let run = common::Run::start();
    let mut out = String::from(
        "seed,result,gap,released,site,side,born,first,where_new,sign,checks,scalars,identical\n",
    );
    let m = Medium::usual(RATE);
    let sub = substeps(m);
    for seed in 0..if run.small { 32 } else { 2048 } {
        let mut w = thermal(seed, 1.);
        let h = read(m, w, true);
        let result = h.result::<16>();
        if !matches!(result, "repeat" | "opposite") {
            continue;
        }
        let t = h.gap.unwrap();
        let target = h.second.unwrap().event;
        let mut fresh = Audit::default();
        let mut cut = None;
        let mut checks = 0;
        let mut same = true;
        for k in 0..=END * sub {
            if k != 0 {
                m.step(&mut w);
            }
            if let Some(other) = cut.as_mut() {
                m.step(other);
            }
            if k == t * sub {
                cut = Some(w);
            }
            if let Some(other) = cut.as_ref() {
                for i in 0..16 {
                    let a = w.line.0[i];
                    let b = other.line.0[i];
                    let v = w.wave[i];
                    let u = other.wave[i];
                    same &= [a.x, a.y, a.a, a.b, v.r, v.p].map(f64::to_bits)
                        == [b.x, b.y, b.a, b.b, u.r, u.p].map(f64::to_bits);
                }
                checks += 1;
                if k % sub == 0 && fresh.history.first.is_none() {
                    fresh.observe(k / sub - t, m, other, f64::INFINITY);
                }
            }
        }
        let f = fresh.history.first;
        let new = f.unwrap_or_default().event;
        writeln!(
            out,
            "{seed},{result},{t},{},{},{},{},{},{},{},{checks},{},{same}",
            target.t,
            target.i,
            target.side,
            target.at,
            date(f.map(|z| z.event.t)),
            new.i,
            new.side,
            checks * 96
        )
        .unwrap();
    }
    run.write("restart", &out);
}
