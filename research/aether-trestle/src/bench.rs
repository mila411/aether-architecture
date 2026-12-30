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
    pub direct_filter: Filter,
    pub feedback: Filter,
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
            direct_filter: Filter::Pass,
            feedback: Filter::Pass,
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
        w.intercept_return(
            self.filter.gain(i),
            self.direct_filter.gain(i),
            self.feedback.gain(i),
        )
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
    /// The first positive retreat. Use its dates on laboratory copies.
    pub win: Window,
    pub read: [Reading; 3],
    /// First nonzero samples. These are arrival times only at zero drift.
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

/// Presets for a single external preparation. Filters belong to laboratory copies.
pub const CASES: &[&str] = &[
    "initial",
    "cut",
    "omit",
    "only",
    "flip",
    "reverse",
    "balanced",
    "absent",
    "split",
    "attached",
    "direct",
    "fed",
    "silent",
    "floating",
    "joined",
    "separated",
    "detached",
    "damped",
    "blocked",
    "zero",
    "inverted",
];

/// A second pass changes the ruler friction by 1/16 of a mark in
/// force units. Some presets deliberately interrupt one traversal.
pub const RETURNS: &[&str] = &[
    "round",
    "no_return",
    "negative_return",
    "bridge",
    "two_lines",
    "drop",
    "quiet_line",
    "line_alone",
    "opposite",
    "no_retreat",
];
/// The two suspended masses at C can follow the foot in common.
pub const COMMON: &[&str] = &[
    "level",
    "level_cut",
    "level_omit",
    "level_only",
    "level_split",
    "tilt",
    "tilt_cut",
];
/// Construct just the physical setting. The only timed operations in
/// cut are two releases. Both occur during the first flight from B.
pub fn preset(name: &str, q: usize, speed: f64) -> Result<Trial> {
    if COMMON.contains(&name) {
        let parent = match name {
            "level_split" => "split",
            "level_cut" | "tilt_cut" => "cut",
            "level_only" => "only",
            "level_omit" => "omit",
            _ => "round",
        };
        let mut t = preset(parent, q, speed)?;
        let c = &mut t.layout.mounts[2].pair;
        c.mass = [0.03125; 2];
        c.spring = [0.0625; 2];
        c.drag = [0.75 * MARK; 2];
        if matches!(name, "tilt" | "tilt_cut") {
            c.mass[1] *= 1.05
        }
        return Ok(t);
    }
    if RETURNS.contains(&name) {
        return rebound(name, q, speed);
    }
    if !CASES.contains(&name) || !matches!(q, 2 | 4 | 8 | 16 | 32 | 64 | 128) {
        return Err("unknown case or mesh");
    }
    let mut d = if name == "initial" {
        crate::materials::initial()
    } else {
        crate::materials::selected()
    };
    let passive = matches!(
        name,
        "floating"
            | "joined"
            | "separated"
            | "detached"
            | "damped"
            | "blocked"
            | "zero"
            | "inverted"
    );
    if passive {
        d.mounts[2].pair.drag[1] = 2e-5
    }
    if matches!(
        name,
        "absent" | "floating" | "detached" | "inverted" | "zero"
    ) {
        d.direct = None
    }
    if matches!(name, "split" | "direct" | "separated" | "detached") {
        d.shared = false
    }
    let mut t = Trial::closed(d, q, speed);
    if !matches!(name, "initial" | "fed") && !passive {
        t.lift = d.approach(t.rate()) + 12 * q
    }
    if matches!(
        name,
        "attached" | "direct" | "silent" | "joined" | "separated" | "damped"
    ) {
        t.release = 0
    }
    if matches!(name, "reverse" | "inverted") {
        t.launch.speed *= -1.
    }
    if name == "zero" {
        t.launch.speed = 0.
    }
    if name == "balanced" {
        t.launch.balance = true
    }
    if matches!(name, "silent" | "damped") {
        t.direct_filter = Filter::Omit(Window {
            peak: 0,
            blank: 8 * t.rate(),
        })
    }
    if matches!(name, "omit" | "only" | "flip") {
        let mut source = t;
        source.duration = 9;
        if speed == 0. {
            return Err("no first retreat");
        }
        source.launch.speed = speed.abs();
        let (_, r) = source.record(|_, _, _| {})?;
        if !(r.win.valid() && r.read[1].signed > 0. && r.win.blank < d.flight(t.rate())) {
            return Err("no eligible positive retreat");
        }
        t.filter = match name {
            "omit" => Filter::Omit(r.win),
            "only" => Filter::Only(r.win),
            _ => Filter::Invert(r.win),
        }
    }
    Ok(t)
}
pub fn other(mut s: Site) -> Site {
    s.y[0] = s.gap();
    s
}

fn rebound(name: &str, q: usize, speed: f64) -> Result<Trial> {
    let parent = match name {
        "two_lines" => "joined",
        "drop" => "blocked",
        "quiet_line" => "damped",
        "line_alone" => "separated",
        "opposite" => "inverted",
        _ => "floating",
    };
    let mut t = preset(parent, q, speed)?;
    t.layout.mounts[2].pair.drag[1] = 1.9375e-5;
    let first = Window {
        peak: 0,
        blank: t.rate() * 16,
    };
    if name == "no_return" {
        t.feedback = Filter::Omit(first)
    }
    if name == "negative_return" {
        t.feedback = Filter::Invert(first)
    }
    if name == "bridge" {
        // Excise the first secondary pulse, not the first arrival.
        t.filter = Filter::Omit(Window {
            peak: 18 * t.rate() + 40 * q,
            blank: 21 * t.rate(),
        });
    }
    if name == "no_retreat" {
        let mut s = t;
        s.duration = 9;
        s.launch.speed = speed.abs();
        let (_, r) = s.record(|_, _, _| {})?;
        if !(r.win.valid() && r.read[1].signed > 0. && r.win.blank < t.layout.flight(t.rate())) {
            return Err("no eligible positive retreat");
        }
        t.filter = Filter::Omit(r.win)
    }
    Ok(t)
}
