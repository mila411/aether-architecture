#![forbid(unsafe_code)]
//! Try to change just a previous mark. Also disturb the environment of
//! thermal forks identically in both histories. Keep all old deadlines.
mod common;
use aether_loom::{
    cross::{trace, AFTER, GAP},
    flight::{prior, Cord, Windows, N},
    lab::{advance, date, distance, Balance, Ring, RATE, READ, SPEED},
    probe::{gap, margin},
    recoil::first,
    shuttle::{middle, selected, stock, Launch, Trial},
    Line, Motion, Relief,
};
use common::Run;
use std::fmt::Write;
fn interval<const L: usize>(m: &Motion, w: &mut Line<L>, i: usize, side: i8, n: usize) -> f64 {
    let mut low = margin(w, i, side);
    for _ in 0..n {
        m.step(w);
        low = low.min(margin(w, i, side));
    }
    low
}
fn change(s: &mut String, tag: &str, m: &Motion, parent: Cord, t: Windows, offset: usize) {
    let at = t.begin + offset;
    let z = parent.bend(t.old).z;
    let Some(mut q) = parent.partner(t.old) else {
        writeln!(s, "{tag},{offset},{z:.12},false,0,0,0,0,0,0,false,0").unwrap();
        return;
    };
    let cost = q.energy() - parent.energy();
    assert!(cost.abs() < 1e-10);
    let alt = q.bend(t.old).z;
    let mut earlier = q;
    earlier.reverse();
    let initial = interval(m, &mut earlier, t.old, -t.sign, offset).min(interval(
        m,
        &mut q,
        t.old,
        -t.sign,
        t.source() - at,
    ));
    advance(m, &mut q, t.zero - t.rate / 4 - t.source());
    let floor = gap(m, &mut q, t.rate / 2);
    advance(m, &mut q, t.target() - t.zero - t.rate / 4);
    let mut kept = q;
    let same = interval(m, &mut kept, t.new, t.next, t.rate);
    let flipped = interval(m, &mut q, t.new, -t.next, t.rate);
    assert_eq!(kept, q);
    writeln!(s,"{tag},{offset},{z:.12},true,{alt:.12},{cost:.6e},{initial:.12},{floor:.12},{same:.12},{flipped:.12},{},{:.6e}",q.bend(t.old).shape().is_none(),q.energy()-parent.energy()).unwrap();
}
fn local(s: &mut String, seed: u64, temp: f64) {
    let c = selected();
    let w = middle::<N>(c, seed, temp, Launch::Both);
    let tr = Trial::calculate(c, w, RATE);
    if !tr.paid {
        return;
    }
    let m = Motion::new(c.speed, RATE).unwrap();
    for (j, v) in w.into_iter().enumerate() {
        let t = Windows::of(tr, j, RATE);
        let tag = format!("{seed},{temp},{j}");
        let mut x = prior(&m, v, t.zero);
        advance(&m, &mut x, t.begin);
        for k in 0..=2 {
            if k > 0 {
                advance(&m, &mut x, t.rate / 2);
            }
            change(s, &tag, &m, x, t, k * t.rate / 2);
        }
    }
}
// Rotate the relative velocity of two adjacent masses. The mean stays
// fixed. Orthogonality preserves both kinetic energy and total momentum.
fn turn(w: &mut Ring, i: usize, radians: f64) {
    let j = (i + 1) % 16;
    let u = 0.5 * (w.0[i].a - w.0[j].a);
    let v = 0.5 * (w.0[i].b - w.0[j].b);
    let (sn, cs) = radians.sin_cos();
    let da = (cs - 1.) * u - sn * v;
    let db = (cs - 1.) * v + sn * u;
    w.0[i].a += da;
    w.0[i].b += db;
    w.0[j].a -= da;
    w.0[j].b -= db;
}
struct Target {
    old: usize,
    new: usize,
    quiet: usize,
    end: usize,
    initial: i8,
    expect: i8,
}
fn fixed(s: &mut String, tag: &str, mut w: Ring, base: Ring, t: Target, off: usize) {
    let m = Motion::new(SPEED, RATE).unwrap();
    let gap_start = (t.quiet - GAP) * (RATE / READ);
    let end = t.end * (RATE / READ);
    let change = w.difference(&base);
    let delta = w.energy() - base.energy();
    assert!(delta.abs() < 1e-10);
    let mut v = w;
    v.reverse();
    let old = interval(&m, &mut v, t.old, t.initial, RATE);
    let mut b = Balance::new(&w);
    let mut lost = None;
    let mut cost = 0.;
    let mut floor = f64::INFINITY;
    let mut new = f64::INFINITY;
    let mut other = f64::INFINITY;
    let origin = stock(&w, t.new);
    assert!(gap_start >= off);
    for k in 1..=end {
        if k <= off {
            cost += m
                .measure(
                    &mut w,
                    Some(Relief {
                        at: t.old,
                        fraction: 1.,
                    }),
                )
                .labour;
        } else if (gap_start + 1..=gap_start + RATE / 2).contains(&k) {
            floor = floor.min(gap(&m, &mut w, 1));
        } else {
            m.step(&mut w);
        }
        if w.bend(t.old).shape().is_none() {
            lost.get_or_insert(k);
        }
        if k + RATE >= end {
            new = new.min(margin(&w, t.new, t.expect));
            other = other.min(margin(&w, t.new, -t.expect));
        }
        b.check(&w, cost);
    }
    writeln!(s,"{tag},{off},{change:.6e},{delta:.6e},{old:.12},{},{floor:.12},{new:.12},{other:.12},{},{cost:.12},{:.12},{:.6e}",date(lost),w.bend(t.old).shape().is_none(),stock(&w,t.new)-origin,b.worst).unwrap();
}
fn warm(s: &mut String, seed: u64) {
    let x = first(seed, SPEED, RATE).unwrap();
    let p = trace(x, SPEED, RATE, AFTER).pair.unwrap();
    let dest = p.meet[1].unwrap();
    let old = x.first.i;
    let partner = x.state.partner(old).unwrap();
    for (copy, w) in [x.state, partner].into_iter().enumerate() {
        let target = || Target {
            old,
            new: dest.i,
            quiet: p.quiet.unwrap(),
            end: dest.t,
            initial: if copy == 0 {
                x.first.side
            } else {
                -x.first.side
            },
            expect: if copy == 0 { dest.a } else { dest.b },
        };
        for off in [0, RATE / 4] {
            fixed(s, &format!("{seed},{copy},-1,0"), w, w, target(), off);
        }
        for i in 0..16 {
            if [old, dest.i]
                .iter()
                .any(|&c| distance::<16>(i, c) < 2 || distance::<16>((i + 1) % 16, c) < 2)
            {
                continue;
            }
            for x in [1. / 65536., 1. / 1024., 1. / 64., 1. / 4.] {
                for r in [-x, x] {
                    let mut q = w;
                    turn(&mut q, i, r);
                    fixed(s, &format!("{seed},{copy},{i},{r}"), q, w, target(), 0);
                }
            }
        }
    }
}
fn main() {
    let run = Run::start();
    let mut changes = String::from(
        "seed,temp,copy,offset,z,exists,alt,cost,old_min,bound,same,flipped,absent,error\n",
    );
    local(&mut changes, 8192, 0.);
    for temp in [1. / 65536., 1. / 4096., 1. / 256., 1. / 16., 1. / 4., 1.] {
        for seed in 8192..if run.small { 8194 } else { 8704 } {
            local(&mut changes, seed, temp);
        }
    }
    run.write("writing", &changes);
    let mut nearby=String::from("seed,copy,bond,angle,off,change,delta,old_min,lost,bound,expected,opposite,absent,cost,gain,error\n");
    for seed in [14, 91, 322, 336, 1526, 1624] {
        if !run.small || seed == 1624 {
            warm(&mut nearby, seed);
        }
    }
    run.write("nearby", &nearby);
}
