//! An outside observer's finite catalogue. The line never sees the labels.
use aether_knock::{
    medium::{Law, Light, Line},
    record::Sample,
    search::{Fork, History, Kind, EXPOSURES, GAINS, LOOP},
};

const N: usize = 33;
const SIZES: [usize; 7] = [1, 2, 3, 5, 9, 17, N];
const OTHER: usize = 2;
type Tape = [[i32; 2]; N];
struct Case {
    test: bool,
    empty: bool,
    past: usize,
    label: [usize; 4],
    received: [Light; N],
}

fn listen(mut line: Line) -> [Light; N] {
    std::array::from_fn(|i| {
        line.step(if i == 0 {
            Light::new(-0.5, 0.)
        } else {
            Light::DARK
        })
    })
}
fn population() -> Vec<Case> {
    let mut cases = Vec::with_capacity(50779);
    cases.push(Case {
        test: false,
        empty: true,
        past: OTHER,
        label: [OTHER; 4],
        received: listen(Line::new(LOOP, Law::default())),
    });
    for site in 1..=3 {
        for exposure in EXPOSURES {
            for j in 40..=256 {
                for age in 4..=16 {
                    let h = History {
                        site,
                        exposure,
                        age,
                        amplitude: f64::from(j) / 32.,
                    };
                    let (line, w) = h.stage();
                    let (past, label) = if let Some(turn) = w.turned {
                        let stopped = w.lost.is_some();
                        let f = Fork {
                            history: h,
                            turn: turn - w.born.unwrap() + 1,
                            stopped,
                            flying: line.flying(),
                            got: h.observe(&line, -0.5),
                            dark: h.observe(&line, 0.),
                            reverse: h.observe(&line, 0.5),
                        };
                        (
                            usize::from(stopped),
                            GAINS.map(|gain| match f.classify(gain) {
                                Kind::Active => 0,
                                Kind::Remnant => 1,
                                Kind::Other => OTHER,
                            }),
                        )
                    } else {
                        (OTHER, [OTHER; 4])
                    };
                    cases.push(Case {
                        test: j % 2 == 1,
                        empty: false,
                        past,
                        label,
                        received: listen(line),
                    });
                }
            }
        }
    }
    cases
}

#[derive(Default)]
struct Partition {
    records: usize,
    population: [usize; 3],
    unseen: usize,
    unclear: usize,
    right: usize,
    wrong: usize,
    past_mixed: usize,
    pairs: usize,
    ambiguous: usize,
    blank: [usize; 3],
}
impl Partition {
    fn add(&mut self, group: &[(Tape, usize)], cases: &[Case], target: impl Fn(&Case) -> usize) {
        self.records += 1;
        let mut full = [0; 3];
        let mut training = [0; 3];
        let mut empty = false;
        for &(_, j) in group {
            let row = &cases[j];
            let label = target(row);
            self.population[label] += 1;
            full[label] += 1;
            if !row.test {
                training[label] += 1;
            }
            empty |= row.empty;
        }
        if empty {
            self.blank = full;
        }
        if full[0] > 0 && full[1] > 0 {
            self.past_mixed += 1;
            self.pairs += full[0] * full[1];
        }
        if full.iter().filter(|v| **v != 0).count() > 1 {
            self.ambiguous += group.len();
        }
        let classes = training.iter().filter(|v| **v != 0).count();
        for (k, count) in full.into_iter().enumerate() {
            let test = count - training[k];
            match classes {
                0 => self.unseen += test,
                1 if training[k] != 0 => self.right += test,
                1 => self.wrong += test,
                _ => self.unclear += test,
            }
        }
    }
    fn report(&self, gain: u32, size: usize, label: &str) {
        let [a, b, c] = self.population;
        let [d, e, f] = self.blank;
        assert_eq!(a + b + c, 50779);
        assert_eq!(self.unseen + self.unclear + self.right + self.wrong, 25272);
        println!(
            "{gain},{size},{label},{a},{b},{c},{},{},{},{},{d},{e},{f},{},{},{},{}",
            self.records,
            self.past_mixed,
            self.pairs,
            self.ambiguous,
            self.unseen,
            self.unclear,
            self.right,
            self.wrong
        );
    }
}

pub fn census() {
    println!("gain,samples,label,a,b,other,records,mixed,pairs,ambiguous,dark_a,dark_b,dark_other,unseen,unclear,right,wrong");
    let cases = population();
    for (k, g) in GAINS.into_iter().enumerate() {
        let mut codes = cases
            .iter()
            .enumerate()
            .map(|(j, r)| {
                let tape: Tape = r.received.map(|got| {
                    let [_, _, a, b] = Sample {
                        sent: Light::DARK,
                        got,
                    }
                    .read(g)
                    .unwrap()
                    .0;
                    [a, b]
                });
                (tape, j)
            })
            .collect::<Vec<_>>();
        codes.sort_unstable();
        for size in SIZES {
            let mut life = Partition::default();
            let mut answer = Partition::default();
            for slice in codes.chunk_by(|a, b| a.0[..size] == b.0[..size]) {
                life.add(slice, &cases, |r| r.past);
                answer.add(slice, &cases, |r| r.label[k]);
            }
            life.report(g, size, "history");
            answer.report(g, size, "answer");
        }
    }
}
