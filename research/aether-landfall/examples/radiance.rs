//! Comparisons under the activity-weighted law. Literal quartets here
//! provide a small independent check on the faster sampler.
use super::{close, flag, load::bath, mixing::prepare};
use aether_landfall::{
    energy,
    optics::{QUESTION, START},
    Draw, Radiance, NORMAL,
};

fn rate(x: [f64; 4]) -> f64 {
    x.into_iter().product::<f64>().powi(2)
}
fn total(v: &[f64]) -> f64 {
    let mut w = 0.;
    for i in 0..v.len() {
        for j in i + 1..v.len() {
            for k in j + 1..v.len() {
                for l in k + 1..v.len() {
                    w += rate([v[i], v[j], v[k], v[l]]);
                }
            }
        }
    }
    w
}
fn binomial(n: usize) -> usize {
    n * (n - 1) * (n - 2) * (n - 3) / 24
}

pub fn chances() {
    println!("initial,step,moving,favourable,weight,rate,probability,cumulative,active_uniform,fixed_uniform,acts,turns");
    for case in ["full", "sixteen"] {
        let mut rays = prepare(case, false).light().to_vec();
        rays.push(QUESTION);
        let n = rays.len();
        let (mut dynamic, mut active, mut fixed) = (1., 1., 1.);
        for (i, choices) in [720, 175, 16, 1].into_iter().enumerate() {
            let count = rays.len();
            let x = if i == 3 { START } else { [-0.5, 0.5, 0.5, 0.5] };
            let weight = rate(x);
            let all = total(&rays);
            let probability = weight * f64::from(choices) / all;
            dynamic *= probability;
            active *= f64::from(choices) / binomial(count) as f64;
            fixed *= f64::from(choices) / binomial(n) as f64;
            for a in x {
                let j = rays.iter().position(|&v| v == a).unwrap();
                rays.remove(j);
            }
            let e = NORMAL.meet(x);
            rays.extend(e.light().into_iter().filter(|&v| v != 0.));
            println!("{n},{},{count},{choices},{weight:.17e},{all:.17e},{probability:.17e},{dynamic:.17e},{active:.17e},{fixed:.17e},{},{}",i+1,e.acts(),e.bodies());
        }
    }
}

pub fn faint() {
    println!("extra,energy,speed,acts,first_probability,second_probability,paid_prefix");
    for epsilon in [
        -0.1, -0.04, -0.01, -0.001, -1e-6, 0., 1e-6, 0.001, 0.01, 0.03, 0.038, 0.039, 0.04, 0.1,
    ] {
        let x = [0.4, 0.4, 0.4, 1.];
        let first = NORMAL.meet(x);
        assert_eq!(first.acts(), 0);
        let mut before = x.to_vec();
        before.extend([0.4, epsilon]);
        let p = 4. * rate(x) / total(&before);
        let mut after = first.light().to_vec();
        after.extend([0.4, epsilon]);
        let y = [epsilon, after[0], after[1], after[2]];
        let q = rate(y) / total(&after);
        let last = NORMAL.meet(y);
        let paid = if last.acts() == 1 { p * q } else { 0. };
        println!(
            "{epsilon},{:.17e},{:.17},{},{p:.17e},{q:.17e},{paid:.17e}",
            energy(&before),
            last.0[0].speed,
            last.acts()
        );
    }
}

#[derive(Default)]
struct Results {
    stops: usize,
    exact: usize,
    pos: usize,
    neg: usize,
    body: usize,
    repeats: usize,
    empty: usize,
    lost: usize,
    events: usize,
    earlier: usize,
    work: f64,
}

fn sample(case: &str, v: &[f64], q: f64, pause: usize) {
    let mut stats = Results::default();
    let seed_count = 256;
    for seed in 0..seed_count {
        let mut space = Radiance::new(v.to_vec());
        // An equal preparation with different history where available.
        let mut control = if case == "full" {
            prepare(case, true).light().to_vec()
        } else {
            v.to_vec()
        };
        control.extend([0.; 11]);
        control.reverse();
        let mut copy = Radiance::new(control);
        let (mut dice, mut other) = (Draw::new(seed), Draw::new(seed));
        assert_eq!(space, copy);
        let mut acts = 0;
        let mut work = 0.;
        let mut vanished = 0;
        for (before, len) in [(true, pause), (false, 256)] {
            if !before {
                space.admit(q);
                copy.admit(q);
            }
            for _ in 0..len {
                let n = space.light().len();
                let event = space.stir(NORMAL, &mut dice).unwrap();
                copy.admit(0.);
                assert_eq!(event, copy.stir(NORMAL, &mut other).unwrap());
                assert_eq!(space, copy);
                let Some((input, e)) = event else {
                    if !before {
                        stats.stops += 1;
                    }
                    break;
                };
                vanished += n - space.light().len();
                work += e.work();
                stats.events += 1;
                if before {
                    stats.earlier += e.acts();
                    continue;
                }
                if input == START {
                    stats.exact += 1;
                }
                stats.body += e.bodies();
                acts += e.acts();
                for s in e.strokes() {
                    stats.pos += flag(s == 1);
                    stats.neg += flag(s == -1);
                }
            }
        }
        stats.empty += flag(acts == 0);
        stats.repeats += flag(acts > 1);
        stats.lost += vanished;
        stats.work += work;
        close(energy(v) + q * q, work + energy(space.light()));
    }
    let s = stats;
    println!(
        "{case},{},{pause},{q},{seed_count},{:.17},{},{},{},{},{},{},{},{},{},{},{:.17}",
        v.iter().filter(|&&v| v != 0.).count(),
        energy(v),
        s.events,
        s.earlier,
        s.pos,
        s.neg,
        s.repeats,
        s.empty,
        s.body,
        s.exact,
        s.lost,
        s.stops,
        s.work
    );
}

pub fn drift() {
    println!("case,moving,pause,probe,seeds,energy_before,meetings,prior_acts,positive,negative,repeats,silent,turns,exact,vanished,stalled,total_work");
    for pause in [0, 16, 128] {
        for n in [4, 7, 8] {
            let old = bath(n, 0.4, if n == 7 { 0.001 } else { 0. });
            let case = match n {
                4 => "four",
                7 => "seven",
                _ => "eight",
            };
            for q in [1., -1.] {
                sample(case, &old, q, pause);
            }
        }
        for (name, extra) in [
            ("vacant", 0.),
            ("faint", 1e-3),
            ("dim", 0.01),
            ("weak", 0.1),
        ] {
            let mut old = bath(4, 0.4, 0.);
            old.push(extra);
            sample(name, &old, 1., pause);
        }
        for case in ["full", "sixteen", "voids"] {
            sample(case, prepare(case, false).light(), QUESTION, pause);
        }
    }
}
