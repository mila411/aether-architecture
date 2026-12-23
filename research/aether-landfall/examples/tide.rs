//! Search for the return of *all* moving light. Reverse steps propose a
//! route on a small integer mesh. The forward material is unchanged.
use super::{close, flag};
use aether_landfall::{energy, Draw, Radiance, NORMAL};
use std::collections::{BTreeMap, VecDeque};

const STILL: [f64; 3] = [1.; 3];
const PULSE: [f64; 5] = [-1.5, 0.25, 0.25, 0.5, 0.75];
const ALTERNATE: [f64; 3] = [-2., 0.5, 1.];
const INPUT: [f64; 4] = [1., 0.25, -1., -0.25];

fn sort(v: &mut [f64]) {
    v.sort_unstable_by(f64::total_cmp);
}

// Reverse the exit of one meeting. Units of 1/16. Dropped zeros may
// have to be restored as exits. They can never be *inputs* in this gas.
fn restore(exit: [i16; 4], mut visit: impl FnMut([i16; 4], i16)) {
    // For residue r the old crest speed k satisfies k² = r² + 272.
    // An uncharged speed is allowed only at |k| <= 16.
    let mut speeds = vec![(exit, 0)];
    for (i, &r) in exit.iter().enumerate() {
        let square = r * r + 272;
        let k = square.isqrt();
        if k * k == square {
            let size = speeds.len();
            for j in 0..size {
                let (mut y, cost) = speeds[j];
                y[i] = k * r.signum();
                speeds.push((y, cost + 1));
            }
        }
        if r.abs() > 16 {
            speeds.retain(|(y, _)| y[i] != r);
        }
    }
    for (y, cost) in speeds {
        let sum = y.iter().sum::<i16>();
        if sum % 2 != 0 {
            continue;
        }
        let mut q = y.map(|v| sum / 2 - v);
        if q.iter().all(|v| v.abs() <= 32 && *v != 0) {
            q.sort_unstable();
            visit(q, cost);
        }
    }
}

// Enumerate distinct ways to remove one to four nonzero exits from a
// sorted multiset. Remaining entries are the other fronts in flight.
fn exits(
    light: &mut Vec<i16>,
    mut held: [i16; 4],
    k: usize,
    at: usize,
    visit: &mut impl FnMut(&[i16], [i16; 4]),
) {
    if k > 0 && light.len() <= 4 {
        visit(light, held);
    }
    if k == 4 {
        return;
    }
    for i in at..light.len() {
        if i > at && light[i - 1] == light[i] {
            continue;
        }
        held[k] = light.remove(i);
        exits(light, held, k + 1, i, visit);
        light.insert(i, held[k]);
    }
}

type Routes = BTreeMap<Vec<i16>, (usize, Vec<([i16; 4], Vec<i16>)>)>;

fn follow(paths: &Routes, goal: &[i16], prefix: &mut Vec<[f64; 4]>, out: &mut Vec<Vec<[f64; 4]>>) {
    let (_, choices) = &paths[goal];
    if choices.is_empty() {
        assert_eq!(goal, &[16; 3]);
        out.push(prefix.clone());
    } else {
        for (q, next) in choices {
            prefix.push(q.map(|x| x as f64 / 16.));
            follow(paths, next, prefix, out);
            prefix.pop();
        }
    }
}

fn reverse() -> Vec<Vec<[f64; 4]>> {
    let goal = vec![-24, 4, 4, 8, 12, 16, 16, 16];
    let mut todo = VecDeque::from([(vec![16; 3], 0, 0)]);
    let mut paths = Routes::new();
    paths.insert(vec![16; 3], (0, vec![]));
    // The number of fees already restored is fixed by total energy.
    // Keep all shortest continuations for each multiset. At the time
    // we pop the goal the previous level is complete.
    while let Some((state, depth, fees)) = todo.pop_front() {
        if state == goal {
            let mut out = vec![];
            follow(&paths, &goal, &mut Vec::new(), &mut out);
            return out;
        }
        if depth >= 9 {
            continue;
        }
        exits(&mut state.clone(), [0; 4], 0, 0, &mut |other, out| {
            restore(out, |q, extra| {
                if fees + extra > 3 {
                    return;
                }
                let mut before = other.to_vec();
                before.extend(q);
                before.sort_unstable();
                let (d, choices) = paths.entry(before.clone()).or_insert_with(|| {
                    todo.push_back((before, depth + 1, fees + extra));
                    (depth + 1, vec![])
                });
                // Different inverse assignments to equal exits may give
                // the very same incident quartet. Count it once.
                if *d == depth + 1 && !choices.iter().any(|(x, _)| *x == q) {
                    choices.push((q, state.clone()));
                }
            })
        });
    }
    panic!("no powered path within the search box")
}

// Literal ranked subsets. Equal-amplitude choices add their weights.
fn chance(s: &[f64], target: [f64; 4]) -> f64 {
    let (mut hit, mut all) = (0., 0.);
    for i in 0..s.len() {
        for j in i + 1..s.len() {
            for k in j + 1..s.len() {
                for l in k + 1..s.len() {
                    let q = [s[i], s[j], s[k], s[l]];
                    let w = q.iter().product::<f64>().powi(2);
                    all += w;
                    if q == target {
                        hit += w;
                    }
                }
            }
        }
    }
    assert!(hit > 0.);
    hit / all
}

