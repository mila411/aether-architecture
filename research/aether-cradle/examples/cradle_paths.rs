#![forbid(unsafe_code)]
//! Separate the cold hardware change from the preparation of the receivers.
mod common;
use aether_cradle::{lab::Source, sight::Reading, Cradle, Flow, Setting, State, U, V};
use aether_murmur::{
    output::{Hardware, Machine},
    Chamber,
};
use common::Run;
use std::fmt::Write;

fn previous(small: bool) -> String {
    let mut text = String::from(
        "source,rate,first_minus,first_plus,k_minus,k_plus,minus_safe,plus_safe,error\n",
    );
    for rate in [32, 64, 128] {
        if small && rate != 32 {
            continue;
        }
        let w = Chamber::new(Default::default(), rate, false).unwrap();
        for (label, x) in [
            ("like", w.pair(1, 1)),
            ("opposite", w.pair(1, -1)),
            ("left", w.single(0, 20.)),
            ("half", w.pair(1, 0)),
        ] {
            let e = x.energy();
            let mut m = Machine::new(&w, x, Hardware::default()).unwrap();
            let mut taps = [-1; 2];
            for t in 1..=256 * rate {
                for (d, p) in taps.iter_mut().zip(m.step()) {
                    if *d < 0 && p > 0. {
                        *d = t as i64;
                    }
                }
            }
            let [l, r] = taps;
            let [a, b] = m.travel();
            let [c, d] = m.clear();
            writeln!(
                text,
                "{label},{rate},{l},{r},{a:.12},{b:.12},{c},{d},{:.6e}",
                m.energy() - e
            )
            .unwrap();
        }
    }
    text
}

struct Start {
    x: State,
    input: f64,
    removed: f64,
    price: f64,
}
fn start(w: &Cradle, case: &str) -> Start {
    let warm = w.warm(0, 20.);
    let mut input = 20.;
    let mut price = 0.;
    let mut removed = 0.;
    let x = match case {
        "blank" => warm,
        "exchange" => warm.exchange(),
        "rest" => w.cold_receivers(&warm),
        "control40" => w.warm(0, 40.),
        "cold" | "cold_opp" | "cold_left" | "cold_half" => {
            let src = match case {
                "cold_opp" => Source::Opposite,
                "cold_left" | "cold_half" => Source::Left,
                _ => Source::Like,
            };
            input = 0.;
            price = if case == "cold_half" { 10. } else { 20. };
            w.write(&w.blank(), src, price, true)
        }
        "like" | "opposite" | "left" | "fixed" | "rest_like" => {
            let src = match case {
                "opposite" => Source::Opposite,
                "left" => Source::Left,
                _ => Source::Like,
            };
            let old = if case == "rest_like" {
                w.cold_receivers(&warm)
            } else {
                warm
            };
            let z = w.write(&old, src, 20., case != "fixed");
            price = z.energy() - old.energy();
            z
        }
        "late" | "uncut" | "buried" => {
            let mut z = warm.clone();
            let age = 32 * w.setting().rate;
            w.run(&mut z, age);
            if case != "late" {
                let mut signal = w.launch(Source::Like);
                w.run(&mut signal, age);
                let whole = w.add_signal(&z, &signal, 40f64.sqrt());
                price = whole.energy() - z.energy();
                if case == "uncut" {
                    z = whole;
                } else {
                    z = w.add_signal(&z, &w.buried(Source::Like, age), 40f64.sqrt());
                    removed = whole.energy() - z.energy();
                }
            }
            z
        }
        _ => unreachable!(),
    };
    if case == "control40" {
        input = 40.;
    }
    assert!((input + price - removed - x.energy()).abs() < 1e-9);
    Start {
        x,
        input,
        price,
        removed,
    }
}

struct Tables {
    paths: String,
    accounts: String,
    meter: String,
}
#[derive(Clone, Copy, Default)]
struct Meter {
    n: usize,
    flips: usize,
    gaps: usize,
    worst: f64,
    net: f64,
    out: f64,
    back: f64,
    abs: f64,
}
impl Meter {
    fn add(&mut self, truth: f64, w: f64, legs: [f64; 3]) {
        let delta = (w - truth).abs();
        self.net += w;
        for v in legs {
            self.out += v.max(0.);
            self.back += (-v).max(0.);
        }
        self.worst = self.worst.max(delta);
        self.abs += delta;
        if truth.abs() > 1e-9 {
            self.n += 1;
            if w.abs() <= 1e-9 {
                self.gaps += 1;
            } else if w * truth < 0. {
                self.flips += 1;
            }
        }
    }
}

