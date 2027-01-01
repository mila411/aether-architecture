#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    lab::{date, survey, Ring, END, RATE, READ, SPEED},
    prepare::Axis,
    Line,
};
use common::Run;
use std::fmt::Write;

fn header() -> String {
    "n,seed,temp,speed,rate,case,dose,energy,initial,occupied,births,frames,empty,touches,starts,longest,quarter,one,two,four,eight,first,ties,site,side,born,reserve,loss,gone,partner,last,end_held,error,violation\n".to_string()
}
fn row<const N: usize>(
    out: &mut String,
    w: Line<N>,
    seed: usize,
    temp: f64,
    speed: f64,
    rate: usize,
    label: &str,
) {
    let v = survey(w, speed, rate, END);
    let f = v.first.unwrap_or_default();
    let site = if f.ties == 1 { f.i as i64 } else { -1 };
    let [h, a, b, c, d] = v.runs;
    let dose = match label {
        "thermal" => 0.,
        "across" | "along" | "reverse" => 8.,
        _ => w.energy(),
    };
    writeln!(out,"{N},{seed},{temp},{speed},{rate},{label},{dose:.12},{:.12},{},{},{},{},{},{},{},{},{h},{a},{b},{c},{d},{},{},{site},{},{},{:.12},{},{},{},{},{},{:.6e},{:.6e}",w.energy(),v.initial,v.occupied,v.births,v.frames,v.empty,v.touches,v.newest,v.max_span,date(v.first.map(|f|f.t)),f.ties,f.side,date((site>=0).then_some(f.at)),f.depth,date(v.loss),date(v.gone),v.available,v.last,v.last_held,v.max_e,v.violation).unwrap();
}
fn main() {
    let run = Run::start();
    let mut r = header();
    let mut c = header();
    for seed in 0..if run.small { 4 } else { 2048 } {
        let thermal = Ring::thermal(seed as u64, 1.);
        row(&mut r, thermal, seed, 1., SPEED, RATE, "thermal");
        if seed < 512 {
            for (name, axis, sign) in [
                ("across", Axis::Across, 1),
                ("reverse", Axis::Across, -1),
                ("along", Axis::Along, 1),
            ] {
                let mut w = thermal;
                w.pulse(axis, 0, sign, 8.);
                row(&mut r, w, seed, 1., SPEED, RATE, name);
            }
        }
        if seed < 256 {
            for t in [0.25, 0.5, 2., 4.] {
                row(
                    &mut c,
                    Ring::thermal(seed as u64, t),
                    seed,
                    t,
                    SPEED,
                    RATE,
                    "thermal",
                );
            }
            for speed in [0.125, 0.5, 1.] {
                row(&mut c, thermal, seed, 1., speed, RATE, "thermal");
            }
            for rate in [32, 128] {
                row(&mut c, thermal, seed, 1., SPEED, rate, "thermal");
            }
            row(
                &mut c,
                Line::<8>::thermal(seed as u64, 1.),
                seed,
                1.,
                SPEED,
                RATE,
                "thermal",
            );
            row(
                &mut c,
                Line::<32>::thermal(seed as u64, 1.),
                seed,
                1.,
                SPEED,
                RATE,
                "thermal",
            );
        }
    }
    let mut s = header();
    for (i, h) in [0.5, 0.999, 1., 1.001, 1.25, 1.5, 2., 4., 5., 6.]
        .into_iter()
        .enumerate()
    {
        let mut x = Ring::straight();
        for (j, p) in x.0.iter_mut().enumerate() {
            p.x = if j < 2 { -h } else { h / 7. };
        }
        row(&mut s, x, i, 0., SPEED, RATE, "axial");
        for (name, axis) in [("light", Axis::Across), ("push", Axis::Along)] {
            let mut y = Ring::straight();
            y.pulse(axis, 0, 1, x.energy());
            row(&mut s, y, i, 0., SPEED, RATE, name);
        }
    }
    run.write("survey", &r);
    run.write("material", &c);
    run.write("threshold", &s);
    assert_eq!(END / READ, 64);
}
