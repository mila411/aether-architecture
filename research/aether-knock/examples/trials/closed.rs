use super::n;
use aether_knock::{
    closed::observe,
    medium::{Law, Rotor},
};
use std::f64::consts::FRAC_PI_2;

fn header() {
    println!("mode,length,x,exposure,sub,energy,previous_end,source_on,source_turn,source_end,paid,onset,first_return,site,ties,entry,turn,end,orientation,others,ended,removed,heard,code,flight,remaining,dump,error,fork_error");
}
fn row(mode: &str, k: usize, x: f64, l: Law) {
    let sign = if mode == "reverse" { -1. } else { 1. };
    let m = if mode == "blank" {
        Rotor::default()
    } else {
        Rotor {
            q: FRAC_PI_2 * sign,
            p: -x * sign,
        }
    };
    let s = observe(
        k,
        l,
        m,
        mode == "cut",
        if mode == "long" { 256 } else { 128 },
        |_, _, _, _| {},
    );
    let w = s.witness;
    println!("{mode},{k},{x},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",l.exposure,l.subdivisions,s.start,n(s.first_end),n(s.origin.entry),n(s.origin.complete),n(s.origin.finish),n(s.first_paid),n(s.first_above),n(s.first_return),n(s.other),s.ties,n(w.entry),n(w.complete),n(w.finish),w.direction,s.other_count,s.other_ended,s.removed,n(s.other_heard),n(s.coded),s.flight,s.end,s.dump,s.error,s.residual);
}
pub fn closed() {
    header();
    for k in [24, 25] {
        for exposure in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
            let l = Law {
                exposure,
                ..Law::default()
            };
            row("blank", k, 0., l);
            for i in 0..=16 {
                for mode in ["free", "cut", "reverse"] {
                    row(mode, k, f64::from(i) * 0.5, l);
                }
            }
        }
    }
}

use aether_knock::{aperture::ports, closed::Ring, medium::Contact};

fn seed(x: f64) -> Rotor {
    Rotor {
        q: FRAC_PI_2,
        p: -x,
    }
}
fn explore(l: Law, x: f64, mode: &str) {
    let mut r = Ring::new(24, l, seed(x));
    let mut cost = 0.;
    for t in 0..128 {
        let mut mid = Contact::default();
        let (s, _) = r.step(false, |i, c| {
            if i == 12 {
                mid = c;
            }
        });
        match mode {
            "early" if t >= 10 => cost += r.discard_offer(),
            "late" if t < 10 => cost += r.discard_offer(),
            "reset" if t == 10 => cost += r.forget_origin(),
            "erase" if t == 22 => cost += r.remove(12),
            _ => {}
        }
        let m = r.origin();
        let q = r.rest()[11];
        println!(
            "{x},{mode},{t},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            m.q,
            m.p,
            l.energy(m),
            s.got.a,
            s.got.b,
            s.sent.a,
            s.sent.b,
            q.q,
            q.p,
            l.energy(q),
            mid.rays.a,
            mid.rays.b,
            mid.out.a,
            mid.out.b,
            mid.deposit(),
            r.flying(),
            r.energy(),
            cost,
            r.energy() + cost - l.energy(seed(x))
        );
    }
}
pub fn loop_path() {
    println!("x,mode,t,q,p,source,in_a,in_b,out_a,out_b,u,v,other,ray_a,ray_b,back_a,back_b,deposit,flight,total,removed,error");
    let l = Law {
        exposure: 0.125,
        ..Law::default()
    };
    for mode in ["free", "early", "late", "reset", "erase"] {
        explore(l, 2., mode);
    }
    explore(Law::default(), 4., "free");
}
pub fn repeat() {
    header();
    for (k, x, exposure) in [(24, 2., 0.125), (24, 4., 1. / 32.), (25, 3., 1. / 32.)] {
        for subdivisions in [1, 2, 4, 8, 16, 32] {
            let l = Law {
                exposure,
                subdivisions,
                ..Law::default()
            };
            for y in [x * 0.99, x, x * 1.01] {
                for mode in ["long", "free", "reverse"] {
                    row(mode, k, y, l);
                }
            }
        }
    }
}

pub fn intercept() {
    println!(
        "x,at,prior,after,flux,incoming,outgoing,delta,arrival,coded,full,cut,source,other,error"
    );
    for (x, exposure) in [(2., 0.125), (4., 1. / 32.)] {
        let l = Law {
            exposure,
            ..Law::default()
        };
        let mut main = Ring::new(24, l, seed(x));
        for t in 0..60 {
            let mut c = Contact::default();
            main.step(false, |i, d| {
                if i == 12 {
                    c = d;
                }
            });
            let (mut a, mut b) = (main.clone(), main.clone());
            let pulled = b.take_departure(12);
            let mut arrival = None;
            let mut code = None;
            let mut got = [0.; 4];
            let mut error = 0_f64;
            for u in t + 1..=t + 32 {
                let (first, _) = a.step(false, |_, _| {});
                let (second, _) = b.step(false, |_, _| {});
                if first.got != second.got {
                    arrival.get_or_insert(u);
                }
                if ports(first.got) != ports(second.got) {
                    code.get_or_insert(u);
                }
                if u == t + 12 {
                    got = [
                        first.got.a,
                        second.got.a,
                        l.energy(a.origin()),
                        l.energy(a.rest()[11]),
                    ];
                }
                error = error.max((b.energy() + pulled - l.energy(seed(x))).abs());
            }
            println!(
                "{x},{t},{},{},{pulled},{},{},{},{},{},{},{},{},{},{error}",
                l.energy(c.before),
                l.energy(c.after),
                c.rays.a,
                c.out.a,
                c.out.a - c.rays.a,
                n(arrival),
                n(code),
                got[0],
                got[1],
                got[2],
                got[3]
            );
        }
    }
}

/// Retain all sites of the free example for a spatial view. Each row
/// describes one contact, before streaming the two departures one bond.
pub fn surface() {
    let l = Law {
        exposure: 0.125,
        ..Law::default()
    };
    let mut ring = Ring::new(24, l, seed(2.));
    println!("t,site,q,p,energy,in_a,in_b,out_a,out_b,deposit");
    for t in 0..128 {
        let mut batch = [Contact::default(); 24];
        ring.step(false, |i, c| batch[i] = c);
        for (i, c) in batch.into_iter().enumerate() {
            println!(
                "{t},{i},{},{},{},{},{},{},{},{}",
                c.after.q,
                c.after.p,
                l.energy(c.after),
                c.rays.a,
                c.rays.b,
                c.out.a,
                c.out.b,
                c.deposit()
            );
        }
    }
}
