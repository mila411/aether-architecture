#![forbid(unsafe_code)]
//! Inspect the wave left after a disappearance. Count even holds that
//! the 16-sample screen might miss. No intervention on the live arm.
mod common;
use aether_loom::{
    lab::{date, distance, Screen},
    probe::bound,
};
use aether_purl::{
    lab::{substeps, Balance},
    part::Part,
    recoil::{Arm, Fork, WINDOW},
    Control, Medium,
};
use std::fmt::Write;

const CASES: [(u64, usize); 7] = [
    (18, 4),
    (69, 4),
    (80, 6),
    (306, 7),
    (915, 9),
    (1015, 3),
    (1118, 14),
];
struct Book {
    paths: String,
    summary: String,
    starts: String,
}

fn run(book: &mut Book, seed: u64, j: usize, name: &str, rate: usize) {
    let m = Medium::usual(rate);
    let sub = substeps(m);
    let mut v = Fork::first(m, seed).unwrap().lost(m).unwrap();
    let arm = match name {
        "off" => Arm::Off,
        "supply" => Arm::Supply,
        _ => Arm::Live,
    };
    let mut watch = Screen::default();
    let mut bal = Balance::new(&v.w);
    let i = v.old.i;
    let tick = v.date;
    let mut open = None;
    let mut into = 0.;
    let mut external = 0.;
    let mut part = Part::<16>::default();
    let mut max_part = 0_f64;
    let mut floor = f64::INFINITY;
    let mut any = None;
    let mut remote = None;
    let mut at = None;
    let mut longest = 0;
    let mut longest_remote = 0;
    let mut longest_j = 0;
    let mut emitted = 0.;
    let mut cross = 0.;
    let mut next = None;
    let mut next_j = None;
    let detailed =
        matches!(seed, 69 | 18 | 80) && rate == 64 && matches!(name, "live" | "off" | "supply");
    let steps = WINDOW * sub;
    if name == "live" && rate == 64 {
        for (k, (p, q)) in v.w.line.0.into_iter().zip(v.w.wave).enumerate() {
            writeln!(
                book.starts,
                "{seed},{tick},{i},{j},{k},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e}",
                p.x, p.y, q.r, p.a, p.b, q.p
            )
            .unwrap();
        }
    }
    for k in 0..=2 * steps {
        if k > 0 {
            let active = open.is_none();
            let mut stage = 0;
            let track = v.lab.needs_bound();
            let source = (active && arm != Arm::Off).then_some(i);
            let control = if active {
                arm.control(i)
            } else {
                Control::Free
            };
            let report = m.account(&mut v.w, control, |a, b| {
                if track {
                    floor = floor.min(bound(a, b));
                }
                part.drift(m, stage, a, b, source);
                stage += 1;
            });
            if active {
                into += report.into[i];
                external += report.external;
                if v.w.local(i).chord() >= 0. {
                    open = Some(k);
                    emitted = part.energy();
                    cross = part.projection(&v.w.wave) - 2. * emitted;
                    external += match name {
                        "subtract" => part.add_to(&mut v.w, -1.),
                        "reflect" => part.reflect(&mut v.w),
                        _ => 0.,
                    };
                }
            }
            if k % sub == 0 {
                v.date += 1;
                v.lab.observe(v.date, m, &v.w, floor);
                floor = f64::INFINITY;
            }
        }
        let e = (part.work - part.energy()).abs();
        assert!(e < 1e-5);
        max_part = max_part.max(e);
        bal.check(&v.w, external);
        watch.read(k, &v.w.line);
        for (p, s) in watch.spot.iter().enumerate() {
            if k <= steps {
                longest = longest.max(s.run);
                if distance::<16>(p, i) >= 3 {
                    longest_remote = longest_remote.max(s.run);
                }
                if p == j {
                    longest_j = longest_j.max(s.run);
                }
            }
            if s.run != rate + 1 {
                continue;
            }
            if k <= steps {
                any.get_or_insert(k);
                if distance::<16>(p, i) >= 3 {
                    remote.get_or_insert(k);
                }
                if p == j {
                    at.get_or_insert(k);
                }
            } else {
                next.get_or_insert(k);
                if p == j {
                    next_j.get_or_insert(k);
                }
            }
        }
        if detailed && k <= steps && k % sub == 0 {
            let a = v.w.local(i);
            let z = v.w.local(j);
            let p = v.w.line.bend(j).shape();
            let force = z.force(m);
            let q = (part.wave[(j + 1) % 16].p - part.wave[(j + 15) % 16].p)
                * std::f64::consts::FRAC_1_SQRT_2;
            let mut field = v.w;
            field.wave = part.wave;
            writeln!(book.paths,"{seed},{name},{},{},{:.7},{:.7},{:.8},{:.8},{:.8},{:.7},{},{},{:.7},{:.7},{force:.7},{q:.7},{:.7}",v.date,v.w.line.places(),a.chord(),a.power(m),into,part.energy(),external,z.chord(),p.is_some(),z.side(),z.bend().z,p.map_or(0.,|f|f.reserve),field.local(j).force(m)).unwrap();
        }
    }
    let h = v.lab.history;
    let x = h.second;
    let span = |n: usize| n.saturating_sub(1) as f64 / rate as f64;
    writeln!(book.summary,"{seed},{rate},{name},{tick},{i},{j},{},{:.12},{:.12},{:.12},{:.12},{},{:.9e},{},{},{},{},{},{},{:.9},{:.9},{:.9},{},{},{:.6e},{:.6e},{:.6e}",date(open),into,external,emitted,cross,date(h.gap),h.floor,date(x.map(|a|a.event.t)),date(x.map(|a|a.event.i)),x.map_or(0,|a|a.event.side),date(any),date(remote),date(at),span(longest),span(longest_remote),span(longest_j),date(next),date(next_j),bal.error,bal.violation,max_part).unwrap();
}
fn main() {
    let r = common::Run::start();
    let mut book=Book{
        summary:String::from("seed,rate,arm,fork,i,j,open,into,external,emitted,cross,gap,floor,second,place,sign,any,remote,at,span,far_span,span_j,next,next_j,error,sums,part_error\n"),
        paths:String::from("seed,arm,tick,places,s,power,into,part,external,target,well,side,z,reserve,force,source_shear,source_force\n"),
        starts:String::from("seed,fork,i,j,k,x,y,r,a,b,p\n")
    };
    for (seed, j) in CASES {
        if r.small && seed != 69 {
            continue;
        }
        for rate in [64, 128, 256, 512] {
            if r.small && rate > 128 {
                continue;
            }
            for arm in ["live", "off", "supply", "subtract", "reflect"] {
                run(&mut book, seed, j, arm, rate);
            }
        }
    }
    r.write("release", &book.summary);
    r.write("separation", &book.starts);
    r.write("motion", &book.paths);
}
