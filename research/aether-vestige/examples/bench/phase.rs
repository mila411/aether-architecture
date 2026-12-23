use super::*;
use aether_vestige::{
    launch::Launch,
    reader::{self, Reading},
    shutter::{Delay, Shutter},
};
use std::f64::consts::PI;

struct Cut {
    start: f64,
    incoming: f64,
    sent: f64,
    remaining: f64,
    error: f64,
    samples: Vec<Meeting>,
}

/// Exact prefix reduction for a single exceptional preparation. Every
/// incoming path is outside its own future cone for the first 98 slots.
/// The auxiliary ring computes the intact *upstream* field. No stored path
/// is an input. Account for flux at the boundary of the exceptional site.
fn prefix(m: Material, remote: Launch, local: Launch) -> Cut {
    let law = m.law;
    let mut free = World::dark(
        Bonds {
            width: WIDTH,
            depth: 1,
            wiring: Wiring::Ring,
        },
        m,
    );
    remote.at(&mut free, 0);
    let (mut a, initial) = local.fields();
    let mut r = Cut {
        start: law.energy(a) + initial.energy(),
        incoming: 0.,
        sent: 0.,
        remaining: 0.,
        error: 0.,
        samples: vec![],
    };
    let mut paid = 0.;
    for t in 0..VIEW {
        let light = if t == 0 { initial } else { free.rays()[0] };
        free.drift();
        let h = m.meet(a, light);
        a = h.after;
        if t > 0 {
            r.incoming += light.energy();
        }
        r.sent += h.out.energy();
        paid += h.paid;
        r.remaining = law.energy(a);
        r.error = r
            .error
            .max((r.start + r.incoming - r.sent - paid - r.remaining).abs());
        r.samples.push(h);
    }
    assert!(r.error < 1e-12);
    r
}

