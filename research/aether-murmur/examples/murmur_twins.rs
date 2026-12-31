#![forbid(unsafe_code)]
//! Revisit the conditional matches at the original time step. Only
//! the interval between observations changes. No files or new samples.
#[path = "angles/mod.rs"]
mod angles;

use aether_murmur::{
    lab::{dot, sign, Blank, Draw},
    Chamber, Material, State, HAND, TIP,
};

const STRIDES: [usize; 4] = [8, 4, 2, 1];
const SAMPLES: u64 = 512;
type Marks = [i8; 2];

fn record(w: &Chamber, writing: &State) -> (Vec<Marks>, f64) {
    let mut x = writing.clone();
    let mut margin = f64::INFINITY;
    let signs = (0..=12 * w.rate())
        .map(|tick| {
            if tick > 0 {
                w.step(&mut x);
            }
            let r = w.read(&x);
            if tick <= 10 * w.rate() {
                for s in [r.hand, r.tip] {
                    margin = margin.min((s.abs() - 1.).abs());
                }
            }
            [sign(r.hand, 1.), sign(r.tip, 1.)]
        })
        .collect();
    (signs, margin)
}

struct ResultRow {
    counts: [usize; 4],
    first: Option<(u64, [Option<usize>; 4])>,
    probability: f64,
    complete: Vec<(u64, Option<usize>, f64)>,
}

fn inspect(w: &Chamber, written: &State, kind: Blank) -> ResultRow {
    let end = 10 * w.rate();
    let (old, old_margin) = record(w, written);
    let mut rows = [HAND, HAND + 1, TIP, TIP + 1].map(|i| w.unit(i));
    let mut checks = Vec::new();
    for tick in 0..=end {
        if tick != 0 {
            for z in &mut rows {
                w.back(z);
            }
        }
        if tick % STRIDES[0] == 0 {
            checks.push((tick, [rows[0].clone(), rows[2].clone()]));
        }
    }
    let pair = angles::Pair::new(w, kind, &rows).unwrap();
    let energy = written.energy();
    let mut result = ResultRow {
        counts: [0; 4],
        first: None,
        complete: Vec::new(),
        probability: pair.joint(energy, 1.),
    };
    for seed in 0..SAMPLES {
        let blank = pair.draw(w, &mut Draw::new(seed), energy, 1.);
        // Reject mismatches on the original quarter-unit film cheaply.
        if checks.iter().any(|(j, r)| {
            r.each_ref()
                .map(|v| sign(dot(v.values(), blank.values()), 1.))
                != old[*j]
        }) {
            continue;
        }

        // Compare actual forward motion at every tick for each survivor.
        let (other, gap) = record(w, &blank);
        let split = STRIDES.map(|step| (0..old.len()).step_by(step).find(|&i| old[i] != other[i]));
        assert!(split[0].is_none_or(|i| i > end));
        for (count, t) in result.counts.iter_mut().zip(split) {
            if t.is_none_or(|i| i > end) {
                *count += 1;
            }
        }
        result.first.get_or_insert((seed, split));
        if split[3].is_none_or(|i| i > end) {
            result.complete.push((seed, split[3], gap.min(old_margin)));
        }
    }
    result
}

fn prepare() -> (Chamber, State) {
    let w = Chamber::new(Material::default(), 32, false).unwrap();
    let mut x = w.pair(1, 1);
    w.run(&mut x, 32 * w.rate());
    w.rest(&mut x);
    (w, x)
}

fn main() {
    let (w, written) = prepare();
    println!("Selected for two positive marks at 10. {SAMPLES} conditional draws per row.");
    println!("Same launches and step. Read both signs every {STRIDES:?} ticks.");
    println!("Numbers agreeing through 10. First disagreement dates of the first quarter-unit match, through 12.");
    for kind in [Blank::Whole, Blank::Seated, Blank::Bath] {
        let r = inspect(&w, &written, kind);
        let (seed, split) = r.first.unwrap();
        let dates = split.map(|s| {
            s.map_or_else(
                || "later".into(),
                |t| (t as f64 / w.rate() as f64).to_string(),
            )
        });
        println!(
            "{kind:?}  P(++) {:.5e}  {:?}  seed {seed}  [{}]",
            r.probability,
            r.counts,
            dates.join(", ")
        );
        for (id, t, gap) in r.complete {
            let when = t.map_or_else(|| "after 384".into(), |n| n.to_string());
            println!(
                "  seed {id} matches 321 pairs, first unequal tick {when}, common margin {gap:.8}"
            );
        }
    }
}

#[test]
fn the_same_grid_can_hide_more_than_one_history() {
    let (w, written) = prepare();
    let r = inspect(&w, &written, Blank::Whole);
    assert_eq!(r.counts, [11, 3, 3, 2]);
    assert_eq!(
        r.first,
        Some((42, [Some(328), Some(252), Some(250), Some(250)]))
    );
    let matched: Vec<_> = r.complete.iter().map(|&(seed, t, _)| (seed, t)).collect();
    assert_eq!(matched, [(179, Some(333)), (279, Some(331))]);
    assert!(r.complete.iter().all(|&(_, _, margin)| margin > 6e-5));
}
