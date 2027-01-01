#![forbid(unsafe_code)]
//! A film of selected thermal histories. Negative times are reconstructed
//! by reversing the momenta at the fork and computing the earlier state.
mod common;
use aether_loom::{
    cross::{trace, AFTER},
    lab::{advance, Ring, RATE, READ, SPEED},
    recoil::first,
    shuttle::stock,
    Motion,
};
use aether_loom::{lab::date, recoil::follow};
use common::Run;
use std::fmt::Write;
fn map(w: &Ring) -> String {
    let mut z = String::new();
    for i in 0..16 {
        let c = match w.bend(i).shape() {
            None => 'o',
            Some(s) => {
                if s.side > 0 {
                    'p'
                } else if s.side < 0 {
                    'm'
                } else {
                    'u'
                }
            }
        };
        z.push(c);
    }
    z
}
fn diff(a: &Ring, b: &Ring, i: usize) -> f64 {
    let (x, y) = (a.0[i], b.0[i]);
    0.5 * ((x.a - y.a).powi(2)
        + (x.b - y.b).powi(2)
        + (x.stretch() - y.stretch()).powi(2)
        + (x.y - y.y).powi(2))
}
fn row(s: &mut String, w: &Ring, i: usize, j: usize) {
    let a = w.bend(i);
    let b = w.bend(j);
    let tag = map(w);
    write!(
        s,
        ",{tag},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
        a.z,
        a.v,
        a.a,
        a.b,
        b.z,
        b.v,
        b.a,
        b.b,
        stock(w, i),
        stock(w, j)
    )
    .unwrap();
}
fn duration(run: &Run) {
    let mut rows=String::from("seed,arm,site,side,first,lose,fold,opposed,work_first,return,long,work_long,flat,missing,changes,labour,error\n");
    for seed in 0..if run.small { 8 } else { 2048 } {
        let Some(s) = first(seed, SPEED, RATE) else {
            continue;
        };
        let f = s.first;
        if f.ties != 1 {
            continue;
        }
        for (arm, strength, limit) in [
            ("free", 0., 0),
            ("off", 1., 8 * RATE),
            ("early", 1., RATE / 4),
        ] {
            let (mut back, mut long) = (None, None);
            let mut open = true;
            let (mut changes, mut time, mut start, mut count) = (0, 0, 0, 0);
            let (mut charge, mut first_bill, mut cost, mut fold) = (0., 0., 0., 0);
            let mut last = 0.;
            let r = follow(s, SPEED, RATE, strength, limit, 8, |u| {
                let h = u.w.bend(f.i);
                let current = h.shape().is_some();
                if open != current {
                    changes += 1;
                }
                if current {
                    if changes > 0 {
                        back.get_or_insert(u.at);
                    }
                    last = h.b;
                    time = 0;
                } else {
                    if open {
                        start = u.at;
                        charge = u.life.bill;
                        if changes == 1 {
                            first_bill = charge;
                            if last * h.b > 0. {
                                fold = h.b.signum() as i8;
                            }
                        }
                    }
                    count += 1;
                    time += 1;
                    if time > RATE && long.is_none() {
                        long = Some(start);
                        cost = charge;
                    }
                }
                open = current;
            });
            writeln!(rows,"{seed},{arm},{},{},{},{},{fold},{},{first_bill:.12},{},{},{cost:.12},{},{count},{changes},{:.12},{:.6e}",f.i,f.side,date(r.collapse),date(r.loose),fold==f.side,date(back),date(long),date(r.flat),r.bill,r.err).unwrap();
        }
    }
    run.write("duration", &rows);
}
fn main() {
    let run = Run::start();
    duration(&run);
    let mut s = String::from("seed,t,old,new");
    for k in ["a", "b"] {
        for name in [
            "map",
            "z",
            "v",
            "curvature",
            "tilt",
            "to_z",
            "to_v",
            "to_curvature",
            "to_tilt",
            "from_energy",
            "to_energy",
        ] {
            write!(s, ",{name}_{k}").unwrap();
        }
    }
    writeln!(s, ",difference,near_old,near_new").unwrap();
    let mut q = String::from("seed,t,site,x_a,y_a,a_a,b_a,x_b,y_b,a_b,b_b\n");
    let m = Motion::new(SPEED, RATE).unwrap();
    for seed in [14, 91, 322, 336, 1526, 1624] {
        if run.small && seed != 1624 {
            continue;
        }
        let v = first(seed, SPEED, RATE).unwrap();
        let i = v.first.i;
        let p = trace(v, SPEED, RATE, AFTER).pair.unwrap();
        let next = p.meet[1].unwrap();
        let j = next.i;
        for dt in [-1_i32, 1] {
            let mut a = v.state;
            let mut b = a.partner(i).unwrap();
            if dt < 0 {
                a.reverse();
                b.reverse();
            }
            for k in 0..=if dt < 0 { v.first.t } else { AFTER } {
                if k > 0 {
                    for w in [&mut a, &mut b] {
                        advance(&m, w, RATE / READ);
                    }
                }
                if dt < 0 && k == 0 {
                    continue;
                }
                let t = dt * (k as i32);
                let event = t == 0
                    || (dt < 0 && k == v.first.t)
                    || (dt > 0 && (k == p.quiet.unwrap() || k == next.t));
                if seed != 1624
                    && !event
                    && k % 4 != 0
                    && k > 16
                    && k.abs_diff(next.t) > 16
                    && k.abs_diff(p.quiet.unwrap()) > 8
                {
                    continue;
                }
                let (mut x, mut y) = (a, b);
                if dt < 0 {
                    x.reverse();
                    y.reverse();
                }
                write!(s, "{seed},{t},{i},{j}").unwrap();
                row(&mut s, &x, i, j);
                row(&mut s, &y, i, j);
                let sum = |loc: usize| {
                    ((loc + 15)..=(loc + 17))
                        .map(|k| diff(&x, &y, k % 16))
                        .sum::<f64>()
                };
                writeln!(
                    s,
                    ",{:.12e},{:.12e},{:.12e}",
                    (0..16).map(|k| diff(&x, &y, k)).sum::<f64>(),
                    sum(i),
                    sum(j)
                )
                .unwrap();
                if event {
                    for (u, (c, d)) in x.0.iter().zip(y.0).enumerate() {
                        writeln!(q,"{seed},{t},{u},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e}",c.x,c.y,c.a,c.b,d.x,d.y,d.a,d.b).unwrap();
                    }
                }
            }
        }
    }
    run.write("passage", &s);
    run.write("snapshots", &q);
}
