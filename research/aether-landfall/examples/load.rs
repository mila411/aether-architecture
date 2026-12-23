//! Construction without an intended recipient. The old fronts can mix
//! before the unit front arrives. The operating program sees none of the
//! laboratory names, sample indices, success criteria or bounds below.
use super::{close, flag};
use aether_landfall::{energy, optics::pour, peak_bound, Draw, Pool, NORMAL};

const C: f64 = 0.4;

pub(super) fn bath(n: usize, c: f64, delta: f64) -> Vec<f64> {
    assert!(n >= 4);
    let mut light = Vec::new();
    for _ in 0..n / 4 {
        let x = pour(1., c, delta);
        let old = NORMAL.meet(x);
        close(energy(&x), old.work() + energy(&old.light()));
        assert_eq!(old.strokes(), [1, 0, 0, 0]);
        light.extend(old.light());
    }
    light.extend(std::iter::repeat_n(c, n % 4));
    light
}

fn check_first(old: &[f64], q: f64) -> (usize, usize, usize, f64) {
    let mut trials = 0;
    let mut pay = 0;
    let mut positive = 0;
    let mut bound = 0_f64;
    for i in 0..old.len() {
        for j in i + 1..old.len() {
            for k in j + 1..old.len() {
                let e = NORMAL.meet([q, old[i], old[j], old[k]]);
                trials += 1;
                pay += e.acts();
                positive += e.strokes().into_iter().filter(|&s| s == 1).count();
                let mut rest = old.to_vec();
                rest.push(q);
                for (idx, v) in [old.len(), i, j, k].into_iter().zip(e.light()) {
                    rest[idx] = v;
                }
                bound = bound.max(peak_bound(&rest));
                close(energy(&rest) + e.work(), energy(old) + q * q);
            }
        }
    }
    (trials, pay, positive, bound)
}

fn bound(n: usize, c: f64, offset: f64, q: f64) {
    let light = bath(n, c, offset);
    let carrier = energy(&light);
    let old_work = (n / 4) as f64 * NORMAL.price();
    let ideal = (n as f64 * c * c + 1.).sqrt();
    let radius = (light.iter().map(|v| (v - c).powi(2)).sum::<f64>() + (q - 1.).powi(2)).sqrt();
    let g = NORMAL.threshold();
    // All intermediate products of unloaded reflections are isometries.
    let silent = c <= 1. && 1. + radius < g;
    let peak = (3. * c + 1.) * 0.5;
    let opposite = c + radius < g && peak - radius >= g && (c - 1.).abs() * 0.5 + radius < g;
    let unique = (ideal + radius).powi(2) < 2. * NORMAL.price();
    let (trials, a, _, pa) = check_first(&light, q);
    let (_, b, positive, pb) = check_first(&light, -q);
    if silent {
        assert_eq!(a, 0);
    }
    if opposite {
        assert_eq!((b, positive), (trials, trials));
    }
    println!("{n},{c},{offset},{q},{old_work:.17},{carrier:.17},{:.17},{radius:.17},{:.17},{:.17},{:.17},{},{},{},{trials},{a},{b},{positive},{pa:.17},{pb:.17}",
        carrier+q*q,1.+radius,peak-radius,(ideal+radius).powi(2),flag(silent),flag(opposite),flag(unique));
}

pub fn bounds() {
    println!("old,c,offset,q,preparation_work,carrier_energy,energy,radius,aligned_ceiling,opposed_floor,energy_ceiling,silent,respond,one_at_most,triples,aligned_acts,opposed_acts,opposed_positive,aligned_after,opposed_after");
    for n in 4..=8 {
        for off in [-0.02, -0.001, 0., 0.001, 0.02] {
            for q in [0.95, 0.975, 1., 1.025, 1.05] {
                bound(n, C, off, q);
            }
        }
    }
    for tick in 1..=80 {
        if tick != 32 {
            bound(4, f64::from(tick) / 80., 0., 1.);
        }
    }
}

