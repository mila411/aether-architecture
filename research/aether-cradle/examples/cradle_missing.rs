#![forbid(unsafe_code)]
//! Follow up the loss selected in mixtures.csv. Reserve a second
//! block of seeds, keep gains too, and use the original mark.
mod common;
use aether_cradle::{
    joint::{Joint, Jointed},
    lab::Source,
    Cradle, Setting, State, F,
};
use common::Run;
use std::fmt::Write;

fn rig(rate: usize, swapped: bool) -> Jointed {
    let j = Joint::UPRIGHT;
    Jointed::new(
        Setting {
            rate,
            swapped,
            ..Cradle::tuned().setting()
        },
        2,
        [j, j.turned()],
    )
    .unwrap()
}
#[derive(Clone, Copy)]
struct Peak {
    spring: f64,
    when: usize,
    first: i64,
    work: f64,
    at: f64,
}
impl Peak {
    fn new() -> Self {
        Self {
            spring: 0.,
            when: 0,
            first: -1,
            work: 0.,
            at: 0.,
        }
    }
    fn sample(&mut self, t: usize, x: &State, cost: f64) {
        let f = x.spring(F);
        if f.abs() > self.spring.abs() {
            self.spring = f;
            self.when = t;
            self.work = x.pair(F) - cost;
        }
        if self.first < 0 && f.abs() >= 1. {
            self.first = t as i64;
            self.at = x.pair(F) - cost;
        }
    }
}
fn start(w: &Jointed, seed: u64, mode: &str) -> State {
    let mut x = w.warm(seed, 20.);
    match mode {
        "blank" => x,
        "opposite" => w.write(&x, Source::Opposite, 20.),
        "reverse" => {
            // Reverse the launch sign relative to exactly the same background.
            let mut z = x.values().to_vec();
            z[1] = -z[1];
            z[17] = -z[17];
            x = w.write(&w.state(z).unwrap(), Source::Opposite, 20.);
            let mut z = x.values().to_vec();
            z[1] = -z[1];
            z[17] = -z[17];
            w.state(z).unwrap()
        }
        "like" => w.write(&x, Source::Like, 20.),
        _ => unreachable!(),
    }
}
fn follow(w: &Jointed, rate: usize, seed: u64, mode: &str, save: bool, curve: &mut String) -> Peak {
    let mut x = start(w, seed, mode);
    let energy = x.energy();
    let e = x.pair(F);
    let mut p = Peak::new();
    for t in 0..=128 * rate {
        if t > 0 {
            w.step(&mut x);
        }
        p.sample(t, &x, e);
        if save && (t % 4 == 0 || x.spring(F).abs() > 0.95) {
            writeln!(
                curve,
                "{seed},{mode},{t},{:.12},{:.12},{:.12}",
                x.spring(F),
                x.speed(F),
                x.pair(F) - e
            )
            .unwrap();
        }
    }
    assert!((x.energy() - energy).abs() < 1e-8);
    p
}
fn main() {
    let run = Run::start();
    let mut survey =
        String::from("seed,block,blank,old,first_blank,first_old,mark_blank,mark_old,lost,added\n");
    let mut finer = String::from("seed,rate,swap,case,peak,tick,first,at_first,at_peak\n");
    let mut curve = String::from("seed,case,tick,f,f_v,net\n");
    let standard = rig(32, false);
    let mut focus = vec![0];
    let mut count = 0;
    for seed in 0..if run.small { 4 } else { 512 } {
        let a = follow(&standard, 32, seed, "blank", false, &mut curve);
        let b = follow(&standard, 32, seed, "opposite", false, &mut curve);
        let lost = a.first >= 0 && b.first < 0;
        let added = a.first < 0 && b.first >= 0;
        if seed < 256 && lost {
            count += 1;
            if seed != 0 {
                focus.push(seed);
            }
        }
        writeln!(
            survey,
            "{seed},{},{:.12},{:.12},{},{},{:.12},{:.12},{lost},{added}",
            seed / 256,
            a.spring,
            b.spring,
            a.first,
            b.first,
            a.at,
            b.at
        )
        .unwrap();
    }
    if !run.small {
        assert_eq!(count, 1);
    }
    for seed in focus {
        for rate in [16, 32, 64, 128, 256, 512] {
            if run.small && rate != 32 {
                continue;
            }
            for swapped in [false, true] {
                let w = rig(rate, swapped);
                for tag in ["blank", "opposite", "reverse", "like"] {
                    let p = follow(&w, rate, seed, tag, rate == 32 && !swapped, &mut curve);
                    writeln!(
                        finer,
                        "{seed},{rate},{swapped},{tag},{:.12},{},{},{:.12},{:.12}",
                        p.spring, p.when, p.first, p.at, p.work
                    )
                    .unwrap();
                }
            }
        }
    }
    run.write("search", &survey);
    run.write("refinement", &finer);
    run.write("edge", &curve);
}
