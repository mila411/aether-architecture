#![forbid(unsafe_code)]
//! Two nonlinear bonds, no linear response shortcut.
mod common;
use aether_cradle::{
    joint::{Joint, Jointed},
    lab::Source,
    sight::Reading,
    Cradle, Flow, Setting, State, F,
};
use common::Run;
use std::fmt::Write;

const NAMES: [&str; 4] = ["blank", "like", "opposite", "difference"];

fn build(s: Setting, depth: usize, law: &str) -> Jointed {
    let j = Joint::UPRIGHT;
    let pair = match law {
        "linear" => [Joint::STANDARD; 2],
        "same" => [j, j],
        "turned" => [j, j.turned()],
        _ => unreachable!(),
    };
    Jointed::new(s, depth, pair).unwrap()
}
fn gap(x: &State, y: &State) -> f64 {
    x.values()
        .iter()
        .zip(y.values())
        .map(|(p, q)| (p - q).abs())
        .fold(0., f64::max)
}

#[derive(Default, Clone, Copy)]
struct Trial {
    flow: Flow,
    peak: f64,
    motion: f64,
    hand: f64,
    first: i64,
    start: [f64; 2],
    net: f64,
    port: f64,
}
impl Trial {
    fn initial(w: &Jointed, x: &State) -> Self {
        Self {
            start: [w.received(x), x.pair(F)],
            first: -1,
            ..Self::default()
        }
    }
    fn add(&mut self, x: &State, blank: &State, t: usize) {
        self.net = x.pair(F) - self.start[1];
        self.port = self.flow.net();
        self.peak = self.peak.max(x.pair(F));
        self.motion = self
            .motion
            .max((x.spring(F) - blank.spring(F)).abs())
            .max((x.speed(F) - blank.speed(F)).abs());
        self.hand = self.hand.max(Reading::at(x).gap(Reading::at(blank)));
        if self.first < 0 && x.spring(F).abs() >= 1. {
            self.first = t as i64;
        }
    }
    fn check(&self, w: &Jointed, x: &State, e: f64) -> f64 {
        (x.energy() - e)
            .abs()
            .max((self.net - self.flow.forward + self.flow.reverse).abs())
            .max((self.port - w.received(x) + self.start[0]).abs())
    }
}
#[derive(Default, Clone, Copy)]
struct Summary {
    sum: f64,
    ss: f64,
    delta: f64,
    ds: f64,
    port: f64,
    ps: f64,
    helps: usize,
    hurts: usize,
    at: usize,
    hit: usize,
    new: usize,
    lost: usize,
    seen: usize,
    noticed: usize,
    area: f64,
    max: f64,
    positive: [usize; 4],
}
impl Summary {
    fn add(
        &mut self,
        r: Trial,
        blank: Trial,
        before: [f64; 2],
        after: [f64; 2],
        mark: bool,
        error: f64,
    ) {
        self.max = self.max.max(error);
        let d = r.net - blank.net;
        self.sum += r.net;
        self.ss += r.net * r.net;
        self.delta += d;
        self.ds += d * d;
        self.port += r.port;
        self.ps += r.port * r.port;
        self.helps += usize::from(d > 1e-9);
        self.hurts += usize::from(d < -1e-9);
        self.seen += usize::from(r.motion > 1e-8);
        self.noticed += usize::from(r.hand > 1e-8);
        self.hit += usize::from(r.first >= 0);
        self.new += usize::from(r.first >= 0 && blank.first < 0);
        self.lost += usize::from(r.first < 0 && blank.first >= 0);
        self.at += usize::from(mark);
        self.area += r.peak;
        for (p, q) in self
            .positive
            .iter_mut()
            .zip(before.into_iter().chain(after))
        {
            *p += usize::from(q > 0.);
        }
    }
    fn save(&self, table: &mut String, key: &str, n: usize) {
        let t = n as f64;
        let se = |s: f64, ss: f64| ((ss / t - (s / t).powi(2)).max(0.) / (t - 1.)).sqrt();
        let [a, c, b, d] = self.positive;
        writeln!(table,"{key},{n},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{},{},{},{},{},{},{a},{c},{b},{d},{:.6e}",
          self.sum/t,se(self.sum,self.ss),self.delta/t,se(self.delta,self.ds),self.port/t,se(self.port,self.ps),self.area/t,
          self.helps,self.hurts,self.seen,self.noticed,self.at,self.hit,self.new,self.lost,self.max).unwrap();
        assert!(self.max < 1e-8);
    }
}
struct Files {
    trials: String,
    curve: String,
    results: String,
}
struct Experiment<'a> {
    rig: &'a str,
    law: &'a str,
    s: Setting,
    depth: usize,
}
impl Experiment<'_> {
    fn run(&self, n: usize, out: &mut Files) {
        let s = self.s;
        let w = build(s, self.depth, self.law);
        let mut results = [[Summary::default(); 4]; 2];
        let rate = s.rate;
        let pivot = 3142 * rate / 32;
        let rig = self.rig;
        let law = self.law;
        for draw in 0..=n {
            let cold = draw == 0;
            let z = if cold {
                w.blank()
            } else {
                w.warm((draw - 1) as u64, 20.)
            };
            let mut x = [
                z.clone(),
                w.write(&z, Source::Like, 20.),
                w.write(&z, Source::Opposite, 20.),
                w.rock(&z, 20.),
            ];
            let before = w.extensions(&z);
            let origin = x.clone();
            let mut trials = x.each_ref().map(|a| Trial::initial(&w, a));
            for t in 0..=128 * rate {
                if t != 0 {
                    for (y, r) in x.iter_mut().zip(&mut trials) {
                        w.metered(y, &mut r.flow);
                    }
                }
                for (i, (y, r)) in x.iter().zip(&mut trials).enumerate() {
                    r.add(y, &x[0], t);
                    if rig == "base" && draw <= 1 && (t % 32 == 0 || t == pivot) {
                        let [a, c] = w.extensions(y);
                        writeln!(out.curve,"{law},{cold},{},{t},{a:.12},{c:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                         NAMES[i],Reading::at(y).hand,Reading::at(y).probe,y.spring(F),y.speed(F),r.port,r.net).unwrap();
                    }
                }
                if t != pivot && t != 128 * rate {
                    continue;
                }
                for (i, (y, r)) in x.iter().zip(trials).enumerate() {
                    let err = r.check(&w, y, origin[i].energy());
                    assert!(err < 1e-8);
                    if !cold && rig == "base" {
                        let index = usize::from(t != pivot);
                        results[index][i].add(
                            r,
                            trials[0],
                            before,
                            w.extensions(y),
                            y.spring(F).abs() >= 1.,
                            err,
                        );
                    }
                    if draw <= 1 {
                        let mut copy = y.clone();
                        copy.reverse();
                        for _ in 0..t {
                            w.step(&mut copy);
                        }
                        copy.reverse();
                        let reversal = gap(&origin[i], &copy);
                        writeln!(out.trials,"{rig},{law},{cold},{},{},{},{rate},{},{t},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{:.6e},{:.6e},{err:.6e},{reversal:.6e}",
                            NAMES[i],self.depth,s.depths[2],s.swapped,r.port,r.flow.out,r.flow.back,r.net,r.flow.forward,r.flow.reverse,r.peak,r.first,r.hand,r.motion).unwrap();
                    }
                }
            }
        }
        if rig == "base" {
            for (tick, row) in [pivot, 128 * rate].into_iter().zip(results) {
                for (name, stat) in NAMES.into_iter().zip(row) {
                    stat.save(&mut out.results, &format!("{law},{name},{tick}"), n);
                }
            }
        }
    }
}
fn main() {
    let run = Run::start();
    let mut out=Files{
        trials:String::from("rig,law,cold,case,depth,depth_c,rate,swap,tick,port,out,back,net,forward,reverse,peak,first,hand,f_gap,error,reversal\n"),
        curve:String::from("law,cold,case,tick,a,c,hand,probe,f,f_v,port,net\n"),
        results:String::from("law,case,tick,n,net,se,effect,paired_se,port,port_se,peak,helps,hurts,seen,noticed,mark,hit,extra,lost,a_plus,c_plus,a_end,c_end,error\n")
    };
    let s = Cradle::tuned().setting();
    for (rig, depth, line) in [
        ("base", 2, s),
        ("deep", 12, s),
        (
            "short_c",
            2,
            Setting {
                depths: [72, 72, 64],
                ..s
            },
        ),
        ("swapped", 2, Setting { swapped: true, ..s }),
        ("double", 2, Setting { rate: 64, ..s }),
        ("fine", 2, Setting { rate: 128, ..s }),
    ] {
        if run.small && rig != "base" {
            continue;
        }
        for law in ["linear", "same", "turned"] {
            let n = if rig != "base" {
                1
            } else if run.small {
                3
            } else {
                256
            };
            Experiment {
                rig,
                law,
                s: line,
                depth,
            }
            .run(n, &mut out);
        }
    }
    run.write("joints", &out.trials);
    run.write("mixing", &out.curve);
    run.write("mixtures", &out.results);
}
