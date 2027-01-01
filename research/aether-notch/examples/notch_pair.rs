#![forbid(unsafe_code)]
//! Hold the instrument fixed at a date. How far into the past and
//! the future do two chambers look the same under finite resolution?
mod common;
use aether_notch::{
    scenes::scene,
    study::{tick, Watch},
    twins::{distance, local, rewind, twin},
    Design, Machine, World, END,
};
use common::Run;
use std::fmt::Write;

fn maximum(x: &[f64], y: &[f64]) -> f64 {
    x.iter()
        .zip(y)
        .map(|(a, b)| (a - b).abs())
        .fold(0., f64::max)
}

fn compare(w: &Machine, a: &World, b: &World, windows: &mut String, near: &mut String) {
    let d = w.design();
    let n = END * d.rate;
    assert_eq!(a.energy(d), b.energy(d));
    assert_eq!(local(a), local(b));
    let mut different = 0;
    for (i, (x, y)) in a.line.values().iter().zip(b.line.values()).enumerate() {
        if x != y {
            assert_eq!(i % 2, 1);
            assert_eq!(*x, -*y);
            different += 1;
        }
    }
    assert_eq!(different, 61);
    let levels = [0., 1e-12, 1e-9, 1e-6, 1e-3, 1e-2, 0.1];
    for dir in [-1, 1] {
        let (mut x, mut y) = (a.clone(), b.clone());
        if dir < 0 {
            x.reverse();
            y.reverse();
        }
        let mut first = [[None; 7]; 4];
        for i in 0..=n {
            if i != 0 {
                w.step(&mut x);
                w.step(&mut y);
            }
            let (s, t) = (local(&x), local(&y));
            let gap = [
                distance(&x, &y),
                maximum(&s, &t),
                maximum(&s[8..10], &t[8..10]),
                maximum(&s[10..], &t[10..]),
            ];
            for (g, hits) in gap.into_iter().zip(&mut first) {
                for (epsilon, item) in levels.into_iter().zip(hits) {
                    if g > epsilon {
                        item.get_or_insert(i);
                    }
                }
            }
            if (dir == 1 || i != 0) && (i < 64 || i % 16 == 0) {
                writeln!(
                    near,
                    "{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12},{:.12},{:.12},{:.12}",
                    dir * i as i32,
                    gap[0],
                    gap[1],
                    gap[2],
                    gap[3],
                    x.f(),
                    y.f(),
                    x.ink.q,
                    y.ink.q
                )
                .unwrap();
            }
        }
        for (channel, hits) in ["whole", "local", "tip", "ink"].into_iter().zip(first) {
            for (epsilon, item) in levels.into_iter().zip(hits) {
                writeln!(
                    windows,
                    "{dir},{channel},{epsilon},{},{}",
                    tick(item),
                    item.map_or(n as i64, |i| i as i64 - 1)
                )
                .unwrap();
            }
        }
    }
}

fn main() {
    let run = Run::start();
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    let prior = scene("past").unwrap().release(&w);
    let mut a = prior.clone();
    let r = Watch::finish(&w, &mut a);
    assert!(r.peak > 1.17 && r.max_work() > 0.7 && r.stored());
    let (b, n) = twin(&w, &a, 36, 16446);
    assert_eq!(n, 61);
    let z = rewind(&w, &b);
    assert!(z.confined(d) && z.side(d) == 0);
    let mut windows = String::from("direction,channel,epsilon,first_above,through\n");
    let mut near = String::from("offset,whole,local,tip,ink,f_a,f_b,x_a,x_b\n");
    compare(&w, &a, &b, &mut windows, &mut near);
    let mut start = String::from("site,q_a,p_a,q_b,p_b,final_q,final_p_a,final_p_b\n");
    for i in 0..=235 {
        let at = |x: &World| {
            if i == 235 {
                (x.ink.q, x.ink.p)
            } else {
                (x.line.spring(i), x.line.speed(i))
            }
        };
        let (q, p) = at(&prior);
        let (u, v) = at(&z);
        let (r, s) = at(&a);
        let (t, w) = at(&b);
        assert_eq!(r, t);
        writeln!(
            start,
            "{i},{q:.17e},{p:.17e},{u:.17e},{v:.17e},{r:.17e},{s:.17e},{w:.17e}"
        )
        .unwrap();
    }
    let mut replay=String::from("tick,f_a,v_a,x_a,p_a,work_a,held_a,first_a,ridges_a,f_b,v_b,x_b,p_b,work_b,held_b,first_b,ridges_b,local_gap\n");
    let (mut x, mut y) = (prior, z);
    let (mut ra, mut rb) = (Watch::start(&w, &x), Watch::start(&w, &y));
    for i in 0..=END * d.rate {
        if i > 0 {
            ra.advance(&w, &mut x);
            rb.advance(&w, &mut y);
        }
        let stride = if run.small { 64 } else { 8 };
        if i % stride == 0
            || [
                ra.first,
                rb.first,
                ra.first_ridge,
                rb.first_ridge,
                ra.first_held,
                rb.first_held,
            ]
            .contains(&Some(i))
        {
            write!(replay, "{i}").unwrap();
            for (v, t) in [(&x, &ra), (&y, &rb)] {
                write!(
                    replay,
                    ",{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{}",
                    v.f(),
                    v.line.speed(aether_cradle::F),
                    v.ink.q,
                    v.ink.p,
                    t.work(v),
                    t.stored(),
                    tick(t.first),
                    t.crossings
                )
                .unwrap();
            }
            writeln!(replay, ",{:.12e}", maximum(&local(&x), &local(&y))).unwrap();
        }
    }
    assert_eq!(x, a);
    assert!(rb.clean_gap() && rb.stored() && distance(&y, &b) < 1e-8);
    run.write("witness", &replay);
    run.write("states", &start);
    run.write("windows", &windows);
    run.write("distance", &near);
}
