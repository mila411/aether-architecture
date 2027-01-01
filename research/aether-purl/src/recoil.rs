//! Paired interventions. Only the experimenter can stop a reaction at
//! one chord or know that its earlier observer disappeared.
use super::{
    lab::{substeps, thermal, Audit, Balance, Ring, END, READ},
    Control, Medium,
};
use aether_loom::{
    lab::{distance, First},
    probe::bound,
};

pub const WINDOW: usize = 48 * READ;
#[derive(Clone, Copy, Debug)]
pub struct Fork {
    pub w: Ring,
    pub lab: Audit<16>,
    pub date: usize,
    pub old: First,
}
impl Fork {
    pub fn first(m: Medium, seed: u64) -> Option<Self> {
        let mut w = thermal::<16>(seed, 1.);
        let mut lab = Audit::default();
        for date in 0..=END {
            if date > 0 {
                lab.interval(m, &mut w, substeps(m));
            }
            lab.observe(date, m, &w, f64::INFINITY);
            if let Some(p) = lab.history.first {
                let old = p.event;
                return (old.ties == 1).then_some(Self { w, lab, date, old });
            }
        }
        None
    }
    /// Follow the free line while its old place still exists. Reject
    /// earlier openings even if it closes again between two samples.
    pub fn lost(mut self, m: Medium) -> Option<Self> {
        for _ in 0..8 * READ {
            for _ in 0..substeps(m) {
                m.step(&mut self.w);
                if self.w.local(self.old.i).chord() >= 0. {
                    return None;
                }
            }
            self.date += 1;
            // The old potential existed on the preceding sample, so
            // no continuous gap can include that sample.
            self.lab.observe(self.date, m, &self.w, f64::INFINITY);
            if self.lab.history.second.is_some() {
                return None;
            }
            if !self.lab.screen.spot[self.old.i].two {
                return Some(self);
            }
        }
        None
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Arm {
    #[default]
    Live,
    Off,
    Supply,
}
impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Off => "off",
            Self::Supply => "supply",
        }
    }
    pub fn control(self, i: usize) -> Control {
        match self {
            Self::Live => Control::Free,
            Self::Off => Control::Detached(i),
            Self::Supply => Control::Driven(i),
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Outcome {
    pub open: Option<usize>,
    pub labour: f64,
    pub into: f64,
    pub low: f64,
    pub high: f64,
    pub all: usize,
    pub remote: usize,
    pub away: Option<First>,
    pub balance: f64,
    pub sums: f64,
}
impl Outcome {
    fn count(&mut self, v: &Fork) {
        let mut now = First::default();
        for (i, s) in v.lab.screen.spot.iter().enumerate() {
            if !s.fresh || s.run != READ + 1 {
                continue;
            }
            self.all += 1;
            if distance::<16>(i, v.old.i) < 3 {
                continue;
            }
            self.remote += 1;
            now = First {
                t: v.date,
                i,
                side: s.side,
                depth: s.reserve,
                at: s.at,
                ties: now.ties + 1,
            };
        }
        if self.away.is_none() && now.ties != 0 {
            if now.ties > 1 {
                now = First {
                    ties: now.ties,
                    t: now.t,
                    ..First::default()
                };
            }
            self.away = Some(now);
        }
    }
}

/// In all three arms, start at the *same* physical state. Restore the
/// ordinary law on the first integration endpoint outside compression.
pub fn follow(
    m: Medium,
    mut v: Fork,
    arm: Arm,
    duration: usize,
    mut see: impl FnMut(&Fork, &Outcome),
) -> (Fork, Outcome) {
    let sub = substeps(m);
    let mut out = Outcome::default();
    let mut energy = Balance::new(&v.w);
    let i = v.old.i;
    assert!(v.w.local(i).chord() < 0.);
    see(&v, &out);
    for t in 0..duration {
        let track = v.lab.needs_bound();
        let mut lo = f64::INFINITY;
        if out.open.is_some() {
            lo = v.lab.interval(m, &mut v.w, sub);
        } else {
            for j in 1..=sub {
                let control = if out.open.is_some() {
                    Control::Free
                } else {
                    arm.control(i)
                };
                let dx = m.account(&mut v.w, control, |a, b| {
                    if track {
                        lo = lo.min(bound(a, b));
                    }
                });
                if out.open.is_none() {
                    out.into += dx.into[i];
                    out.labour += dx.external;
                    out.low = out.low.min(out.into);
                    out.high = out.high.max(out.into);
                    if v.w.local(i).chord() >= 0. {
                        out.open = Some(t * sub + j);
                    }
                }
            }
        }
        v.date += 1;
        v.lab.observe(v.date, m, &v.w, lo);
        energy.check(&v.w, out.labour);
        out.balance = energy.error;
        out.sums = energy.violation;
        out.count(&v);
        see(&v, &out);
    }
    (v, out)
}
