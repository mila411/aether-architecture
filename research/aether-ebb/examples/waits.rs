use super::date;
use aether_ebb::{preparation::fork, Account, Field, Join, Meter, Pulse, Stroke};

fn listen(u: Field, m: Meter) -> (Vec<Pulse>, Account) {
    let mut p = vec![];
    let a = m
        .run(u, |e| {
            p.push(e);
            Ok(())
        })
        .unwrap();
    (p, a)
}
fn at(p: &[Pulse], kind: Stroke) -> String {
    date(p.iter().find(|e| e.stroke == kind).map(|e| e.at))
}
fn last(p: &[Pulse], kind: Stroke) -> String {
    date(p.iter().rev().find(|e| e.stroke == kind).map(|e| e.at))
}

pub fn forks() {
    println!("sign,exponent,requested,realised,energy,focus,absolute_speed,merger,gap_before,gap_after,remaining,held_work,ticks,first_tick,last_tick,work,first_work");
    let mut cases = vec![(0, 0)];
    for sign in [-1, 1] {
        for k in 0..=55 {
            cases.push((sign, k));
        }
    }
    for (sign, k) in cases {
        let d = sign as f64 * 2f64.powi(-k);
        let u = fork(d).unwrap();
        let init = u.energy();
        let f = u.flight().unwrap();
        let t = f.duration().unwrap();
        let pair = f.next().unwrap().unwrap();
        let a = pair.parts();
        let actual = (a[0].width - a[1].width) * 0.5;
        let speed = ((a[0].finish + a[1].start) / 2.).abs();
        let wait = pair.flight().unwrap();
        let join = wait.duration();
        let before = join.map(|s| wait.fluxes()[0].gap(s));
        let after = wait.next().unwrap();
        let (gap, motion) = if let Some(v) = after {
            (
                Some(v.flight().unwrap().fluxes()[0].jump()),
                Some(v.energy()),
            )
        } else {
            (None, None)
        };
        let held = 0.5 * (wait.capacity(0) + wait.capacity(1));
        let (p, b) = listen(u, Meter::default());
        println!(
            "{sign},{k},{d},{actual},{init},{t},{speed},{},{},{},{},{held},{},{},{},{},{}",
            date(join.map(|s| t + s)),
            date(before),
            date(gap),
            date(motion),
            b.ticks,
            at(&p, Stroke::Tick),
            last(&p, Stroke::Tick),
            b.work,
            at(&p, Stroke::Work)
        );
    }
}

pub fn price() {
    println!("bias,join,share,ticks,last_tick,work,first_work,clock_left,work_left,spilled,loss");
    for d in [0., 0.25, 0.5] {
        for (name, join) in [("pool", Join::Pool), ("spill", Join::Spill)] {
            for k in 0..=256 {
                let share = k as f64 / 256.;
                let (p, b) = listen(
                    fork(d).unwrap(),
                    Meter {
                        clock_share: share,
                        join,
                        ..Meter::default()
                    },
                );
                println!(
                    "{d},{name},{share},{},{},{},{},{},{},{},{}",
                    b.ticks,
                    last(&p, Stroke::Tick),
                    b.work,
                    at(&p, Stroke::Work),
                    b.clock_left,
                    b.work_left,
                    b.spilled,
                    b.dissipated
                );
            }
        }
    }
}

pub fn prefix() {
    println!("price,common_strokes,last_tick,tie_work,late_work,first_work");
    for k in [
        1, 2, 3, 4, 7, 8, 16, 31, 64, 128, 256, 512, 1024, 2048, 4096,
    ] {
        let m = Meter {
            tick: 0.5625 / (k as f64 + 0.25),
            ..Meter::default()
        };
        let (p, a) = listen(fork(0.).unwrap(), m);
        let (q, b) = listen(fork(2f64.powi(-30)).unwrap(), m);
        let common = p.iter().zip(&q).take_while(|(x, y)| x == y).count();
        println!(
            "{},{common},{},{},{},{}",
            m.tick,
            last(&p, Stroke::Tick),
            a.work,
            b.work,
            at(&q, Stroke::Work)
        );
    }
}

fn triangle(a: f64) -> Field {
    Field::through(6., &[-a, a]).unwrap()
}
fn bare(u: Field) -> (Vec<Pulse>, Account) {
    listen(
        u,
        Meter {
            clock_share: 0.,
            work: 1.,
            ..Meter::default()
        },
    )
}
pub fn critical() {
    println!("sign,exponent,amplitude,focus,capacity,paid,first,unused");
    for sign in [-1, 0, 1] {
        for k in 2..=55 {
            let a = 1. + sign as f64 * 2f64.powi(-k);
            let u = triangle(a);
            let t = u.flight().unwrap().duration().unwrap();
            let (p, b) = bare(u);
            println!(
                "{sign},{k},{a},{t},{},{},{},{}",
                b.dissipated,
                b.work,
                at(&p, Stroke::Work),
                b.work_left
            );
            if sign == 0 {
                break;
            }
        }
    }
}

pub fn questions() {
    println!("past,probe,old_energy,alone,cross,source,total,paid,first,unused");
    for x in [-1.125, -1., -0.875, 0., 0.875, 1., 1.125] {
        for y in [-1.125, -0.25, -0.125, 0., 0.125, 0.25, 1.125] {
            let initial = triangle(x).energy();
            let alone = triangle(y).energy();
            let u = triangle(x + y);
            let total = u.energy();
            let source = total - initial;
            let (p, b) = bare(u);
            println!(
                "{x},{y},{initial},{alone},{},{source},{total},{},{},{}",
                source - alone,
                b.work,
                at(&p, Stroke::Work),
                b.work_left
            );
        }
    }
}

pub fn contact() {
    println!("exponent,step,price,merge,pre_gap,post_surplus,due,paid");
    for k in 1..=51 {
        let d = 2f64.powi(-k);
        let join = 3. / d - 0.5;
        for step in -1..=1 {
            let price = 2.25 + step as f64 * 2f64.powi(-51);
            let (p, b) = listen(
                fork(d).unwrap(),
                Meter {
                    clock_share: 0.,
                    work: price,
                    ..Meter::default()
                },
            );
            let gap = (price - 2.25) + 0.25 * d * d;
            let surplus = (2.25 - price) + 0.75 * d * d;
            println!(
                "{k},{step},{price},{join},{gap:.15e},{surplus:.15e},{},{}",
                at(&p, Stroke::Work),
                b.work
            );
        }
    }
}
