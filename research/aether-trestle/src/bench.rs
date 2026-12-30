//! Only the laboratory knows about marks, switches, dates and budgets.
use crate::{Launch, Layout, Site, Step, Trestle};
pub use aether_felt::bench::MARK;
pub use aether_felt::source::fresh;
use aether_harp::{Result, Sum};
pub use aether_witness::bench::History;

#[derive(Debug, Clone, Copy, Default)]
pub struct Reading {
    pub first: usize,
    pub signed: f64,
    pub blank: usize,
    pub entries: usize,
    pub peak: usize,
    pub high: f64,
    pub low: f64,
    pub last: usize,
    pub moved: usize,
}
pub fn sign(x: f64) -> i8 {
    if x >= MARK {
        1
    } else if x <= -MARK {
        -1
    } else {
        0
    }
}
impl Reading {
    pub fn see(&mut self, i: usize, s: Site) {
        let x = s.y[0];
        if x > self.high {
            self.high = x;
            self.peak = i
        }
        self.low = self.low.min(x);
        if s.sliding() {
            self.moved = i
        }
        if sign(x) != 0 {
            if self.first == 0 {
                self.first = i;
                self.signed = x
            }
            if self.last + 1 != i || self.last == 0 {
                self.entries += 1
            }
            self.last = i;
        } else if self.first > 0 && self.blank == 0 {
            self.blank = i
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Window {
    pub peak: usize,
    pub blank: usize,
}
impl Window {
    pub fn inside(self, t: usize) -> bool {
        self.peak < t && t <= self.blank
    }
    pub fn valid(self) -> bool {
        self.peak > 0 && self.peak < self.blank
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub enum Filter {
    #[default]
    Pass,
    Omit(Window),
    Only(Window),
    Invert(Window),
    Mute,
}
impl Filter {
    pub fn gain(self, t: usize) -> f64 {
        match self {
            Self::Pass => 1.,
            Self::Omit(w) => {
                if w.inside(t) {
                    0.
                } else {
                    1.
                }
            }
            Self::Only(w) => {
                if w.inside(t) {
                    1.
                } else {
                    0.
                }
            }
            Self::Invert(w) => {
                if w.inside(t) {
                    -1.
                } else {
                    1.
                }
            }
            Self::Mute => 0.,
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Trial {
    pub layout: Layout,
    pub launch: Launch,
    pub q: usize,
    pub release: usize,
    pub lift: usize,
    pub duration: usize,
    pub filter: Filter,
}
impl Trial {
    pub fn closed(d: Layout, q: usize, speed: f64) -> Self {
        let release = if d.direct.is_some() && q <= 256 && d.primary.iter().all(|s| s.units <= 512)
        {
            d.approach(64 * q) + 4 * q
        } else {
            0
        };
        Self {
            layout: d,
            q,
            release,
            lift: 0,
            launch: Launch {
                speed,
                ..Launch::default()
            },
            duration: 64,
            filter: Filter::Pass,
        }
    }
    pub fn rate(self) -> usize {
        self.q.saturating_mul(64)
    }
    pub fn world(self) -> Result<Trestle> {
        if !matches!(self.q, 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128 | 256)
            || !(1..=4096).contains(&self.duration)
        {
            return Err("invalid trial");
        }
        Trestle::new(self.layout, self.rate(), self.launch)
    }
    pub fn advance(self, w: &mut Trestle, i: usize) -> Result<Step> {
        if self.release == i {
            w.release()?
        }
        if self.lift == i {
            w.lift()?
        }
        w.intercept(self.filter.gain(i))
    }
    pub fn record(self, mut see: impl FnMut(usize, &Trestle, &Step)) -> Result<(Trestle, Report)> {
        let mut w = self.world()?;
        let mut r = Report {
            initial: w.totals(),
            ..Report::default()
        };
        let mut accounts = [Sum::default(); 5];
        for i in 1..=self.rate() * self.duration {
            let t = self.advance(&mut w, i)?;
            let s = w.sites();
            let b = s[1].y[0];
            if r.win.blank == 0 && b > r.read[1].high {
                r.win.peak = i
            }
            for (read, site) in r.read.iter_mut().zip(s) {
                read.see(i, site)
            }
            r.win.blank = r.read[1].blank;
            for (n, v) in
                accounts
                    .iter_mut()
                    .zip([t.dry(), t.slip(), t.numerical(), t.removed, t.diverted])
            {
                n.add(v)
            }
            for f in t.flow {
                r.force = r.force.max(f.force_error);
                r.error = r.error.max(f.error.abs())
            }
            for (j, a) in [
                t.flow[1].out[1],
                t.terminal,
                t.sent,
                t.incoming[2][2],
                t.incoming[2][0],
            ]
            .into_iter()
            .enumerate()
            {
                if r.dates[j] == 0 && a != 0. {
                    r.dates[j] = i
                }
            }
            see(i, &w, &t)
        }
        r.end = w.sites();
        r.bills = accounts.map(|s| s.get());
        r.final_totals = w.totals();
        r.check()?;
        Ok((w, r))
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Report {
    pub initial: [f64; 2],
    pub final_totals: [f64; 2],
    pub bills: [f64; 5],
    pub win: Window,
    pub read: [Reading; 3],
    pub dates: [usize; 5],
    pub end: [Site; 3],
    pub force: f64,
    pub error: f64,
}
impl Report {
    pub fn balance(&self) -> [f64; 2] {
        [
            self.final_totals[0] + self.bills[..4].iter().sum::<f64>() - self.initial[0],
            self.final_totals[1] + self.bills[4] - self.initial[1],
        ]
    }
    pub fn check(&self) -> Result<()> {
        let [e, p] = self.balance();
        if !(e.abs() <= 1e-14 && p.abs() <= 1e-12) {
            return Err("global budget");
        }
        Ok(())
    }
}
