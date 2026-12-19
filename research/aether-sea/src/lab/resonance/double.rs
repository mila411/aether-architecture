//! A connected lift of a common sequence of opportunities. One swap
//! in four other grains, in darkness, is the only asymmetric intervention.
use super::{matched_law, meet, next, pick, shuffle, Grain, Law, Result, N};
use aether_sea::origin::Exposure;

const BATH: usize = 4;

// Prepare two exact copies. In one of them change two simultaneous
// encounters from (++ , --) to (+- , +-). No other grain can touch that
// quartet during the change or before the first blue flash.
fn prepare(seed: &mut u64, law: Law, change: bool) -> Result<Vec<Grain>> {
    let mut pool = vec![Grain::new(1)?; 2 * N];
    for layer in 0..100 {
        let mut ids: [usize; N] = std::array::from_fn(|i| i);
        if layer >= 55 {
            shuffle(seed, &mut ids[BATH..]);
            ids.swap(1, 2);
        } else if layer != 0 {
            shuffle(seed, &mut ids);
        }
        let mut flashes = 0;
        for half in 0..=1 {
            if half == 1 && layer == 55 && change {
                ids.swap(1, 2);
            }
            for pair in ids.chunks_exact(2) {
                let pair = [pair[0] + half * N, pair[1] + half * N];
                let m = meet(&mut pool, pair, law)?;
                flashes += m.flashes.iter().flatten().count();
            }
        }
        if pool[BATH..N] != pool[N + BATH..] {
            return Err("a changed test history");
        }
        if flashes != 0 {
            if flashes != 2 * N || layer <= 55 {
                return Err("expected a dark switch before launch");
            }
            return Ok(pool);
        }
    }
    Err("no paired birth")
}

fn continuation(
    pool: &mut [Grain],
    seed: &mut u64,
    law: Law,
    exact: bool,
) -> Result<(usize, [usize; 5])> {
    let mut decisions = [None::<Exposure>; 2 * N];
    let mut crossed = 0;
    let mut component: [usize; 2 * N] = std::array::from_fn(|i| i);
    for _ in 0..N * 64 {
        let [i, j] = next(seed, N);
        let flip = pick(seed, 2);
        crossed += flip;
        // Swapping the two halves preserves each set of opportunities.
        // Even when a path crosses between halves, no grain knows this.
        let first = [i, j + flip * N];
        let second = [i + N, j + (1 - flip) * N];
        let m = meet(pool, first, law)?;
        let n = meet(pool, second, law)?;
        if exact && (m != n || pool[i] != pool[i + N] || pool[j] != pool[j + N]) {
            return Err("an exact lift ceased to agree");
        }
        for (pair, hit) in [(first, m), (second, n)] {
            let [from, to] = pair.map(|k| component[k]);
            if from != to {
                for label in &mut component {
                    if *label == from {
                        *label = to;
                    }
                }
            }
            for (k, flash) in pair.into_iter().zip(hit.flashes) {
                if decisions[k].is_none() {
                    decisions[k] = flash;
                }
            }
        }
    }
    if component.iter().any(|&k| k != component[0]) {
        return Err("disconnected lift");
    }
    let mut counts = [0; 5];
    // All untouched positive rotors, chosen before the continuation.
    for i in (BATH..N).step_by(2) {
        let a = decisions[i].ok_or("incomplete left recording")?;
        let b = decisions[i + N].ok_or("incomplete right recording")?;
        let k = usize::from(a.sent[1] > 0.) + 2 * usize::from(b.sent[1] > 0.);
        counts[k] += 1;
        counts[4] += usize::from((k == 1 || k == 2) && a.received == b.received);
    }
    Ok((crossed, counts))
}

pub(super) fn run() -> Result {
    println!("case,seed,cohort,crossed,neither,only_a,only_b,both,one_same_input");
    for name in ["exact", "switch", "swapped", "erased", "damped", "original"] {
        let mut law = matched_law();
        if name == "damped" {
            law.gain = 0.8;
        }
        if name == "original" {
            law = Law {
                selective: false,
                ..Law::default()
            };
        }
        for trial in 301..=364 {
            let mut seed = trial;
            let mut pool = prepare(&mut seed, law, name != "exact")?;
            if name == "swapped" {
                pool.rotate_left(N);
            }
            if name == "erased" {
                pool.iter_mut().for_each(Grain::relax);
            }
            let (crossed, [zero, a, b, both, same]) =
                continuation(&mut pool, &mut seed, law, name == "exact")?;
            println!(
                "{name},{trial},{},{crossed},{zero},{a},{b},{both},{same}",
                (N - BATH) / 2
            );
        }
    }
    Ok(())
}
