//! Post-step labels and preparation. A mark is one old MARK. A time
//! unit here spans 1/8 of the optical preparation's time unit.
use crate::{Chamber, Exchange, Head, Launch, Result, Setup, Totals, A, B, C, MARK};

pub fn optical() -> Result<f64> {
    Ok(Launch::prepare()?.bare / (8. * MARK))
}

/// A balanced sub-yield strain in A, a velocity in B, empty lines.
/// Both the strain and the kick are charged at the initial boundary.
pub fn poised(kick: f64, extension: f64) -> Setup {
    let mut s = Setup::default();
    let m = s.materials[A];
    s.heads[A].y = extension;
    s.heads[A].e = -m.spring * extension / m.shear;
    s.heads[B].v = kick;
    s
}

pub fn band(x: f64) -> i8 {
    if x >= 1. {
        1
    } else if x <= -1. {
        -1
    } else {
        0
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mark {
    pub now: i8,
    pub sign: i8,
    pub first: Option<usize>,
    pub lost: Option<usize>,
    pub back: Option<usize>,
    pub opposite: Option<usize>,
    pub entries: usize,
    pub last_sign: i8,
    pub last_exit: Option<usize>,
    pub peak: f64,
    pub dwell: usize,
}
impl Mark {
    pub fn see(&mut self, step: usize, x: f64) {
        self.peak = self.peak.max(x.abs());
        let next = band(x);
        if next != self.now {
            if next == 0 {
                self.lost.get_or_insert(step);
                self.last_exit = Some(step);
            } else {
                self.entries += 1;
                self.last_sign = next;
                if self.first.is_none() {
                    self.sign = next;
                    self.first = Some(step);
                } else if self.sign != next {
                    self.opposite.get_or_insert(step);
                } else if self.lost.is_some() {
                    self.back.get_or_insert(step);
                }
            }
            self.now = next;
        }
        if self.back.is_some() && self.now == self.sign {
            self.dwell += 1
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Record {
    pub hand: Mark,
    pub offset: Mark,
    pub flow: f64,
    pub dry: f64,
    pub drag: f64,
    pub loss: f64,
    pub work: f64,
    pub first_slide: Option<usize>,
    pub hottest: f64,
    pub peak_load: f64,
    pub last: Head,
}
impl Record {
    fn see(&mut self, t: usize, x: Head, capacity: f64, p: Option<Exchange>) {
        self.last = x;
        self.hand.see(t, x.y);
        self.offset.see(t, x.offset());
        self.hottest = self.hottest.max(x.skin / capacity);
        if let Some(c) = p {
            self.flow += c.flow_heat;
            self.dry += c.dry_heat;
            self.drag += c.drag_heat;
            self.loss += c.loss;
            self.work += c.work;
            self.peak_load = self.peak_load.max(c.force.abs() / c.limit);
            if c.slide != 0. {
                self.first_slide.get_or_insert(t);
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Window {
    pub high: f64,
    pub low: f64,
    pub work: f64,
    pub first_input: Option<usize>,
    pub before: f64,
    pub after: f64,
    pub at_back: Option<f64>,
}
impl Window {
    fn see(&mut self, t: usize, x: Head, p: Exchange, wave: f64, flight: [usize; 2], mark: Mark) {
        if wave != 0. {
            self.first_input.get_or_insert(t);
        }
        if t <= flight[0] {
            self.before = self.before.max(x.y.abs());
        } else if t <= 2 * flight[0].min(flight[1]) {
            self.high = self.high.max(x.y);
            self.low = self.low.min(x.y);
            self.work += p.work;
            if mark.back == Some(t) {
                self.at_back = Some(self.work)
            }
        } else {
            self.after = self.after.max(x.y.abs());
        }
    }
}
#[derive(Debug, Clone)]
pub struct Log {
    pub sites: [Record; 3],
    pub b: Window,
    pub initial: Totals,
    pub flight: [usize; 2],
    pub step: usize,
}
impl Log {
    pub fn new(w: &Chamber) -> Self {
        let mut l = Self {
            sites: [Record::default(); 3],
            b: Window::default(),
            initial: w.total(),
            flight: w.delay(),
            step: 0,
        };
        for ((r, x), m) in l.sites.iter_mut().zip(w.heads()).zip(w.materials()) {
            r.see(0, x, m.capacity, None)
        }
        l
    }
    pub fn observe(&mut self, w: &Chamber, s: &crate::Step) {
        self.step += 1;
        let heads = w.heads();
        for (((r, x), m), p) in self
            .sites
            .iter_mut()
            .zip(heads)
            .zip(w.materials())
            .zip(s.paid)
        {
            r.see(self.step, x, m.capacity, Some(p));
        }
        self.b.see(
            self.step,
            heads[B],
            s.paid[B],
            s.incoming[1] - s.incoming[2],
            self.flight,
            self.sites[B].hand,
        );
    }
    pub fn residual(&self, w: &Chamber) -> [f64; 4] {
        let end = w.total();
        let loss: f64 = self.sites.iter().map(|r| r.loss).sum();
        let heat: f64 = self.sites.iter().map(|r| r.flow + r.dry + r.drag).sum();
        let work: f64 = self.sites.iter().map(|r| r.work).sum();
        [
            end.mechanical - self.initial.mechanical + loss + heat,
            end.heat - self.initial.heat - heat,
            end.lines - self.initial.lines + work,
            end.invariant - self.initial.invariant,
        ]
    }
    pub fn check(&self, w: &Chamber) -> Result<()> {
        let limit = 1e-8 * (1. + self.initial.mechanical + self.initial.heat);
        if self.residual(w).into_iter().all(|r| r.abs() < limit) {
            Ok(())
        } else {
            Err("chamber ledger")
        }
    }
}
pub fn run(s: Setup, q: usize, until: usize) -> Result<(Chamber, Log)> {
    let mut w = Chamber::new(s, q)?;
    let mut l = Log::new(&w);
    for _ in 0..until {
        let p = w.advance()?;
        l.observe(&w, &p)
    }
    l.check(&w)?;
    Ok((w, l))
}

/// Work-free reversal of the orientation used to prepare a second run.
pub fn mirror(mut s: Setup) -> Setup {
    s.heads.swap(A, C);
    s.materials.swap(A, C);
    s.lengths.swap(0, 1);
    for x in [A, C] {
        s.heads[x].y = -s.heads[x].y;
        s.heads[x].e = -s.heads[x].e;
        s.heads[x].v = -s.heads[x].v;
    }
    s
}
