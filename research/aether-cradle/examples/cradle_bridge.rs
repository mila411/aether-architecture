#![forbid(unsafe_code)]
//! Can the midpoint of two warm bodies do selective work?
mod common;
#[path = "bridge/warm.rs"]
mod warm;
use aether_cradle::{
    energy,
    lab::{boost, dot, Source},
    sight::Reading,
    Bridge, Cradle, Flow, Setting, State, F, U, V,
};
use common::Run;
use std::fmt::Write;

fn setting(k: f64) -> Setting {
    Setting {
        bridge: Some(Bridge {
            stiffness: k,
            weight: 0.5,
        }),
        ..Setting::default()
    }
}
struct Choice {
    stiffness: f64,
    tick: usize,
}
fn tune(run: &Run) -> Choice {
    let mut table = String::from("stiffness,mean,peak,tick,kinetic,spring,forward,reverse,end\n");
    let mut choice = Choice {
        stiffness: 1.,
        tick: 0,
    };
    let mut best = -1.;
    for n in -4..=6 {
        let k = 2f64.powi(n);
        let w = Cradle::new(setting(k)).unwrap();
        let mut x = w.write(&w.blank(), Source::Like, 20., true);
        let mut flow = Flow::default();
        let (mut sum, mut peak, mut tick, mut kinetic) = (0., 0., 0, 0.);
        for i in 1..=128 * 32 {
            w.metered(&mut x, &mut flow);
            if i >= 32 * 32 {
                let e = x.pair(F);
                sum += e;
                if e > peak {
                    peak = e;
                    tick = i;
                    kinetic = x.speed(F).powi(2) * 0.5;
                }
            }
        }
        let mean = sum / ((128 - 32) * 32 + 1) as f64;
        if mean > best {
            best = mean;
            choice = Choice { stiffness: k, tick };
        }
        writeln!(
            table,
            "{k},{mean:.12},{peak:.12},{tick},{kinetic:.12},{:.12},{:.12},{:.12},{:.12}",
            peak - kinetic,
            flow.forward,
            flow.reverse,
            x.pair(F)
        )
        .unwrap();
    }
    run.write("tuning", &table);
    choice
}

