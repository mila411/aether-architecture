//! A,B train together. C trains with D, never with A. All four
//! have had the same number of opportunities at each measurement.
use super::{meet, next, shuffle, Grain, Imprint, Law, Result, N, UNITS};

const GAPS: [i32; 9] = [-1, 0, 1, 2, 4, 8, 16, 32, 64];
const CUTS: [f64; 3] = [0.2, 0.4, 0.6];
const SAMPLES: usize = 256;

#[derive(Default, Clone, Copy)]
struct Scores {
    wins: usize,
    ties: usize,
    hits: usize,
    false_hits: usize,
    same: f64,
    other: f64,
}

impl Scores {
    fn add(&mut self, cut: f64, same: f64, other: f64) {
        self.wins += usize::from(same > other);
        self.ties += usize::from(same == other);
        self.hits += usize::from(same >= cut);
        self.false_hits += usize::from(other >= cut);
        self.same += same;
        self.other += other;
    }
}

// Each of four disjoint baths contributes a focal grain. Random matchings
// keep ages equal, including for the negative example. No candidate is
// actually contacted to read the score.
fn baths(pool: &mut [Grain], seed: &mut u64, law: Law) -> Result {
    for start in (0..N).step_by(N / 4) {
        let mut ids: [usize; N / 4] = std::array::from_fn(|i| start + i);
        shuffle(seed, &mut ids);
        for pair in ids.chunks_exact(2) {
            meet(pool, [pair[0], pair[1]], law)?;
        }
    }
    Ok(())
}

pub(super) fn matched() -> Result {
    println!("case,repeats,gap,cut,trials,wins,ties,paired,hit,false_hit,same,other");
    for (name, imprint, retention, repeats) in [
        ("shared", Imprint::Shared, 0.9, 1),
        ("repeat", Imprint::Shared, 0.9, 4),
        ("quick", Imprint::Shared, 0.5, 1),
        ("slow", Imprint::Shared, 0.99, 1),
        ("erased", Imprint::Shared, 0.9, 1),
        ("own", Imprint::Own, 0.9, 1),
        ("silent", Imprint::None, 0.9, 1),
    ] {
        let law = Law {
            imprint,
            retention,
            selective: false,
            light: false,
            ..Law::default()
        };
        let mut scores = [[Scores::default(); CUTS.len()]; GAPS.len()];
        let [a, b, c, d] = [0, N / 4, N / 2, N * 3 / 4];
        for trial in 1..=SAMPLES {
            let mut seed = trial as u64;
            let mut pool = vec![Grain::new(UNITS)?; N];
            for _ in 0..UNITS {
                baths(&mut pool, &mut seed, law)?;
            }
            let mut age = 0;
            for (row, gap) in scores.iter_mut().zip(GAPS) {
                if gap == 0 {
                    for _ in 0..repeats {
                        meet(&mut pool, [a, b], law)?;
                        meet(&mut pool, [c, d], law)?;
                    }
                    if name == "erased" {
                        pool.iter_mut().for_each(Grain::relax);
                    }
                }
                while age < gap {
                    baths(&mut pool, &mut seed, law)?;
                    age += 1;
                }
                let same = pool[a].overlap(&pool[b]).in_phase;
                let other = pool[a].overlap(&pool[c]).in_phase;
                for (s, cut) in row.iter_mut().zip(CUTS) {
                    s.add(cut, same, other);
                }
            }
        }
        let n = SAMPLES as f64;
        for (row, gap) in scores.into_iter().zip(GAPS) {
            for (s, cut) in row.into_iter().zip(CUTS) {
                println!(
                    "{name},{repeats},{gap},{cut},{SAMPLES},{},{},{:.8},{},{},{:.8},{:.8}",
                    s.wins,
                    s.ties,
                    (s.wins as f64 + 0.5 * s.ties as f64) / n,
                    s.hits,
                    s.false_hits,
                    s.same / n,
                    s.other / n
                );
            }
        }
    }
    Ok(())
}

#[derive(Default, Clone, Copy)]
struct Bin {
    count: usize,
    strong: usize,
    sum: f64,
    transmission: f64,
    choices: usize,
    half_points: usize,
}

const AGE: [&str; 5] = ["new", "0_2", "3_8", "9_32", "33_plus"];

// With no training protocol the scorer has to wait for accidental
// reunions. It never feeds a result or partner back to next() or meet().
pub(super) fn stream() -> Result {
    println!("case,seed,age,offers,strong,mean_overlap,mean_transmission,choices,half_points");
    for (name, imprint, selective) in [
        ("shared", Imprint::Shared, true),
        ("open", Imprint::Shared, false),
        ("own", Imprint::Own, true),
        ("silent", Imprint::None, true),
    ] {
        let law = Law {
            imprint,
            selective,
            ..Law::default()
        };
        for trial in 1..=32 {
            let mut seed = trial;
            let mut pool = vec![Grain::new(UNITS)?; N];
            let mut last = [[None; N]; N];
            let mut contacts = [0usize; N];
            let mut bins = [Bin::default(); AGE.len()];
            for turn in 0..2 * N * (N - 1) {
                let [i, j] = next(&mut seed, N);
                let age = last[i][j].map(|past| contacts[i] + contacts[j] - past);
                let bin = &mut bins[match age {
                    None => 0,
                    Some(0..=2) => 1,
                    Some(3..=8) => 2,
                    Some(9..=32) => 3,
                    Some(_) => 4,
                }];
                // The pool of strangers depletes. Compare at the SAME cut
                // with every unseen, exhausted candidate within one local
                // encounter of j. Read before allowing the pair to interact.
                if turn >= 4 * N && age.is_some() && pool[i].saturated() && pool[j].saturated() {
                    let same = pool[i].overlap(&pool[j]).in_phase;
                    for k in 0..N {
                        if k != i
                            && last[i][k].is_none()
                            && pool[k].saturated()
                            && contacts[j].abs_diff(contacts[k]) <= 1
                        {
                            let other = pool[i].overlap(&pool[k]).in_phase;
                            bin.choices += 1;
                            bin.half_points +=
                                2 * usize::from(same > other) + usize::from(same == other);
                        }
                    }
                }
                let m = meet(&mut pool, [i, j], law)?;
                contacts[i] += 1;
                contacts[j] += 1;
                let now = Some(contacts[i] + contacts[j]);
                last[i][j] = now;
                last[j][i] = now;
                if turn < 4 * N {
                    continue;
                }
                bin.count += 1;
                bin.strong += usize::from(m.overlap.in_phase >= 0.4);
                bin.sum += m.overlap.in_phase;
                bin.transmission += m.transmission;
            }
            for (b, age) in bins.into_iter().zip(AGE) {
                if b.count == 0 {
                    continue;
                }
                let n = b.count as f64;
                println!(
                    "{name},{trial},{age},{},{},{:.9},{:.9},{},{}",
                    b.count,
                    b.strong,
                    b.sum / n,
                    b.transmission / n,
                    b.choices,
                    b.half_points
                );
            }
        }
    }
    Ok(())
}
