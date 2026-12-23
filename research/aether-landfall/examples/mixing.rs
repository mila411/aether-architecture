//! Two sampling laws. First fold all weak motion once. Then remove folds,
//! steps and designated trials from the gas itself.
use super::{close, flag};
use aether_landfall::{
    energy,
    optics::{self, QUESTION, START},
    Draw, Encounter, Pool, NORMAL,
};
use std::collections::BTreeMap;

type Hist = BTreeMap<[i8; 16], u64>;
type Triples = BTreeMap<[i8; 3], u64>;

fn folds() -> Hist {
    let mut hist = Hist::new();
    // Each row is one sign placement, independent of port permutations.
    for mask in 0_u16..=u16::MAX {
        if mask.count_ones() != 6 {
            continue;
        }
        let mut twice = [0_i8; 16];
        for i in 0..4 {
            let x = std::array::from_fn(|j| {
                if mask & (1 << (4 * i + j)) != 0 {
                    -0.5
                } else {
                    0.5
                }
            });
            let e = NORMAL.meet(x);
            assert_eq!(e.acts(), 0);
            for (j, y) in e.light().into_iter().enumerate() {
                let z = (2. * y) as i8;
                assert_eq!(f64::from(z), 2. * y);
                twice[4 * i + j] = z;
            }
        }
        twice.sort_unstable();
        *hist.entry(twice).or_default() += 1;
    }
    assert_eq!(hist.values().sum::<u64>(), 8008);
    hist
}

pub fn focus() {
    println!("minus,minus_half,zero,plus_half,plus,placements,triples,unit_triples");
    for (x, n) in folds() {
        let bins = [-2, -1, 0, 1, 2].map(|v| x.iter().filter(|&&u| u == v).count() as u64);
        let [a, b, c, d, e] = bins;
        let matches = if e >= 3 {
            n * e * (e - 1) * (e - 2) / 6
        } else {
            0
        };
        println!("{a},{b},{c},{d},{e},{n},{},{matches}", n * 560);
    }
}

fn triples() -> Triples {
    let mut hist = Triples::new();
    for (x, n) in folds() {
        for i in 0..16 {
            for j in i + 1..16 {
                for k in j + 1..16 {
                    *hist.entry([x[i], x[j], x[k]]).or_default() += n;
                }
            }
        }
    }
    assert_eq!(hist.values().sum::<u64>(), 8008 * 560);
    hist
}

fn counts(e: Encounter) -> (usize, usize) {
    let p = e.strokes().into_iter().filter(|&v| v == 1).count();
    (p, e.acts() - p)
}

pub fn census() {
    println!("history,probe,a,b,c,multiplicity,environment,exact,positive,negative,turns,query_stroke,query_turn,rotation,work,release");
    for s in [1., -1.] {
        for q in [QUESTION, -QUESTION, 0.] {
            for (key, n) in triples() {
                let [a, b, c] = key.map(|x| f64::from(x) * s / 2.);
                let x = [q, a, b, c];
                let e = NORMAL.meet(x);
                let m = e.0[0];
                let (p, r) = counts(e);
                let exit = energy(&e.light()) + 4. - energy(&x[1..]) + 3. / 16.;
                close(energy(&START) + q * q, NORMAL.price() + e.work() + exit);
                let env = flag([a, b, c] == [1.; 3]);
                println!(
                    "{s},{q},{a},{b},{c},{n},{env},{},{p},{r},{},{},{},{:.17},{:.17},{exit:.17}",
                    flag(x == START),
                    e.bodies(),
                    m.stroke(),
                    flag(m.revolved()),
                    m.turns,
                    e.work()
                );
            }
        }
    }
}

pub fn questions() {
    let bag = triples();
    println!("probe,types,total,desired,desired_plus,desired_minus,desired_turn,matching_types,matching_mass,matching_strokes,matching_full_counts,matching_query_act,matching_query_turn");
    for step in -48..=48 {
        let q = f64::from(step) / 16.;
        let goal = NORMAL.meet([q, 1., 1., 1.]);
        let (p, r) = counts(goal);
        let mut types = 0;
        let mut mass = 0;
        let mut client = 0;
        let mut full_counts = 0;
        let mut strokes = 0;
        let mut body = 0;
        for (&key, &n) in &bag {
            let [a, b, c] = key.map(|x| f64::from(x) / 2.);
            let candidate = NORMAL.meet([q, a, b, c]);
            let (plus, minus) = counts(candidate);
            let overlap = flag(p > 0) * plus + flag(r > 0) * minus;
            if overlap > 0 {
                types += 1;
                mass += n;
                strokes += n * overlap as u64;
            }
            if (p, r) == (plus, minus) {
                full_counts += n;
            }
            if candidate.0[0].stroke() == goal.0[0].stroke() {
                client += n;
            }
            if candidate.0[0].revolved() == goal.0[0].revolved() {
                body += n;
            }
        }
        println!(
            "{q},{},{},{},{p},{r},{},{types},{mass},{strokes},{full_counts},{client},{body}",
            bag.len(),
            bag.values().sum::<u64>(),
            bag[&[2; 3]],
            flag(goal.0[0].revolved())
        );
    }
}