fn modes(w: &Cradle) -> [State; 2] {
    [1., -1.].map(|sign| {
        let mut d = vec![0.; w.size()];
        d[2 * U + 1] = std::f64::consts::FRAC_1_SQRT_2;
        d[2 * V + 1] = sign * d[2 * U + 1];
        w.state(d).unwrap()
    })
}
fn strike(w: &Cradle, z: &State, signal: &State, dose: f64) -> State {
    w.add_signal(
        z,
        signal,
        boost(dot(signal.values(), z.values()), dose, true),
    )
}
struct Files {
    trace: String,
    returns: String,
}
struct Start {
    name: &'static str,
    x: State,
    control: State,
    background: f64,
    price: f64,
    removed: f64,
}
fn prepare(w: &Cradle, name: &'static str) -> Start {
    let zero = name.starts_with("cold");
    let mut control = if zero { w.blank() } else { w.warm(0, 20.) };
    let background = control.energy();
    let [common, difference] = modes(w);
    let like = w.write(&control, Source::Like, 20., true);
    let mut removed = 0.;
    let x = match name {
        "blank" => control.clone(),
        "like" | "cold" => like,
        "opposite" => w.write(&control, Source::Opposite, 20., true),
        "left" => w.write(&control, Source::Left, 20., true),
        "common" | "cold_common" => strike(w, &control, &common, 20.),
        "difference" | "cold_difference" => strike(w, &control, &difference, 20.),
        "both" => {
            control = like;
            strike(w, &control, &difference, 20.)
        }
        "buried" => {
            let age = 32 * w.setting().rate;
            let mut whole = w.write(&control, Source::Like, 20., false);
            w.run(&mut whole, age);
            w.run(&mut control, age);
            let kept = w.add_signal(&control, &w.buried(Source::Like, age), 40f64.sqrt());
            removed = whole.energy() - kept.energy();
            kept
        }
        _ => unreachable!(),
    };
    let price = x.energy() + removed - background;
    Start {
        name,
        x,
        control,
        background,
        price,
        removed,
    }
}
fn trial(w: &Cradle, label: &str, start: Start, choice: &Choice, out: &mut Files) {
    let Start {
        name,
        mut x,
        mut control,
        background,
        price,
        removed,
    } = start;
    let s = w.setting();
    let rate = s.rate;
    let h = s.bridge.unwrap();
    let mut flow = Flow::default();
    let mut e = Flow::default();
    let first = x.pair(F);
    let initial = w.received(&x);
    let initial_k = 0.5 * x.speed(F).powi(2);
    let input = x.energy();
    let scale = w.scale();
    let mut reading = 0.;
    let (mut peak, mut then, mut floor) = (first, 0, first);
    let (mut mover, mut hand, mut max, mut relative) = (0_f64, 0_f64, 0_f64, 0_f64);
    let mut ring = -1_i64;
    let pivot = choice.tick * rate / 32;
    for i in 0..=128 * rate {
        if i > 0 {
            let r = Reading::at(&x);
            w.metered(&mut x, &mut flow);
            w.metered(&mut control, &mut e);
            reading += scale.infer(r, Reading::at(&x)).net();
        }
        let port = flow.net();
        let paid = flow.forward - flow.reverse;
        let at = x.pair(F);
        let kinetic = 0.5 * x.speed(F).powi(2);
        let gap = (x.speed(F) - control.speed(F))
            .abs()
            .max((x.spring(F) - control.spring(F)).abs());
        mover = mover.max(gap);
        hand = hand.max(Reading::at(&x).gap(Reading::at(&control)));
        relative = relative.max(energy(&x.relative()));
        if at > peak {
            peak = at;
            then = i;
            floor = at;
        }
        floor = floor.min(at);
        if x.spring(F).abs() >= 1. && ring < 0 {
            ring = i as i64;
        }
        max = max
            .max((at - first - paid).abs())
            .max((port - reading).abs())
            .max((w.received(&x) - initial - port).abs());
        if label == "tuned"
            && matches!(
                name,
                "like" | "blank" | "both" | "opposite" | "buried" | "difference"
            )
            && (i % 8 == 0 || i == pivot)
        {
            writeln!(out.trace,"{name},{i},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{at:.12},{paid:.12},{:.12},{:.12},{port:.12},{:.12},{:.12},{gap:.6e}",
              x.spring(F),x.speed(F),x.spring(U),x.spring(V),x.speed(U),x.speed(V),flow.forward,flow.reverse,
              control.pair(F),energy(&x.relative())).unwrap();
        }
        if i == pivot || i % rate == 0 && [8, 10, 16, 32, 64, 128].contains(&(i / rate)) {
            max = max.max((x.energy() - input).abs());
            let base = control.pair(F);
            writeln!(out.returns,"{label},{name},{rate},{},{},{},{i},{},{background:.9},{price:.12},{removed:.12},{first:.12},{at:.12},{base:.12},{paid:.12},{:.12},{:.12},{:.12},{port:.12},{peak:.12},{then},{floor:.12},{ring},{relative:.12},{mover:.6e},{hand:.6e},{max:.6e}",
                s.swapped,h.stiffness,h.weight,i==pivot,kinetic-initial_k,flow.forward,flow.reverse).unwrap();
        }
    }
    assert!(max < 1e-8);
}
fn main() {
    let run = Run::start();
    let choice = tune(&run);
    let mut out=Files{
        trace:String::from("case,tick,f,f_v,u,v,u_v,v_v,energy,net,forward,reverse,port,control,relative,gap\n"),
        returns:String::from("rig,case,rate,swap,stiffness,weight,tick,chosen,background,price,removed,initial,energy,control,net,kinetic,forward,reverse,port,peak,when,after,first,relative,f_gap,hand_gap,error\n"),
    };
    let s = setting(choice.stiffness);
    let shifted = |weight| Setting {
        bridge: Some(Bridge {
            weight,
            ..s.bridge.unwrap()
        }),
        ..s
    };
    let rigs = [
        ("tuned", s),
        (
            "single",
            Setting {
                reach: [1., 0.],
                ..shifted(1.)
            },
        ),
        ("off", shifted(1.)),
        ("near", shifted(0.55)),
        ("unequal", Setting { k: [4., 4.04], ..s }),
        (
            "short_c",
            Setting {
                depths: [72, 72, 64],
                ..s
            },
        ),
        ("unit", setting(1.)),
        ("swapped", Setting { swapped: true, ..s }),
        ("finer", Setting { rate: 64, ..s }),
        ("fine", Setting { rate: 128, ..s }),
    ];
    for &(label, setting) in &rigs {
        if run.small && !matches!(label, "tuned" | "off") {
            continue;
        }
        let w = Cradle::new(setting).unwrap();
        for case in [
            "blank",
            "like",
            "opposite",
            "left",
            "difference",
            "common",
            "both",
            "buried",
            "cold",
            "cold_common",
            "cold_difference",
        ] {
            trial(&w, label, prepare(&w, case), &choice, &mut out);
        }
    }
    run.write("follower", &out.trace);
    run.write("returns", &out.returns);
    warm::study(&run, &choice, &rigs);
}
