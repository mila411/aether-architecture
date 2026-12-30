#![forbid(unsafe_code)]
//! Compact time series plus every update around the arrival in both worlds.
#[path = "book/files.rs"]
mod files;
use aether_lamella::{
    bench::Sample,
    cases::{trial, CASES},
    trace, Launch, MARK,
};
use std::fmt::Write;

fn write_step(csv: &mut String, case: &str, q: usize, m: Sample) {
    write!(csv, "{case},{q},").unwrap();
    trace::row(csv, m).unwrap();
}
fn main() {
    let (dir, sample) = files::output();
    let l = Launch::prepare().unwrap();
    let mut live = format!("case,q,{}", trace::header());
    let mut fixed = live.clone();
    let mut series =
        "case,q,tick,live0,live1,fixed0,fixed1,d0,d1,e0,e1,p0,p1,y,set,work\n".to_string();
    for case in CASES {
        if sample && !matches!(case, "base" | "firm") {
            continue;
        }
        let q = if matches!(case, "firm" | "soft") {
            16
        } else {
            4
        };
        let t = trial(case, q).unwrap();
        let n = 1704 * q + 1;
        let mut paid = 0.;
        t.compare(l, |a, b| {
            let k = a.tick;
            paid += a.p.echo.work;
            if (n - 6 * q..=n + 48 * q).contains(&k) {
                write_step(&mut live, case, q, a);
                write_step(&mut fixed, case, q, b);
            }
            if k >= 640 * q && k % (2 * q) == 0 {
                let [x, y, _] = a.s;
                write!(series, "{case},{q},{k}").unwrap();
                for v in [
                    x.y[0],
                    y.y[0],
                    b.s[0].y[0],
                    b.s[1].y[0],
                    x.y[1],
                    y.y[1],
                    x.elastic[1],
                    y.elastic[1],
                    x.set(),
                    y.set(),
                    a.r.y,
                    a.r.permanent(),
                ] {
                    write!(series, ",{:.12}", v / MARK).unwrap();
                }
                writeln!(series, ",{paid:e}").unwrap();
            }
        })
        .unwrap();
    }
    files::save(&dir, "live", live);
    files::save(&dir, "fixed", fixed);
    files::save(&dir, "series", series);
}
