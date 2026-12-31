#![forbid(unsafe_code)]
//! Initial questions in PROTOCOL.md, without any output sliders.
mod common;
use aether_murmur::{
    lab::{max_error, scale, Blank, Draw, Flow, Watch},
    Chamber, Material, State, A, B, C, N,
};
use common::Run;
use std::fmt::Write;

fn date(v: Option<usize>) -> i64 {
    v.map_or(-1, |t| t as i64)
}
fn marks(m: Watch) -> String {
    let first = date(m.first.map(|p| p.0));
    let side = m.first.map_or(0, |p| p.1);
    format!(
        "{:.12},{},{first},{side},{},{}",
        m.peak,
        m.when,
        date(m.quiet),
        date(m.again)
    )
}

struct Tables {
    time: String,
    runs: String,
}
impl Tables {
    fn follow(
        &mut self,
        w: &Chamber,
        case: &str,
        key: &str,
        mut z: State,
        units: usize,
        detailed: bool,
    ) {
        let start = z.clone();
        let a = w.ledger(&z);
        let mut flow = Flow::default();
        let mut watch = [Watch::default(); 2];
        let mut worst = 0_f64;
        let n = units * w.rate();
        for tick in 0..=n {
            if tick > 0 {
                w.metered_step(&mut z, &mut flow);
            }
            let r = w.read(&z);
            watch[0].update(tick, r.hand, r.momentum);
            watch[1].update(tick, r.tip, r.speed);
            if tick % (w.rate() / 4) != 0 {
                continue;
            }
            let b = w.ledger(&z);
            for i in 0..N {
                worst = worst.max((a.banks[i] - b.banks[i] - flow.out[i]).abs());
            }
            worst = worst
                .max((b.total() - a.total()).abs())
                .max((b.load - a.load - flow.to_load).abs())
                .max((b.visible() - a.visible() - flow.gross_out + flow.gross_in).abs());
            if detailed {
                let arms = b.banks.iter().sum::<f64>() - b.banks[A] - b.banks[B] - b.banks[C];
                writeln!(self.time,"{case},{tick},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{arms:.12},{:.12},{:.12},{:.12}",
                    r.hand,r.momentum,r.tip,r.speed,b.road,b.banks[A],b.banks[B],b.banks[C],flow.gross_out,flow.gross_in,flow.to_load).unwrap();
            }
        }
        assert!(worst < 1e-9);
        let end = w.ledger(&z);
        z.reverse();
        w.run(&mut z, n);
        z.reverse();
        let reverse = max_error(&start, &z);
        assert!(reverse < 1e-9);
        let j: f64 = (0..N).map(|i| w.current(&start, i)).sum();
        writeln!(self.runs,"{key},{units},{:.12},{:.12},{:.12},{j:.12},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{worst:.6e},{reverse:.6e}",
            a.total(),a.visible(),a.load,marks(watch[0]),marks(watch[1]),end.visible(),end.load,flow.gross_out,flow.gross_in,flow.to_load).unwrap();
    }
}