#[derive(Default)]
struct Stats {
    early: usize,
    quiet: usize,
    positive: usize,
    negative: usize,
    repeated: usize,
    wrong: usize,
    first: usize,
    latest: usize,
    seed_repeat: Option<u64>,
    seed_silence: Option<u64>,
    seed_act: Option<u64>,
    max_error: f64,
}

fn stats(case: &str, light: &[f64], pause: usize, q: f64) {
    let mut s = Stats::default();
    let trials = 256;
    for seed in 0..trials {
        let mut pool = Pool::new(light.to_vec());
        let mut draw = Draw::new(seed);
        let mut spent = 0.;
        for _ in 0..pause {
            spent += pool.stir(NORMAL, &mut draw).work();
        }
        s.early += flag(spent > 0.);
        pool.admit(q);
        let (mut pos, mut neg) = (0, 0);
        for t in 1..=256 {
            let e = pool.stir(NORMAL, &mut draw);
            spent += e.work();
            if e.work() > 0. && pos + neg == 0 {
                if s.first == 0 || s.first > t {
                    s.first = t;
                }
                s.latest = s.latest.max(t);
                s.seed_act.get_or_insert(seed);
            }
            for a in e.strokes() {
                pos += flag(a == 1);
                neg += flag(a == -1);
            }
        }
        if pos + neg == 0 {
            s.seed_silence.get_or_insert(seed);
        }
        if pos + neg > 1 {
            s.seed_repeat.get_or_insert(seed);
        }
        s.quiet += flag(pos + neg == 0);
        s.positive += pos;
        s.negative += neg;
        s.repeated += flag(pos + neg > 1);
        s.wrong += flag(if q > 0. {
            pos + neg != 0
        } else {
            pos != 1 || neg != 0
        });
        let incoming = energy(light) + q * q;
        close(incoming, spent + pool.energy());
        s.max_error = s.max_error.max((incoming - spent - pool.energy()).abs());
    }
    let index = |v: Option<u64>| v.map_or_else(|| "-".into(), |k| k.to_string());
    println!(
        "{case},{},{pause},{q},{trials},{:.17},{},{},{},{},{},{},{},{},{},{},{},{:.17}",
        light.len(),
        energy(light),
        s.early,
        s.quiet,
        s.positive,
        s.negative,
        s.repeated,
        s.wrong,
        s.first,
        s.latest,
        index(s.seed_act),
        index(s.seed_silence),
        index(s.seed_repeat),
        s.max_error
    );
}

pub fn loads() {
    println!("case,old,pause,probe,seeds,energy_before,premature_runs,silent,positive,negative,repeat_runs,changed_runs,earliest,latest,seed_act,seed_silent,seed_repeat,max_error");
    for case in [
        "four",
        "uneven",
        "seven",
        "eight",
        "twelve",
        "one_zero",
        "four_zeros",
        "lost",
        "flip_one",
        "flip_three",
        "swap",
        "independent",
    ] {
        let mut old = match case {
            "uneven" => bath(4, C, 0.02),
            "seven" => bath(7, C, 0.001),
            "eight" => bath(8, C, 0.),
            "twelve" => bath(12, C, 0.),
            "independent" => vec![C; 4],
            _ => bath(4, C, 0.),
        };
        match case {
            "one_zero" => old.push(0.),
            "four_zeros" => old.extend([0.; 4]),
            "lost" => old[0] = 0.,
            "flip_one" => old[0] *= -1.,
            "flip_three" => old[1..].iter_mut().for_each(|v| *v *= -1.),
            "swap" => old.iter_mut().for_each(|v| *v *= -1.),
            _ => (),
        }
        for pause in [0, 17, 64] {
            for q in [1., -1.] {
                stats(case, &old, pause, q);
            }
        }
    }
}

