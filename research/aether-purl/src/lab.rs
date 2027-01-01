//! Preparations and retrospective labels. No code in the motion calls this module.
use super::{Medium, Sea, Wave};
use aether_loom::{
    lab::{distance, First, Screen},
    probe::bound,
    Line,
};

pub const RATE: usize = 64;
pub const READ: usize = 16;
pub const END: usize = 64 * READ;
pub const GAP: usize = READ / 2;
pub type Ring = Sea<16>;

pub fn thermal<const N: usize>(seed: u64, temp: f64) -> Sea<N> {
    if temp == 0. {
        return Sea::resting(Line::straight());
    }
    let mut w = Sea::resting(Line::thermal(seed, temp));
    w.wave = Line::<N>::thermal(seed.wrapping_add(1 << 32), temp)
        .0
        .map(|q| Wave { r: q.a, p: q.b });
    w
}
pub fn advance<const N: usize>(m: Medium, w: &mut Sea<N>, steps: usize) {
    for _ in 0..steps {
        m.step(w);
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    pub event: First,
    pub force: f64,
    pub min: f64,
    pub max: f64,
    pub shear: f64,
    pub power: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct History {
    pub initial: usize,
    pub first: Option<Report>,
    pub second: Option<Report>,
    pub gap: Option<usize>,
    pub floor: f64,
    pub old_gone: bool,
}
impl History {
    pub fn result<const N: usize>(self) -> &'static str {
        let Some(a) = self.first.map(|r| r.event) else {
            return "none";
        };
        if a.ties > 1 {
            return "tie1";
        }
        let Some(b) = self.second.map(|r| r.event) else {
            return "one";
        };
        if b.ties > 1 {
            return "tie2";
        }
        if self.initial > 0 {
            return "initial";
        }
        if distance::<N>(a.i, b.i) < 3 {
            return "near";
        }
        let Some(t) = self.gap else { return "no_gap" };
        if self.floor <= 0. {
            return "unresolved";
        }
        if b.at <= t {
            return "early";
        }
        if !self.old_gone {
            return "present";
        }
        if a.side == b.side {
            "repeat"
        } else {
            "opposite"
        }
    }
}

/// Retains precisely what the observer lacks, for scoring only.
#[derive(Clone, Copy, Debug)]
pub struct Audit<const N: usize> {
    pub history: History,
    pub screen: Screen<N>,
    low: [f64; N],
    high: [f64; N],
    quiet: usize,
    floor: f64,
}
impl<const N: usize> Default for Audit<N> {
    fn default() -> Self {
        Self {
            history: History::default(),
            screen: Screen::default(),
            low: [0.; N],
            high: [0.; N],
            quiet: 0,
            floor: f64::INFINITY,
        }
    }
}
impl<const N: usize> Audit<N> {
    /// Inspect the first sampled gap. A failed bound is never retried
    /// with a later, easier gap.
    pub fn needs_bound(&self) -> bool {
        self.quiet != 0 && self.history.gap.is_none() && self.history.second.is_none()
    }
    pub fn interval(&self, m: Medium, w: &mut Sea<N>, steps: usize) -> f64 {
        if !self.needs_bound() {
            advance(m, w, steps);
            return f64::INFINITY;
        }
        let mut lo = f64::INFINITY;
        for _ in 0..steps {
            m.inspect(w, |a, b| lo = lo.min(bound(a, b)));
        }
        lo
    }
    /// Supply the lower bound since the preceding observation, or infinity
    /// if that interval cannot be part of the first gap.
    pub fn observe(&mut self, t: usize, m: Medium, w: &Sea<N>, lo: f64) {
        self.screen.read(t, &w.line);
        let h = &mut self.history;
        if t == 0 {
            h.initial = self.screen.count;
        }
        if h.second.is_some() {
            return;
        }
        if h.first.is_some() && h.gap.is_none() {
            if self.screen.count == 0 {
                if self.quiet > 0 {
                    assert!(lo.is_finite());
                    self.floor = self.floor.min(lo);
                }
                self.quiet += 1;
                if self.quiet == GAP + 1 {
                    h.gap = Some(t);
                    h.floor = self.floor;
                }
            } else {
                self.quiet = 0;
                self.floor = f64::INFINITY;
            }
        }
        for (i, v) in self.screen.spot.iter().enumerate() {
            if v.run == 0 || v.run > READ + 1 {
                continue;
            }
            let f = w.local(i).force(m);
            if v.run == 1 {
                self.low[i] = f;
                self.high[i] = f;
            } else {
                self.low[i] = self.low[i].min(f);
                self.high[i] = self.high[i].max(f);
            }
        }
        if let Some(e) = self.screen.arrival(t, READ) {
            let p = if e.ties == 1 {
                let v = w.local(e.i);
                Report {
                    event: e,
                    force: v.force(m),
                    min: self.low[e.i],
                    max: self.high[e.i],
                    shear: v.shear(),
                    power: v.power(m),
                }
            } else {
                Report {
                    event: e,
                    ..Report::default()
                }
            };
            if let Some(a) = h.first {
                h.second = Some(p);
                h.old_gone = a.event.ties == 1 && !self.screen.spot[a.event.i].two;
            } else {
                h.first = Some(p);
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Balance {
    pub initial: f64,
    pub error: f64,
    pub violation: f64,
    sums: [f64; 6],
}
impl Balance {
    pub fn new<const N: usize>(w: &Sea<N>) -> Self {
        Self {
            initial: w.energy(),
            sums: w.sums(),
            error: 0.,
            violation: 0.,
        }
    }
    pub fn check<const N: usize>(&mut self, w: &Sea<N>, external: f64) {
        let e = (w.energy() - self.initial - external).abs();
        assert!(e < 5e-6 * (1. + self.initial), "energy error {e:e}");
        self.error = self.error.max(e);
        for (a, b) in self.sums.into_iter().zip(w.sums()) {
            let v = (a - b).abs();
            assert!(v < 1e-9);
            self.violation = self.violation.max(v);
        }
    }
}
pub fn observe<const N: usize>(
    m: Medium,
    mut w: Sea<N>,
    end: usize,
    mut visit: impl FnMut(usize, &Sea<N>, &Audit<N>),
) -> (History, Balance) {
    let mut audit = Audit::default();
    let mut bal = Balance::new(&w);
    let steps = substeps(m);
    for t in 0..=end {
        let lo = if t == 0 {
            f64::INFINITY
        } else {
            audit.interval(m, &mut w, steps)
        };
        bal.check(&w, 0.);
        audit.observe(t, m, &w, lo);
        visit(t, &w, &audit);
    }
    (audit.history, bal)
}
pub fn substeps(m: Medium) -> usize {
    let n = (1. / (m.dt() * READ as f64)).round() as usize;
    assert!((m.dt() * (n * READ) as f64 - 1.).abs() < 1e-14);
    n
}