fn prepare(w: &Chamber, mode: &str, e: f64) -> State {
    let mut v = w.blank().values().to_vec();
    for i in 0..N {
        let c = if mode == "gradient" {
            ((9 - i) as f64).sqrt()
        } else {
            1.
        };
        for (j, a) in v[w.bank(i)].chunks_exact_mut(2).enumerate() {
            a[0] = if mode == "alternating" && j % 2 == 1 {
                -c
            } else {
                c
            };
            a[1] = match mode {
                "away" => -c,
                "toward" => c,
                _ => 0.,
            };
        }
    }
    scale(&mut v, e);
    w.state(v).unwrap()
}
fn main() {
    let run = Run::start();
    let mut t=Tables{
        time:String::from("case,tick,hand,p_b,tip,p_tip,road,a,b,c,sections,from_bath,to_bath,to_load\n"),
        runs:String::from("case,rate,swapped,source,cut,keep,export,import,units,energy,visible,load,current,h_peak,h_tick,h_first,h_sign,h_quiet,h_return,l_peak,l_tick,l_first,l_sign,l_quiet,l_return,end_visible,end_load,gross_out,gross_in,load_flow,budget_error,reverse_error\n"),
    };
    for rate in [32, 8, 16, 64, 128, 256] {
        if run.small && rate != 32 {
            continue;
        }
        for swap in [false, true] {
            let canonical = rate == 32 && !swap;
            if run.small && !canonical {
                continue;
            }
            let w = Chamber::new(Material::default(), rate, swap).unwrap();
            for (src, a, c) in [
                ("like", 1, 1),
                ("unlike", 1, -1),
                ("alone", 1, 0),
                ("dark", 0, 0),
                ("reverse", -1, -1),
                ("mirror", -1, 1),
                ("right", 0, 1),
            ] {
                if !canonical && src != "like" && src != "unlike" {
                    continue;
                }
                if run.small && !matches!(src, "like" | "unlike") {
                    continue;
                }
                let parent = w.pair(a, c);
                let key = format!("{src},{rate},{swap},{src},0,all,0,0");
                t.follow(
                    &w,
                    src,
                    &key,
                    parent.clone(),
                    256,
                    canonical && matches!(src, "like" | "alone" | "unlike"),
                );
                for cut in [16, 32, 64, 128] {
                    if (!canonical || run.small) && cut != 32 {
                        continue;
                    }
                    let mut uncut = parent.clone();
                    w.run(&mut uncut, rate * cut);
                    let mut z = uncut.clone();
                    let out = w.rest(&mut z);
                    let e = z.energy();
                    let detailed =
                        canonical && cut == 32 && matches!(src, "like" | "unlike" | "alone");
                    let case = format!("{src}{cut}");
                    let key = format!("{case},{rate},{swap},{src},{cut},bath,{out:.12},0");
                    t.follow(&w, &case, &key, z.clone(), 128, detailed);
                    if !(canonical && cut == 32 && matches!(src, "like" | "unlike")) {
                        continue;
                    }
                    for how in [
                        "whole", "visible", "blank", "random", "momenta", "left", "far", "equal",
                    ] {
                        let mut y = z.clone();
                        let (mut debit, mut credit) = (out, 0.);
                        match how {
                            "whole" => {
                                y = uncut.clone();
                                debit = 0.;
                            }
                            "visible" => {
                                let mut v = uncut.values().to_vec();
                                v[w.hidden()].fill(0.);
                                y = w.state(v).unwrap();
                                debit = e;
                            }
                            "blank" => {
                                y = w.blank();
                                debit = uncut.energy();
                            }
                            "random" => {
                                y = w.sample(Blank::Bath, 0, e);
                                debit = uncut.energy();
                                credit = e;
                            }
                            "momenta" => y.reverse(),
                            "left" => w.flip(&mut y, 1 << A),
                            "far" => {
                                let mut v = y.values().to_vec();
                                for i in 0..N {
                                    let b = w.bank(i);
                                    v[b.start..(b.start + 16).min(b.end)].fill(0.);
                                }
                                y = w.state(v).unwrap();
                                debit = uncut.energy() - y.energy();
                            }
                            "equal" => {
                                let mut v = y.values().to_vec();
                                scale(&mut v, 20.);
                                y = w.state(v).unwrap();
                                credit = 20. - e;
                            }
                            _ => unreachable!(),
                        }
                        let case = format!("{src}_{how}");
                        let key = format!(
                            "{case},{rate},{swap},{src},{cut},{how},{debit:.12},{credit:.12}"
                        );
                        t.follow(&w, &case, &key, y, 128, src == "like");
                    }
                }
            }
        }
    }
    let w = Chamber::new(Material::default(), 32, false).unwrap();
    for mode in [
        "uniform",
        "gradient",
        "alternating",
        "away",
        "toward",
        "disorder",
        "seated",
        "equilibrium",
    ] {
        let x = match mode {
            "seated" => w.sample(Blank::Seated, 0, 20.),
            "equilibrium" => w.sample(Blank::Whole, 0, 20.),
            "disorder" => {
                let mut v = w.blank().values().to_vec();
                let mut draw = Draw::new(0);
                for pair in v[w.hidden()].chunks_exact_mut(2) {
                    draw.shell(pair, 20. / 222.);
                }
                w.state(v).unwrap()
            }
            _ => prepare(&w, mode, 20.),
        };
        let key = format!("{mode},32,false,none,0,{mode},0,20");
        t.follow(&w, mode, &key, x, 128, true);
    }
    for (case, mat) in [
        (
            "no_load",
            Material {
                load: None,
                ..Material::default()
            },
        ),
        (
            "no_bath",
            Material {
                depth: [0; N],
                ..Material::default()
            },
        ),
    ] {
        let w = Chamber::new(mat, 32, false).unwrap();
        t.follow(
            &w,
            case,
            &format!("{case},32,false,like,0,{case},0,0"),
            w.pair(1, 1),
            256,
            true,
        );
    }
    run.write("history", t.runs);
    run.write("course", t.time);
}
