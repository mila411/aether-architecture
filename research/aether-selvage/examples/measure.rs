#![forbid(unsafe_code)]
//! Recompute a single rectangular record into a fresh scratch directory.
mod controls;
mod curves;
mod observed;
mod receivers;
use aether_selvage::{
    experiment::{horizon, listen, rig, MARGIN},
    law::Material,
    load::Installation,
    solver::{observe, run},
    source::{Source, Stroke},
    Pair,
};
use aether_whorl::light::Past;
use std::f64::consts::{FRAC_PI_4, PI};

const N: usize = 256;
const QUESTIONS: [Stroke; 2] = [Stroke::Level, Stroke::Reversed];
const PASTS: [Past; 2] = [Past::Positive, Past::Negative];
const PAID: Installation = Installation {
    report: 1. / 32.,
    ..Installation::JOINED
};
fn name(past: Past) -> &'static str {
    if past == Past::Positive {
        "plus"
    } else {
        "minus"
    }
}
fn num(v: Option<f64>) -> String {
    v.map_or("NA".to_owned(), |x| format!("{x:.9}"))
}

fn header() {
    println!("rig,past,stroke,n,cut,alpha0,beta0,alpha,beta,x_b,x_c,in_b,in_c,support,reflection,slider_heat,bearing_heat,kinetic,A,B,cross,travel,first_A,first_B,outcome,reserve,peak_error");
}
fn row(id: &str, past: Past, stroke: Stroke, n: usize, m: Material) {
    let l = Source {
        stroke,
        past,
        ..Source::LEVEL
    }
    .prepare(n)
    .unwrap();
    let r = observe(&l, m, horizon(stroke), n, |_| {}).unwrap();
    let f = r.end;
    let e = f.ledger;
    println!("{id},{},{},{n},{:.0},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{},{},{},{:.8e},{:.8e}",
        name(past),stroke.name(),f.time,m.start.0,m.start.1,
        f.motion.angle.0,f.motion.angle.1,f.motion.stretch.0,f.motion.stretch.1,
        e.received.0,e.received.1,e.support.sum(),e.reflected.sum(),e.drag.sum(),e.brake.sum(),
        f.motion.kinetic(m),e.loads.0,e.loads.1,e.cross,e.travel,
        num(r.marks.0[0]),num(r.marks.0[1]),r.outcome(MARGIN).unwrap(),r.remaining,r.peak_error);
}

fn runs() {
    header();
    for id in [
        "whorl", "paths", "divider", "twist", "angles", "aligned", "free", "damped",
    ] {
        for p in PASTS {
            for stroke in QUESTIONS {
                row(id, p, stroke, N, rig(id).unwrap())
            }
        }
    }
    for id in ["whorl", "aligned", "free", "damped"] {
        for stroke in [Stroke::Closed, Stroke::Clipped] {
            row(id, Past::Positive, stroke, N, rig(id).unwrap())
        }
    }
    for j in 1..=2 {
        let m = Material {
            start: Pair(j as f64 * FRAC_PI_4, 0.),
            ..Material::DAMPED
        };
        for stroke in [Stroke::Level, Stroke::Clipped] {
            row("turned", Past::Positive, stroke, N, m)
        }
    }
}

fn twins() {
    header();
    for id in [
        "moving",
        "twin",
        "still",
        "held",
        "copy",
        "fixed",
        "fixed-copy",
    ] {
        for stroke in [Stroke::Crossed, Stroke::Level, Stroke::Reversed] {
            row(id, Past::Positive, stroke, N, rig(id).unwrap())
        }
    }
}

fn trace() {
    println!("rig,stroke,time,launch_b,launch_c,alpha,beta,omega,spin,x_b,x_c,A,B,cross,reflection,travel,fast,slow,kinetic");
    for (id, stroke) in [
        ("whorl", Stroke::Level),
        ("paths", Stroke::Level),
        ("angles", Stroke::Level),
        ("aligned", Stroke::Level),
        ("free", Stroke::Level),
        ("damped", Stroke::Level),
        ("free", Stroke::Reversed),
        ("moving", Stroke::Level),
        ("twin", Stroke::Level),
    ] {
        let m = rig(id).unwrap();
        let l = Source {
            stroke,
            ..Source::LEVEL
        }
        .prepare(N)
        .unwrap();
        let mut next = 0.;
        run(&l,m,Installation::JOINED,horizon(stroke),N,|f|{
            if f.time+1e-10<next {return}
            let s=f.launch(m);
            let e=f.ledger;
            let x=f.motion;
            println!("{id},{},{:.8},{:.8},{:.8},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",
                stroke.name(),f.time,s.0,s.1,x.angle.0,x.angle.1,x.rate.0,x.rate.1,x.stretch.0,x.stretch.1,
                e.loads.0,e.loads.1,e.cross,e.reflected.sum(),e.travel,f.payment.work.0,f.payment.work.1,x.kinetic(m));
            next+=if next<10.{0.125}else if next<40.{1.}else if next<128.{2.}else if next<384.{16.}else{32.};
        }).unwrap();
    }
}

fn map() {
    println!("rig,stroke,j,beta0,A,B,cross,min,max,fast,slow,paid,reserve,peak_error");
    for id in ["free", "damped"] {
        for stroke in QUESTIONS {
            let l = Source {
                stroke,
                ..Source::LEVEL
            }
            .prepare(N)
            .unwrap();
            for j in -8..=8 {
                let beta = j as f64 * PI / 16.;
                let m = Material {
                    start: Pair(0., beta),
                    ..rig(id).unwrap()
                };
                let r = run(&l, m, PAID, horizon(stroke), 128, |_| {}).unwrap();
                let e = r.end.ledger;
                let p = r.end.payment.work;
                let range = e.extremes();
                println!("{id},{},{j},{beta:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{},{:.8e},{:.8e}",
                    stroke.name(),e.loads.0,e.loads.1,e.cross,range.1,range.0,p.0,p.1,r.outcome(MARGIN).unwrap(),r.remaining,r.peak_error);
            }
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("runs") => runs(),
        Some("trace") => trace(),
        Some("twins") => twins(),
        Some("map") => map(),
        Some("brake") => controls::brake(),
        Some("eyes") => controls::eyes(),
        Some("refine") => controls::refine(),
        Some("meters") => receivers::meters(),
        Some("witness") => receivers::witness(),
        Some("transfer") => receivers::transfer(),
        Some("delivery") => receivers::delivery(false),
        Some("velocity") => observed::velocity(),
        Some("imitation") => observed::replay(false),
        Some("poses") => observed::replay(true),
        Some("later") => observed::later(),
        Some("arcs") => curves::arcs(false),
        Some("old") => curves::arcs(true),
        Some("coast") => curves::coasting(),
        Some("rulers") => curves::rulers(),
        Some("native") => receivers::delivery(true),
        _ => panic!("select one table from the reproduction guide"),
    }
}