pub fn tide() {
    println!("case,route,step,a,b,c,d,out_a,out_b,out_c,out_d,positive,negative,turns,source,work,remaining,moving,before,conditional,cumulative,home");
    let routes = reverse();
    assert_eq!(routes.len(), 16);
    assert!(routes.iter().all(|r| r.len() == 9));
    let first = [-2., 0.5, 1., 1.];
    let wait = [-0.75, -0.75, -0.25, 0.25];
    let opposite = |q: [f64; 4]| q.map(|x| -x);
    let pair = [first, wait, opposite(first), opposite(wait)];
    for (case, route, start, path) in routes
        .iter()
        .enumerate()
        .map(|(i, r)| ("pulse", i, STILL, r.as_slice()))
        .chain([("pair", 0, ALTERNATE, pair.as_slice())])
    {
        let mut pool = start.to_vec();
        let mut source = 0.;
        let mut paid = 0.;
        let mut weight = 1.;
        let mut bodies = 0;
        for (i, &chosen) in path.iter().enumerate() {
            let add = match case {
                "pair" => &INPUT[i..=i],
                _ if i == 0 => &PULSE[..],
                _ => &[],
            };
            source += energy(add);
            pool.extend(add);
            sort(&mut pool);
            let mut x = chosen;
            sort(&mut x);
            let before = pool.len();
            let p = chance(&pool, x);
            weight *= p;
            for v in x {
                pool.remove(pool.iter().position(|r| *r == v).unwrap());
            }
            let e = NORMAL.meet(x);
            bodies += e.bodies();
            paid += e.work();
            pool.extend(e.light().into_iter().filter(|&v| v != 0.));
            sort(&mut pool);
            let left = energy(&pool);
            assert_eq!(energy(&start) + source, paid + left);
            let pos = e.strokes().iter().filter(|s| **s == 1).count();
            let [a, b, c, d] = x;
            let [u, v, w, z] = e.light();
            println!("{case},{route},{},{a},{b},{c},{d},{u},{v},{w},{z},{pos},{},{},{source},{paid},{left},{},{before},{p:.17e},{weight:.17e},{}",
                i+1, e.acts()-pos, e.bodies(), pool.len(), flag(pool == start));
        }
        assert_eq!(pool, start);
        assert_eq!(source, paid);
        assert_eq!(bodies, if case == "pulse" { 1 } else { 2 });
    }
}

// Equal signs at the same times are a different test from a repeated
// field. For the signs, give the laboratory all first-load deliveries
// per meeting (the service itself receives just one).
const SEEDS: u64 = 1 << 16;
pub fn renewals(after: bool) {
    if after {
        println!("test,seed,step,contact,moving,positive,negative,turns,reported,source,paid,remaining,home");
    } else {
        println!("case,test,seeds,contacts,turns,signs,matching_turns,mirrored,still,home,home_turn,first,first_signs,source");
    }
    for (case, start, steps) in [("pair", ALTERNATE, 4), ("pulse", STILL, 9)] {
        if after && case != "pair" {
            continue;
        }
        let mut mirror = start.map(|x| -x);
        sort(&mut mirror);
        for (test, price, delta) in [
            ("whole", 0., 0.),
            ("loss", 0., 1. / 64.),
            ("absent", 0., 0.25),
            ("fee", 1. / 64., 0.),
        ] {
            let mut later = INPUT;
            later[1] -= delta;
            let mut pulse = PULSE;
            pulse[1] -= delta;
            let source = energy(if case == "pair" {
                &later[..]
            } else {
                &pulse[..]
            });
            let law = NORMAL.with_report(price);
            let (
                mut contacts,
                mut turns,
                mut signs,
                mut complete,
                mut mirrored,
                mut still,
                mut home,
                mut success,
            ) = (0, 0, 0, 0, 0, 0, 0, 0);
            let (mut first, mut first_signs) = (-1, -1);
            for seed in 0..SEEDS {
                let mut draw = Draw::new(seed);
                let mut gas = Radiance::new(start.to_vec());
                let mut receipt = [b'.'; 9];
                let mut paid = 0.;
                let mut bodies = 0;
                let mut got_turns = true;
                for i in 0..steps {
                    let arrival = if case == "pair" {
                        &later[i..=i]
                    } else if i == 0 {
                        &pulse[..]
                    } else {
                        &[]
                    };
                    for &v in arrival {
                        gas.admit(v)
                    }
                    let required = flag(i == 0 || case == "pair" && i == 2);
                    if let Some((_, e)) = gas.stir(law, &mut draw).unwrap() {
                        contacts += 1;
                        bodies += e.bodies();
                        paid += e.work();
                        let positive = e.strokes().iter().filter(|s| **s == 1).count();
                        receipt[i] = match (positive, e.acts() - positive) {
                            (1, 0) => b'+',
                            (0, 1) => b'-',
                            (0, 0) => b'.',
                            (1, 1) => b'*',
                            _ => b'!',
                        };
                        got_turns &= e.bodies() == required;
                    } else {
                        got_turns &= required == 0;
                    }
                    mirrored += flag(case == "pair" && i == 1 && gas.light() == mirror);
                }
                let same = if case == "pair" {
                    &receipt[..4] == b"+.-."
                } else {
                    matches!(
                        &receipt,
                        b"+.-+....." | b"+.-.+...." | b"+..-+...." | b"+..*....."
                    )
                };
                if after {
                    if same && got_turns {
                        dark(test, seed, &later, price);
                    }
                    continue;
                }
                close(energy(&start) + source, energy(gas.light()) + paid);
                let back = gas.light() == start;
                turns += flag(bodies > 0);
                signs += flag(same);
                complete += flag(got_turns && same);
                still += flag(gas.light().len() < 4);
                home += flag(back);
                success += flag(back && bodies > 0);
                if first < 0 && back && bodies > 0 {
                    first = seed as i64;
                }
                if first_signs < 0 && same && !back {
                    first_signs = seed as i64;
                }
            }
            if !after {
                println!("{case},{test},{SEEDS},{contacts},{turns},{signs},{complete},{mirrored},{still},{home},{success},{first},{first_signs},{source}");
            }
        }
    }
}

