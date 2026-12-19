//! A second pass over events. These counters do not exist at the endpoints.
use super::*;
use std::cmp::Reverse;

const EVENTS: usize = 768;

pub(super) fn compare() -> Result {
    println!("case,seed,offers,events,height,widest,ordered,unrelated,moved,flashes,same_light,same_state");
    for (case, law) in [("bind", Rule::Bind), ("mix", Rule::Mix)] {
        for seed in 1..=8 {
            let mut t = Trial::new(N, UNITS, law, RECALL, seed)?;
            let mut tape = Vec::with_capacity(EVENTS);
            let mut offers = 0;
            let mut depth = [0; N];
            let mut past = [[0u64; EVENTS / 64]; N];
            let mut ordered = 0;
            let mut widths = vec![0; EVENTS + 1];
            let mut flashes = 0;
            while tape.len() < EVENTS && offers < EVENTS * 64 {
                offers += 1;
                let (pair, result) = t.next(|_| Device::Natural)?;
                if let Some(hit) = result {
                    let [i, j] = pair;
                    let level = depth[i].max(depth[j]) + 1;
                    depth[i] = level;
                    depth[j] = level;
                    widths[level] += 1;
                    let mut ancestors = past[i];
                    for (x, y) in ancestors.iter_mut().zip(past[j]) {
                        *x |= y;
                        ordered += x.count_ones() as usize;
                    }
                    let k = tape.len();
                    ancestors[k / 64] |= 1 << (k % 64);
                    past[i] = ancestors;
                    past[j] = ancestors;
                    flashes += hit.flashes.iter().flatten().count();
                    tape.push((level, pair, hit));
                }
            }
            if tape.len() != EVENTS {
                return Err("short partial order");
            }

            // Sort by chain height, reverse original order inside each level.
            // Incomparable events need not agree on any order.
            let mut order = (0..EVENTS).collect::<Vec<_>>();
            order.sort_unstable_by_key(|&k| (tape[k].0, Reverse(k)));
            let mut replay = Cloud::new(N, UNITS, law)?;
            let mut same = true;
            let mut moved = 0;
            for (at, k) in order.into_iter().enumerate() {
                let (_, pair, hit) = tape[k];
                moved += usize::from(at != k);
                same &= replay.meet(pair, NATURAL)? == Some(hit);
            }
            let height = depth.iter().max().unwrap();
            let widest = widths.iter().max().unwrap();
            let unrelated = EVENTS * (EVENTS - 1) / 2 - ordered;
            println!("{case},{seed},{offers},{EVENTS},{height},{widest},{ordered},{unrelated},{moved},{flashes},{same},{}", t.cloud == replay);
        }
    }
    Ok(())
}

// After the cut there is no external lottery. Each intent can be read
// locally. A sweep merely collects disjoint mutual choices. Reverse the
// order of the disjoint pairs to audit the implementation.
fn mutual(g: &Cloud) -> Vec<[usize; 2]> {
    let mut pairs = Vec::new();
    for i in 0..g.count() {
        if let Some(j) = g.intent(i) {
            if i < j && g.intent(j) == Some(i) {
                // Only a pair that is still capturing needs an initiator.
                // In the single-seed case the two spins are opposite.
                let forward = g.rotor(i).unwrap().spin() > g.rotor(j).unwrap().spin();
                pairs.push(if forward { [i, j] } else { [j, i] });
            }
        }
    }
    pairs
}

// A one-way alternative. The receiver is the only grain entitled to
// start the next interaction. No waiting for mutual intent, and no
// other source of wakeups. This makes one chain, not a global clock.
fn forward(g: &Cloud, receiver: Option<usize>) -> Vec<[usize; 2]> {
    receiver
        .and_then(|i| g.intent(i).map(|j| [i, j]))
        .into_iter()
        .collect()
}

pub(super) fn release() -> Result {
    println!("case,seed,offers,links,initial_pairs,layers,events,participants,sources,flashes,red_readers,remaining_pairs,energy_error,same_state");
    for seed in 1..=8 {
        for (case, offers) in [
            ("cold", 0),
            ("one", 1),
            ("grown", run_in(N, UNITS)),
            ("forward", run_in(N, UNITS)),
        ] {
            let mut t = Trial::new(N, UNITS, Rule::Bind, RECALL, seed)?;
            let mut receiver = None;
            for _ in 0..offers {
                let (pair, hit) = t.next(|_| Device::Dark)?;
                if hit.is_some() {
                    receiver = Some(pair[1]);
                }
            }
            let ready_at = |cloud: &Cloud, last| {
                if case == "forward" {
                    forward(cloud, last)
                } else {
                    mutual(cloud)
                }
            };
            let mut g = t.cloud;
            let mut reverse = g.clone();
            let start = g.budget().total();
            let mut ready = ready_at(&g, receiver);
            let first = ready.len();
            let (mut events, mut layers) = (0, 0);
            let mut visits = [0usize; N];
            let mut flashes = [0usize; N];
            let mut readers = [0usize; N];
            while layers < 512 && !ready.is_empty() {
                for &pair in &ready {
                    let hit = g.meet(pair, NATURAL)?.ok_or("refused a mutual choice")?;
                    if offers > 1 && hit.captured {
                        return Err("capture after growth in autonomy audit");
                    }
                    events += 1;
                    receiver = Some(pair[1]);
                    for (i, e) in pair.into_iter().zip(hit.flashes) {
                        visits[i] += 1;
                        flashes[i] += usize::from(e.is_some());
                        readers[i] +=
                            usize::from(e.is_some_and(|x| x.sent[0] > 0. && x.received[2] >= 1e-5));
                    }
                }
                for &pair in ready.iter().rev() {
                    reverse.meet(pair, NATURAL)?;
                }
                layers += 1;
                ready = ready_at(&g, receiver);
            }
            let active = |v: &[usize]| v.iter().filter(|&&x| x > 0).count();
            println!(
                "{case},{seed},{offers},{},{first},{layers},{events},{},{},{},{},{},{:.4e},{}",
                g.bonds().count(),
                active(&visits),
                active(&flashes),
                flashes.iter().sum::<usize>(),
                active(&readers),
                ready.len(),
                (g.budget().total() - start).abs(),
                g == reverse
            );
        }
    }
    Ok(())
}