pub(super) fn prepare(case: &str, independent: bool) -> Pool {
    if independent {
        assert_eq!(case, "full");
        let mut light: Vec<_> = optics::unconnected().into_iter().flatten().collect();
        for _ in 0..3 {
            let e = NORMAL.meet(optics::split(-0.25));
            assert_eq!(e.acts(), 0);
            light.extend(e.light());
        }
        return Pool::new(light);
    }
    let sign = if case == "reverse" { -1. } else { 1. };
    let launch = NORMAL.meet(START.map(|x| x * sign));
    let mut out = launch.light();
    if case == "empty_main" {
        out[0] = 0.;
    }
    let main = optics::spread(NORMAL, out[0]);
    let mut light: Vec<_> = main.into_iter().flatten().collect();
    if case != "sixteen" {
        for v in &out[1..] {
            let x = if case == "voids" { 0. } else { *v };
            light.extend(NORMAL.meet(optics::split(x)).light());
        }
    }
    Pool::new(light)
}

#[derive(Default)]
struct Record {
    pos: usize,
    neg: usize,
    turns: usize,
    exact: usize,
    environment: usize,
    near: usize,
    first_pos: usize,
    first_turn: usize,
    work: f64,
}

fn sample(
    pool: &mut Pool,
    draw: &mut Draw,
    n: usize,
    mut twin: Option<&mut Pool>,
) -> (Record, f64) {
    let mut rec = Record::default();
    let mut closest = f64::INFINITY;
    for time in 1..=n {
        let pick = draw.four(pool.light().len());
        // The opportunity ranks and current multiset are both sorted.
        let x = pick.map(|j| pool.light()[j]);
        let dist = x
            .into_iter()
            .zip(START)
            .map(|(u, v)| (u - v).abs())
            .fold(0., f64::max);
        closest = closest.min(dist);
        let e = pool.collide(NORMAL, pick);
        if let Some(copy) = twin.as_mut() {
            assert_eq!(e, copy.collide(NORMAL, pick));
            assert_eq!(pool, *copy);
        }
        let (p, m) = counts(e);
        rec.pos += p;
        rec.neg += m;
        rec.turns += e.bodies();
        rec.work += e.work();
        rec.exact += flag(dist == 0.);
        rec.environment += flag(x.iter().filter(|&&v| v == 1.).count() >= 3);
        rec.near += flag(dist <= 1. / 16.);
        if p > 0 && rec.first_pos == 0 {
            rec.first_pos = time;
        }
        if e.bodies() > 0 && rec.first_turn == 0 {
            rec.first_turn = time;
        }
    }
    (rec, closest)
}

pub fn gas() {
    println!("case,pause,seed,fronts,entering,prior_acts,prior_turns,probe,positive,negative,turns,first_positive,first_turn,environment,exact,near,closest,work,exit,twin_meetings");
    for case in [
        "full",
        "sixteen",
        "voids",
        "empty_main",
        "reverse",
        "no_flash",
    ] {
        let start = prepare(case, false);
        let alias = (case == "full").then(|| prepare(case, true));
        if let Some(ref p) = alias {
            assert_eq!(p, &start);
        }
        let q = if case == "no_flash" { 0. } else { QUESTION };
        for pause in [0, 16, 128] {
            for seed in 0..256 {
                let mut pool = start.clone();
                let mut copy = alias.clone();
                let mut draw = Draw::new(seed);
                let (before, _) = sample(&mut pool, &mut draw, pause, copy.as_mut());
                pool.admit(q);
                if let Some(p) = copy.as_mut() {
                    p.admit(q);
                }
                let (after, closest) = sample(&mut pool, &mut draw, 256, copy.as_mut());
                let work = before.work + after.work;
                let exit = pool.energy();
                close(start.energy() + q * q, work + exit);
                println!("{case},{pause},{seed},{},{:.17},{},{},{q},{},{},{},{},{},{},{},{},{closest:.17},{work:.17},{exit:.17},{}",
                    pool.light().len(), start.energy(),before.pos+before.neg,before.turns,after.pos,after.neg,after.turns,after.first_pos,after.first_turn,after.environment,after.exact,after.near,flag(copy.is_some())*(pause+256));
            }
        }
    }
}