fn dark(test: &str, seed: u64, input: &[f64; 4], price: f64) {
    let (mut paid, mut source) = (0., 0.);
    let mut draw = Draw::new(seed);
    let mut gas = Radiance::new(ALTERNATE.to_vec());
    let law = NORMAL.with_report(price);
    for i in 0..20 {
        if let Some(&v) = input.get(i) {
            gas.admit(v);
            source += v * v;
        }
        let mut counts = [0; 4];
        let event = gas.stir(law, &mut draw).unwrap();
        if let Some((_, e)) = event {
            paid += e.work();
            let pos = e.strokes().iter().filter(|s| **s == 1).count();
            counts = [
                pos,
                e.acts() - pos,
                e.bodies(),
                e.0.iter().filter(|m| m.report > 0.).count(),
            ];
        }
        let [pos, neg, turns, reports] = counts;
        let left = energy(gas.light());
        close(energy(&ALTERNATE) + source, paid + left);
        println!(
            "{test},{seed},{},{},{},{pos},{neg},{turns},{reports},{source},{paid},{left:.17},{}",
            i + 1,
            flag(event.is_some()),
            gas.light().len(),
            flag(gas.light() == ALTERNATE)
        );
    }
}

// Conditional on an available fifth meeting, a five-front gas has
// exactly five ways to leave one value in flight. Measure the sum of
// the weights as well as the work they can do.
pub fn vanishing() {
    println!("seed,exponent,fee,turns,work,moving,first,second,third,fourth,fifth,ideal_faint,weight,will_pay,two_acts,next_acts,after_acts,home");
    for k in std::iter::once(0).chain(4..=56) {
        let price = if k == 0 { 0. } else { 2f64.powi(-k) };
        let law = NORMAL.with_report(price);
        let mut gas = Radiance::new(ALTERNATE.to_vec());
        let mut draw = Draw::new(2130);
        let mut work = 0.;
        let mut turns = 0;
        for x in INPUT {
            gas.admit(x);
            let (_, e) = gas.stir(law, &mut draw).unwrap().unwrap();
            turns += e.bodies();
            work += e.work();
        }
        let state = gas.light();
        close(energy(state) + work, energy(&ALTERNATE) + energy(&INPUT));
        let mut padded = [0.; 5];
        assert!(matches!(state.len(), 3 | 5));
        padded[..state.len()].copy_from_slice(state);
        let [a, b, c, d, e] = padded;
        let mut weight = 0.;
        let (mut paid, mut twice) = (0., 0.);
        if state.len() == 5 {
            for i in 0..5 {
                let mut q = state.to_vec();
                q.remove(i);
                let w = q.iter().product::<f64>().powi(2);
                let event = law.meet(q.try_into().unwrap());
                weight += w;
                if event.acts() > 0 {
                    paid += w;
                }
                if event.acts() == 2 {
                    twice += w;
                }
            }
        }
        let prob = |w: f64| if weight > 0. { w / weight } else { -1. };
        let small = price / (4. * (2. + (4. - price).sqrt()));
        let back = state == ALTERNATE;
        let n = state.len();
        let mut next = 0;
        let mut tail = 0;
        for i in 0..16 {
            if let Some((_, m)) = gas.stir(law, &mut draw).unwrap() {
                if i == 0 {
                    next = m.acts()
                }
                tail += m.acts();
            }
        }
        println!("2130,{k},{price:.17e},{turns},{work:.17},{n},{a:.17e},{b:.17e},{c:.17e},{d:.17e},{e:.17e},{small:.17e},{weight:.17e},{:.17e},{:.17e},{next},{tail},{}", prob(paid),prob(twice),flag(back));
    }
}
