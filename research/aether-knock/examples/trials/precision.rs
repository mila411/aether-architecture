//! Recompute the optical mixing and transport with an absolute sine at
//! full exposure. Keep coast() fixed to isolate that single issue.
use super::{flag, n};
use aether_knock::{
    medium::{Law, Light, Rotor},
    record::Sample,
    twins::*,
};
fn replay(l: Law, s: Setting, x: f64, alternate: bool, slots: usize) -> (Vec<Sample>, Vec<f64>) {
    let mut energies = vec![];
    assert_eq!(l.exposure, 1.);
    let mut q = [Rotor::default(); BONDS];
    let mut incoming = [Light::DARK; BONDS];
    let start = BONDS - s.site + 1;
    let mut record = Vec::new();
    let pulses = s.beams();
    for t in 0..start + slots {
        if t == start {
            incoming.fill(Light::DARK);
        }
        let offer = Light::new(
            if t == BONDS - 2 * s.site {
                pulses.a
            } else if t == start {
                x
            } else {
                0.
            },
            if t == 0 { pulses.b } else { 0. },
        );
        incoming[1].a = offer.a;
        incoming[BONDS - 1].b = offer.b;
        let mut next = [Light::DARK; BONDS];
        for j in 1..BONDS {
            let (a, b) = (incoming[j].a, incoming[j].b);
            let m = q[j];
            let c = m.q.cos();
            let v = if alternate {
                m.q.sin().abs()
            } else {
                ((1. - c) * (1. + c)).sqrt()
            };
            let z = l.overlap * (a * b);
            let k = (1. - z * z) / (1. + z * z);
            let h = 2. * z / (1. + z * z);
            let (cos, sin) = (c * k - v * h, v * k + c * h);
            let u = (a + b) / 2.;
            let jump = (cos - 1.) * u - sin * m.p;
            q[j] = l.coast(Rotor {
                q: m.q,
                p: sin * u + cos * m.p,
            });
            next[(j + 1) % BONDS].a = a + jump;
            next[j - 1].b = b + jump;
        }
        if t >= start {
            energies.push(l.energy(q[s.site]));
            record.push(Sample {
                sent: offer,
                got: next[0].flip(),
            });
        }
        incoming = next;
    }
    (record, energies)
}
pub fn precision() {
    println!("sub,fit,direct,probe,before,echo_a,echo_b,delta,raw,gain,against_a,against_b");
    for sub in [1, 2, 4, 8, 16, 32, 64, 128] {
        let l = Law {
            subdivisions: sub,
            ..material()
        };
        for fit in [false, true] {
            let m = if fit { l } else { material() };
            let sets = aligned(m);
            let x = matched_probe(m, sets[1]);
            let orig = sets.map(|s| listen(prepare(l, s, true).line, x, 6));
            for direct in [false, true] {
                let [a, b] = sets.map(|s| replay(l, s, x, direct, 6).0);
                let difference = |a: &[Sample], b: &[Sample], end: usize| {
                    a.iter()
                        .zip(b)
                        .take(end)
                        .flat_map(|(a, b)| [a.got.a - b.got.a, a.got.b - b.got.b])
                        .map(f64::abs)
                        .fold(0., f64::max)
                };
                println!(
                    "{sub},{},{},{x},{},{},{},{},{},{},{},{}",
                    flag(fit),
                    flag(direct),
                    difference(&a, &b, 2),
                    a[2].got.a,
                    b[2].got.a,
                    difference(&a, &b, 3),
                    n(changed(&a, &b, None)),
                    n(changed(&a, &b, Some(GAIN))),
                    difference(&orig[0], &a, 3),
                    difference(&orig[1], &b, 3)
                );
            }
        }
    }
}
pub fn flight() {
    println!("world,mode,age,t,initial,flight,paid,prior_out,probe,got_a,got_b,bin_a,bin_b,work,remaining,error");
    let law = material();
    let s = aligned(law);
    let x = matched_probe(law, s[1]);
    for (w, h) in s.into_iter().enumerate() {
        let site = h.site - 1;
        let age = 1 + 2 * w;
        let pulses = h.beams();
        let mut line = aether_knock::medium::Line::new(BONDS, law);
        let mut prior_out = 0.;
        for t in 0..BONDS - site - 1 + age {
            let a = if t == BONDS - 2 * site { pulses.a } else { 0. };
            prior_out += line
                .step(Light::new(a, if t == 0 { pulses.b } else { 0. }))
                .energy();
        }
        let initial = law.energy(line.motion()[site - 1]);
        let flight = line.flying();
        for (kind, beam) in [("ask", x), ("dark", 0.), ("reverse", -x)] {
            let mut test = line.clone();
            let mut light = 0.;
            for t in 0..6 {
                let mut deposit = 0.;
                let sent = Light::new(if t == 0 { beam } else { 0. }, 0.);
                let got = test.observe(sent, false, |i, c| {
                    if i == 1 {
                        deposit = c.deposit()
                    }
                });
                let mark = (Sample { sent, got }).read(GAIN).unwrap().0;
                light += got.energy();
                println!("{w},{kind},{age},{t},{initial},{flight},{},{prior_out},{},{},{},{},{},{deposit},{},{}",pulses.energy(),sent.a,got.a,got.b,mark[2],mark[3],test.energy(),prior_out+test.energy()+light-pulses.energy()-0.5*beam*beam);
            }
        }
    }
}

pub fn interval() {
    // The standby's actual 42 active slots in processes.csv. The interval
    // is a retrospective comparison on this fixed replacement schedule.
    println!("sub,fit,direct,first,answer,first_below,overlap,final_e,other_e");
    for sub in [1, 2, 4, 8, 16, 32, 64, 128] {
        let l = Law {
            subdivisions: sub,
            ..material()
        };
        for fit in [false, true] {
            let m = if fit { l } else { material() };
            let sets = aligned(m);
            let x = matched_probe(m, sets[1]);
            for direct in [false, true] {
                let [(a, h), (b, k)] = sets.map(|s| replay(l, s, x, direct, 96));
                println!(
                    "{sub},{},{},{},{},{},{},{},{}",
                    flag(fit),
                    flag(direct),
                    n(a.iter().position(|s| s.read(GAIN).unwrap().returned())),
                    n(changed(&a, &b, Some(GAIN))),
                    n(h.iter().position(|e| *e <= 1.)),
                    h[19..61].iter().filter(|e| **e > 1.).count(),
                    h[95],
                    k[95]
                );
            }
        }
    }
}
