//! Only three local displacements enter a dial. The comparison stage
//! takes completed traces, including three physically measured pilots.
use crate::matter::Clock;

pub const SAMPLES: usize = 12;

/// z / radius, every eighth turn of this point, starting at turn 1/8.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trace(pub [f64; SAMPLES]);

impl Trace {
    /// Compare changes in successive readings. A constant tilt offset
    /// then has no effect. A moving background can still fool the eye.
    pub fn distance(&self, other: &Self) -> f64 {
        let sum: f64 = self
            .0
            .windows(2)
            .zip(other.0.windows(2))
            .map(|(a, b)| ((a[1] - a[0]) - (b[1] - b[0])).powi(2))
            .sum();
        (sum / (SAMPLES - 1) as f64).sqrt()
    }
}

pub(super) struct Eye {
    clock: Option<Clock>,
    last: f64,
    turns: f64,
    n: usize,
    trace: Trace,
}

impl Eye {
    pub(super) fn new([x, y, z]: [f64; 3]) -> Self {
        Self {
            clock: Clock::start([x, y]).ok(),
            last: z / x.hypot(y),
            turns: 0.,
            n: 0,
            trace: Trace([0.; SAMPLES]),
        }
    }

    pub(super) fn done(&self) -> bool {
        self.n == SAMPLES || self.clock.is_none()
    }

    pub(super) fn sample(&mut self, [x, y, z]: [f64; 3]) {
        if self.done() {
            return;
        }
        let Ok(turns) = self.clock.as_mut().unwrap().read([x, y]) else {
            self.clock = None;
            return;
        };
        let tilt = z / x.hypot(y);
        while self.n < SAMPLES {
            let at = (self.n + 1) as f64 / 8.;
            if at > turns {
                break;
            }
            let part = (at - self.turns) / (turns - self.turns);
            self.trace.0[self.n] = self.last + part * (tilt - self.last);
            self.n += 1;
        }
        self.turns = turns;
        self.last = tilt;
    }
}

/// Results of one intervention, not a part of a checkpoint.
/// Missing or unresolved dials never stand in for a blank.
#[derive(Clone, Debug, PartialEq)]
pub struct Reception {
    /// Blank, equal, opposite. Their identity is known by construction.
    pub pilots: [Option<Trace>; 3],
    /// One independent record per unknown.
    pub records: Vec<Option<Trace>>,
}

impl Reception {
    fn from_traces(mut traces: impl Iterator<Item = Option<Trace>>) -> Self {
        Self {
            pilots: std::array::from_fn(|_| traces.next().flatten()),
            records: traces.collect(),
        }
    }

    pub(super) fn from_eyes(eyes: Vec<Eye>) -> Self {
        Self::from_traces(
            eyes.into_iter()
                .map(|e| (e.n == SAMPLES).then_some(e.trace)),
        )
    }

    /// Minimum pairwise separation of the three pilot traces.
    pub fn separation(&self) -> f64 {
        let [Some(a), Some(b), Some(c)] = self.pilots else {
            return 0.;
        };
        a.distance(&b).min(b.distance(&c)).min(c.distance(&a))
    }

    /// Assign a symbol only inside disjoint balls around the physical
    /// references. The noise floor belongs to this apparatus, not to light.
    pub fn symbols(&self) -> String {
        let gap = self.separation();
        self.records
            .iter()
            .map(|sample| {
                if gap < 0.00010 {
                    return '?';
                }
                if let Some(trace) = sample {
                    for (pilot, label) in self.pilots.iter().zip(super::REFERENCES) {
                        if pilot.is_some_and(|p| trace.distance(&p) < 0.45 * gap) {
                            return *label as char;
                        }
                    }
                }
                '?'
            })
            .collect()
    }
}