impl Tables {
    fn follow(&mut self, material: &str, s: Setting, case: &str, film: bool) {
        let w = Cradle::new(s).unwrap();
        let Start {
            x: old,
            input,
            price,
            removed,
        } = start(&w, case);
        let mut x = old.clone();
        let mut paid = Flow::default();
        let base = w.received(&old);
        let mut err = 0_f64;
        let mut balance = 0_f64;
        let r = s.rate;
        let key = format!("{material},{case},{r},{}", s.swapped);
        let local = w.scale();
        let off = Cradle::new(Setting {
            swapped: !s.swapped,
            ..s
        })
        .unwrap()
        .scale();
        let softness = Cradle::new(Setting { k: [4., 4.04], ..s }).unwrap().scale();
        let grids = [0., 1e-8, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2];
        let mut meters = [Meter::default(); 9];
        let mut largest = 0_f64;
        let mut when = 0;
        let mut gone = 0_f64;
        let n = 128 * r;
        for tick in 0..=n {
            if tick != 0 {
                let p = Reading::at(&x);
                let start = paid.net();
                w.metered(&mut x, &mut paid);
                let a = paid.net() - start;
                let q = Reading::at(&x);
                for (i, m) in meters.iter_mut().enumerate() {
                    let f = match i {
                        7 => off.infer(p, q),
                        8 => softness.infer(p, q),
                        _ => local.infer(p.round(grids[i]), q.round(grids[i])),
                    };
                    m.add(a, f.net(), f.legs);
                }
            }
            let da = x.pair(U) - old.pair(U);
            let db = x.pair(V) - old.pair(V);
            let net = paid.net();
            if net > largest {
                largest = net;
                when = tick;
            }
            gone = gone.min(net);
            let dku = 0.5 * (x.speed(U).powi(2) - old.speed(U).powi(2));
            let dkv = 0.5 * (x.speed(V).powi(2) - old.speed(V).powi(2));
            balance = balance
                .max((net - da - db).abs())
                .max((meters[0].net - net).abs());
            if tick % (r / 4) == 0 {
                err = err.max((x.energy() - old.energy()).abs());
                if film && (tick <= 64 * r || tick % r == 0) {
                    let [b, v, xl, vl] = Reading::at(&x).values();
                    writeln!(self.paths,"{case},{tick},{b:.12},{v:.12},{xl:.12},{vl:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{net:.12},{da:.12},{db:.12},{dku:.12},{dkv:.12},{:.12}",
                        x.spring(U),x.speed(U),x.spring(V),x.speed(V),paid.out,paid.back,meters[0].net).unwrap();
                }
            }
            if tick % r == 0 && [1, 8, 10, 16, 32, 64, 128].contains(&(tick / r)) {
                writeln!(self.accounts,"{key},{tick},{input:.12},{price:.12},{removed:.12},{:.12},{base:.12},{:.12},{:.12},{:.12},{net:.12},{da:.12},{db:.12},{dku:.12},{dkv:.12},{largest:.12},{when},{gone:.12},{err:.6e},{balance:.6e}",
                    old.energy(),w.received(&x),paid.out,paid.back).unwrap();
            }
        }
        assert!(err < 1e-8 && balance < 1e-8);
        for (i, m) in meters.iter().enumerate() {
            let law = match i {
                7 => "order",
                8 => "spring",
                _ => "exact",
            };
            let quantum = grids.get(i).copied().unwrap_or(0.);
            writeln!(
                self.meter,
                "{key},{law},{quantum:.8},{n},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12e},{:.12e}",
                m.n,
                m.flips,
                m.gaps,
                paid.net(),
                m.net,
                m.out,
                m.back,
                m.worst,
                m.abs / n as f64
            )
            .unwrap();
        }
    }
}

fn main() {
    let run = Run::start();
    let base = Setting::default();
    let mut t=Tables{
        paths:String::from("case,tick,hand,hand_v,probe,probe_v,u,u_v,v,v_v,out,back,net,u_work,v_work,u_kin,v_kin,inferred\n"),
        accounts:String::from("material,case,rate,swap,tick,background,price,removed,energy,initial,received,out,back,net,u_work,v_work,u_kin,v_kin,peak,when,trough,error,balance\n"),
        meter:String::from("material,case,rate,swap,law,quantum,ticks,active,opposed,silent,true_net,net,out,back,max,mae\n")
    };
    for case in [
        "cold",
        "cold_opp",
        "cold_left",
        "cold_half",
        "blank",
        "exchange",
        "rest",
        "control40",
        "like",
        "opposite",
        "left",
        "fixed",
        "rest_like",
        "late",
        "uncut",
        "buried",
    ] {
        if run.small && !matches!(case, "cold" | "blank" | "like" | "opposite" | "buried") {
            continue;
        }
        t.follow("standard", base, case, true);
    }
    for rate in [8, 16, 32, 64, 128, 256, 512] {
        if run.small && rate != 32 {
            continue;
        }
        for swapped in [false, true] {
            if rate == 32 && !swapped {
                continue;
            }
            for case in ["cold", "like", "blank", "buried", "opposite"] {
                t.follow(
                    "standard",
                    Setting {
                        rate,
                        swapped,
                        ..base
                    },
                    case,
                    false,
                );
            }
        }
    }
    for (label, s) in [
        (
            "free",
            Setting {
                reach: [0.; 2],
                ..base
            },
        ),
        (
            "single",
            Setting {
                reach: [1., 0.],
                ..base
            },
        ),
        (
            "shallow",
            Setting {
                depths: [8; 3],
                ..base
            },
        ),
        (
            "long",
            Setting {
                depths: [144; 3],
                ..base
            },
        ),
        (
            "short_c",
            Setting {
                depths: [72, 72, 64],
                ..base
            },
        ),
        (
            "mismatch",
            Setting {
                k: [4., 4.04],
                ..base
            },
        ),
    ] {
        if run.small && !matches!(label, "free" | "short_c") {
            continue;
        }
        for case in ["blank", "like", "opposite", "exchange", "buried"] {
            t.follow(label, s, case, false);
        }
    }
    run.write("path", &t.paths);
    run.write("accounts", &t.accounts);
    run.write("meter", &t.meter);
    run.write("previous", &previous(run.small));
}