// A fresh rank at each step. The first meeting is the first participation
// of the opposed front in an otherwise uniform field.
const WITNESS: [[usize; 4]; 5] = [
    [0, 1, 2, 3],
    [0, 1, 2, 3],
    [0, 1, 2, 4],
    [1, 4, 5, 6],
    [0, 6, 7, 8],
];

fn witness(name: &str, old: Vec<f64>, picks: &[[usize; 4]], flash: f64) {
    let mut pool = Pool::new(old);
    pool.admit(flash);
    let initial = pool.energy();
    let mut work = 0.;
    for (i, pick) in picks.iter().enumerate() {
        let x = pick.map(|r| pool.light()[r]);
        let e = pool.collide(NORMAL, *pick);
        work += e.work();
        close(initial, work + pool.energy());
        for (port, m) in e.0.iter().enumerate() {
            println!(
                "{name},{},{port},{},{:.17},{:.17},{:.17},{},{:.17},{work:.17},{:.17}",
                i + 1,
                pick[port],
                x[port],
                m.speed,
                m.light,
                m.stroke(),
                m.work,
                pool.energy()
            );
        }
    }
}

pub fn breaks() {
    println!("case,step,port,rank,input,speed,light,stroke,work,cumulative,remaining");
    witness("ideal", vec![C; 8], &WITNESS, -1.);
    witness("prepared", bath(8, C, 0.), &WITNESS, -1.);
    // The first quartet is identical. A zero can join the next one.
    let mut open = bath(4, C, 0.);
    open.push(0.);
    witness("void", open, &[[2, 3, 4, 5], [0, 3, 4, 5]], 1.);
    witness("absent", bath(4, C, 0.), &[[1, 2, 3, 4], [0, 2, 3, 4]], 1.);
    // Refusing the flash an opportunity is possible on any finite prefix.
    witness("starve", bath(4, C, 0.), &[[1, 2, 3, 4]; 8], -1.);
}

// Exact weighted search until the earliest second act. Use natural
// equal-front classes, never approximate bins or an epsilon for ties.
#[derive(Default, Copy, Clone)]
struct Step {
    ways: u64,
    groups: u64,
    maximum: f64,
    hits: u64,
    pos: u64,
}

fn walk(pool: &Pool, weight: u64, totals: &mut [Step]) {
    let (t, tail) = totals.split_first_mut().unwrap();
    let light = pool.light();
    let mut groups = std::collections::BTreeMap::new();
    for i in 0..9 {
        for j in i + 1..9 {
            for k in j + 1..9 {
                for l in k + 1..9 {
                    let p = [i, j, k, l];
                    let key = p.map(|r| light[r].to_bits());
                    groups.entry(key).or_insert((p, 0_u64)).1 += 1;
                }
            }
        }
    }
    for (p, mass) in groups.into_values() {
        let w = mass * weight;
        let mut next = pool.clone();
        let e = next.collide(NORMAL, p);
        t.groups += 1;
        t.ways += w;
        for m in e.0 {
            t.maximum = t.maximum.max(m.speed.abs());
        }
        if e.acts() > 0 {
            assert_eq!(e.acts(), 1);
            t.hits += w;
            t.pos += w * flag(e.strokes().contains(&1)) as u64;
        }
        if !tail.is_empty() {
            assert_eq!(e.acts(), 0);
            walk(&next, w, tail);
        }
    }
}

pub fn paths() {
    let mut pool = Pool::new(vec![C; 8]);
    pool.admit(-1.);
    assert_eq!(pool.collide(NORMAL, WITNESS[0]).acts(), 1);
    let mut totals = [Step::default(); 4];
    walk(&pool, 1, &mut totals);
    println!("after_first,paths,groups,max_speed,second,positive");
    for (i, t) in totals.iter().enumerate() {
        assert_eq!(t.ways, 126_u64.pow(i as u32 + 1));
        println!(
            "{},{},{},{:.17},{},{}",
            i + 1,
            t.ways,
            t.groups,
            t.maximum,
            t.hits,
            t.pos
        );
    }
}