pub fn phase(table: &str) {
    match table {
        "match" => return challenge(),
        "readers" => return readers(),
        "phase" => {}
        _ => unreachable!(),
    }
    let m = mat(1. / 16.);
    println!("scope,energy,angle,sign,q,p,first,stop,residue,peak,return_at,turn,first_pay,count,paid,aperture_in,sent,final,error");
    for energy in [4., 4.5] {
        for tick in -16..=16 {
            let q = PI * f64::from(tick) / 32.;
            let p = -(energy - (0.5 * q).sin().powi(2)).sqrt();
            let seed = Launch::Motion(Rotor { q, p });
            for (scope, donor) in [("column", seed), ("one", Launch::twist())] {
                for (sign, local) in [(1, seed), (-1, seed.reflected())] {
                    let z = prefix(m, donor, local);
                    let h = &z.samples;
                    if tick == 0 && energy == 4. && scope == "column" {
                        let light = Launch::pair().reflected();
                        let k = prefix(m, light, if sign > 0 { light } else { light.reflected() });
                        assert_eq!(h[0].out, k.samples[0].out);
                        assert_eq!(h[0].after, k.samples[0].after);
                        assert_eq!(h[1..], k.samples[1..]);
                    }
                    let stop = episodes(m.law, h).first().and_then(|r| r.end);
                    let begin = h
                        .iter()
                        .enumerate()
                        .skip(1)
                        .find(|(_, c)| c.rays != Light::DARK)
                        .map(|(t, _)| t);
                    println!("{scope},{energy},{tick},{sign},{q},{p},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        turn(m.law,&h[..WIDTH],0),index(stop),m.law.energy(h[23].after),peak(m.law,&h[WIDTH..]),index(begin),turn(m.law,h,WIDTH),ready(h,WIDTH),h[WIDTH..].iter().filter(|c|c.paid>0.).count(),total(h),z.incoming,z.sent,z.remaining,z.error);
                }
            }
        }
    }
}

fn readers() {
    println!("scope,delta,sign,rate,turn,stop,renewal,early,receipts,correct,wrong,abstained,accept,work,code_1,code_2,first_pay,error");
    let m = mat(1. / 64.);
    for delta in -30..=30 {
        let p = -2. + f64::from(delta) / 1000.;
        let seed = Launch::Motion(Rotor { p, ..start() });
        for (scope, donor, local) in [
            ("all", seed, seed),
            ("one", Launch::twist(), seed),
            ("others", seed, Launch::twist()),
        ] {
            for (sign, launch) in [(1, local), (-1, local.reflected())] {
                let z = prefix(m, donor, launch);
                let h = &z.samples;
                let target = if sign == 1 {
                    Reading::Aligned
                } else {
                    Reading::Reversed
                };
                let early = h[..WIDTH]
                    .iter()
                    .filter_map(|v| v.flash())
                    .filter(|&c| reader::read(reader::units(c)).settle())
                    .count();
                let mut correct = 0;
                let mut wrong = 0;
                let mut abstain = 0;
                let mut accepted = 0;
                let mut codes = vec![];
                for c in h[WIDTH..].iter().filter_map(|v| v.flash()) {
                    let code = reader::units(c);
                    let answer = reader::read(code);
                    if answer == Reading::Abstain {
                        abstain += 1;
                    } else if answer == target {
                        correct += 1;
                    } else {
                        wrong += 1;
                    }
                    accepted += usize::from(answer.settle());
                    codes.push(code);
                }
                let stop = episodes(m.law, h).first().and_then(|r| r.end);
                println!("{scope},{delta},{sign},{p},{},{},{},{early},{},{correct},{wrong},{abstain},{accepted},{},{},{},{},{}",
                    turn(m.law,&h[..WIDTH],0),index(stop),turn(m.law,h,WIDTH),codes.len(),total(&h[WIDTH..]),
                    codes.first().unwrap_or(&0),codes.get(1).unwrap_or(&0),ready(h,WIDTH),z.error);
            }
        }
    }
}

fn feedback(delay: Delay, p: f64, wire: Wiring, depth: usize) -> Vec<Meeting> {
    let m = mat(1. / 64.);
    let mut w = World::uniform(
        Bonds {
            depth,
            width: WIDTH,
            wiring: wire,
        },
        m,
        Rotor { p, ..start() },
    );
    let mut abs = Shutter::new(
        (0..w.motion().len()).map(|i| i == 0).collect(),
        delay,
        1. / 64.,
    );
    let mut seq = vec![];
    for _ in 0..VIEW {
        abs.step(&mut w, |i, h, _| {
            if i == 0 {
                seq.push(h)
            }
        });
    }
    seq
}

/// Fit a different launch for a *single* 44th-slot receipt. Calibration
/// uses the reduced ring. Check the proposed match on the entire stack.
fn challenge() {
    println!("delay,case,route,p,t,port,paid,code_4096,code_1048576,difference,turn");
    for (lag, d) in [(0, Delay::Now), (1, Delay::One)] {
        let target = feedback(d, -2., Wiring::Ring, DEPTH);
        let value = target[44].paid;
        let delta = |p| {
            prefix(
                mat(1. / 64.),
                Launch::Motion(Rotor { p, ..start() }),
                Launch::Motion(Rotor { p, ..start() }),
            )
            .samples[44]
                .paid
                - value
        };
        let (mut a, mut b) = (-2.001, -1.999);
        assert!(delta(a) * delta(b) < 0.);
        for _ in 0..55 {
            let mid = (a + b) * 0.5;
            if mid == a || mid == b {
                break;
            }
            if delta(mid) * delta(a) > 0. {
                a = mid;
            } else {
                b = mid;
            }
        }
        let p = if delta(a).abs() < delta(b).abs() {
            a
        } else {
            b
        };
        for (case, wire, rate) in [
            ("reference", Wiring::Ring, -2.),
            ("fixed", Wiring::Advance, -2.),
            ("fitted", Wiring::Advance, p),
        ] {
            let h = feedback(d, rate, wire, DEPTH);
            assert_eq!(h[44].crest, -1);
            for t in [2, 39, 44] {
                let c = h[t];
                let code = |x: f64| i64::from(c.crest) * (x * c.paid).round() as i64;
                println!(
                    "{lag},{case},{},{rate},{t},{},{},{},{},{},{}",
                    route(wire),
                    c.crest,
                    c.paid,
                    code(4096.),
                    code(1048576.),
                    c.paid - target[t].paid,
                    turn(mat(1. / 64.).law, &h, WIDTH)
                );
            }
        }
    }
}
