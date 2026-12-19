//! How often are the matched histories used in the controlled experiments
//! actually available when the laboratory pairs nobody in advance?
use super::{matched_law, meet, next, Grain, Law, Result, N, UNITS};
use aether_sea::origin::Exposure;

#[derive(Default)]
struct Life {
    // Scoring only. Before each birth, save the partner's incoming state
    // and the grain's outgoing state. No history goes back into a contact.
    past: Vec<(Grain, Grain)>,
    trace: Vec<Exposure>,
}

impl Life {
    fn born(&self) -> bool {
        self.trace.first().is_some_and(|e| e.sent[1] == 1.)
    }

    fn incoming(&self) -> impl Iterator<Item = f64> + '_ {
        self.trace.iter().flat_map(|e| e.received)
    }

    fn same(&self, other: &Self, bin: f64) -> bool {
        // Both traces have exactly two records. Ignore only the last output.
        self.incoming().zip(other.incoming()).all(|(x, y)| {
            if bin == 0. {
                x == y
            } else {
                (x / bin).round() == (y / bin).round()
            }
        })
    }
}

#[derive(Default)]
struct Score {
    body: usize,
    launch: usize,
    split: usize,
    same: usize,
    dark: usize,
    one: usize,
    one_dark: usize,
}

impl Score {
    fn add(&mut self, a: &Life, b: &Life, bin: f64) {
        let split = a.trace[1].sent != b.trace[1].sent;
        self.body += usize::from(a.past == b.past);
        self.launch += usize::from(a.trace[0] == b.trace[0]);
        self.split += usize::from(split);
        if a.same(b, bin) {
            // Distinguish actual silence from a small, rounded input.
            let dark = a.incoming().chain(b.incoming()).all(|x| x == 0.);
            self.same += 1;
            self.one += usize::from(split);
            self.dark += usize::from(dark);
            self.one_dark += usize::from(dark && split);
        }
    }
}

pub(super) fn run() -> Result {
    println!("case,units,seed,offers,bin,born,complete,pairs,same_body,same_launch,split,same_input,both_dark,one_same,one_dark");
    for (name, law) in [
        ("original", Law::default()),
        (
            "selective",
            Law {
                selective: true,
                ..matched_law()
            },
        ),
        ("open", matched_law()),
    ] {
        for units in [1, UNITS] {
            for trial in 3001..=3032 {
                let mut seed = trial;
                let mut pool = vec![Grain::new(units)?; N];
                let mut history: [Life; N] = std::array::from_fn(|_| Life::default());
                let mut start = 0;
                for offers in [256 * N, 1024 * N] {
                    for _ in start..offers {
                        let pair = next(&mut seed, N);
                        let old = pair.map(|i| pool[i].clone());
                        let hit = meet(&mut pool, pair, law)?;
                        for (side, i) in pair.into_iter().enumerate() {
                            let h = &mut history[i];
                            if h.trace.is_empty() {
                                h.past.push((old[1 - side].clone(), pool[i].clone()));
                            }
                            if let Some(e) = hit.flashes[side] {
                                if h.trace.len() < 2 {
                                    h.trace.push(e);
                                }
                            }
                        }
                    }
                    let born = history.iter().filter(|h| h.born()).count();
                    let eyes: Vec<_> = history
                        .iter()
                        .filter(|h| h.born() && h.trace.len() == 2)
                        .collect();
                    let complete = eyes.len();
                    for bin in [0., 0.0001, 0.01] {
                        let mut s = Score::default();
                        let mut pairs = 0;
                        for (i, a) in eyes.iter().enumerate() {
                            for b in &eyes[..i] {
                                s.add(a, b, bin);
                                pairs += 1;
                            }
                        }
                        println!("{name},{units},{trial},{offers},{bin},{born},{complete},{pairs},{},{},{},{},{},{},{}",
                        s.body,s.launch,s.split,s.same,s.dark,s.one,s.one_dark);
                    }
                    start = offers;
                }
            }
        }
    }
    Ok(())
}
