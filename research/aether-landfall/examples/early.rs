//! Weighted enumeration of short paths of the uniform gas.
//! Ranks of indistinguishable fronts contribute binomial multiplicities.
use super::mixing::prepare;
use aether_landfall::{
    optics::{QUESTION, START},
    NORMAL,
};

#[derive(Clone, Copy, Default, Debug)]
struct Total {
    groups: u64,
    ways: u64,
    skipped: u64,
    turns: u64,
    exact: u64,
    mirrored: u64,
    positive: u64,
    prior_paid: u64,
    greatest_miss: f64,
    closest_crest: f64,
}

fn choose(n: usize, k: usize) -> u64 {
    if k > n {
        return 0;
    }
    (0..k).fold(1, |v, i| v * ((n - i) as u64) / ((i + 1) as u64))
}

// Runs are contiguous. Pick prefixes to represent all subsets of each run.
fn select<F: FnMut([usize; 4], u64)>(
    v: &[f64],
    from: usize,
    n: usize,
    mut take: [usize; 4],
    w: u64,
    visit: &mut F,
) {
    if n == 4 {
        visit(take, w);
        return;
    }
    let mut i = from;
    while i + (4 - n) <= v.len() {
        let mut end = i + 1;
        while end < v.len() && v[end] == v[i] {
            end += 1;
        }
        for j in 1..=(end - i).min(4 - n) {
            take[n + j - 1] = i + j - 1;
            select(v, end, n + j, take, w * choose(end - i, j), visit);
        }
        i = end;
    }
}

fn too_faint(v: &[f64]) -> bool {
    let (mut a, mut b) = (0, v.len() - 1);
    let mut sum = 0.;
    for _ in 0..4 {
        if v[a].abs() >= v[b].abs() {
            sum += v[a].abs();
            a += 1;
        } else {
            sum += v[b].abs();
            b = b.saturating_sub(1);
        }
    }
    // 2.10 is separated from the actual turn speed by over 0.09.
    sum < 4.2
}

fn count(v: &[f64], ways: u64, paid: bool, mode: &str, out: &mut [Total]) {
    let (now, later) = out.split_first_mut().unwrap();
    let expected = choose(v.len(), 4);
    if later.is_empty() && mode == "bound" && too_faint(v) {
        now.skipped += ways * expected;
        now.ways += ways * expected;
        return;
    }
    let mut local = 0;
    let terminal = later.is_empty();
    let mut visit = |pick: [usize; 4], weight: u64| {
        let x = pick.map(|j| v[j]);
        let e = NORMAL.meet(x);
        let w = ways * weight;
        local += weight;
        for m in &e.0 {
            if !m.revolved() {
                now.greatest_miss = now.greatest_miss.max(m.speed.abs());
            }
            now.closest_crest = now
                .closest_crest
                .min((m.speed.abs() - NORMAL.threshold()).abs());
        }
        now.groups += 1;
        now.ways += w;
        if e.bodies() > 0 {
            assert_eq!(e.bodies(), 1);
            now.turns += w;
            if x == START {
                now.exact += w;
            }
            if x == [-1., -1., -1., 1.5] {
                now.mirrored += w;
            }
            if e.0.iter().any(|m| m.turns >= 1.) {
                now.positive += w;
            }
            if paid {
                now.prior_paid += w;
            }
        }
        if !terminal {
            let mut next = v.to_vec();
            for (j, x) in pick.into_iter().zip(e.light()) {
                next[j] = x;
            }
            next.sort_unstable_by(f64::total_cmp);
            count(&next, w, paid || e.acts() > 0, mode, later);
        }
    };
    if terminal && mode == "ranks" {
        for i in 0..v.len() {
            for j in i + 1..v.len() {
                for k in j + 1..v.len() {
                    for l in k + 1..v.len() {
                        visit([i, j, k, l], 1);
                    }
                }
            }
        }
    } else {
        select(v, 0, 0, [0; 4], 1, &mut visit);
    }
    assert_eq!(local, expected);
}

pub fn early() {
    println!("fronts,method,meeting,draws,paths,groups,skipped,turn,exact,mirror,positive,after_work,lower,miss_ceiling,closest_checked_crest");
    for case in ["sixteen", "full"] {
        let mut pool = prepare(case, false);
        pool.admit(QUESTION);
        let n = pool.light().len();
        let draws = choose(n, 4);
        let mut reference = None;
        for method in ["bound", "all", "ranks"] {
            if n > 17 && method != "bound" {
                continue;
            }
            let mut totals = [Total {
                closest_crest: f64::INFINITY,
                ..Total::default()
            }; 4];
            count(pool.light(), 1, false, method, &mut totals);
            let result = totals.map(|t| (t.turns, t.exact, t.mirrored, t.positive, t.prior_paid));
            if let Some(old) = reference {
                assert_eq!(result, old);
            }
            reference = Some(result);
            for (i, t) in totals.into_iter().enumerate() {
                assert_eq!(t.ways, draws.pow(i as u32 + 1));
                let lower = if i == 3 {
                    choose(10, 3) * 6 * choose(7, 3) * 5 * choose(4, 3) * 4
                } else {
                    0
                };
                assert!(t.exact >= lower);
                println!(
                    "{n},{method},{},{draws},{},{},{},{},{},{},{},{},{lower},{:.17},{:.17}",
                    i + 1,
                    t.ways,
                    t.groups,
                    t.skipped,
                    t.turns,
                    t.exact,
                    t.mirrored,
                    t.positive,
                    t.prior_paid,
                    t.greatest_miss.max(if t.skipped > 0 { 2.1 } else { 0. }),
                    t.closest_crest
                );
            }
        }
    }
}
