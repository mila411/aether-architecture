//! A one-way laboratory reader. Each step of the ordinary experiment
//! needs only Felt::step. The dates recorded here do not exist there.
use crate::{Felt, Layout, Packet, State, Step};
use aether_harp::{Result, Sum};

pub const MARK: f64 = 1e-5;
pub const SECTIONS: usize = 64;
pub const HORIZON: usize = 64;
#[derive(Debug, Default, Clone, Copy)]
pub struct Mark {
    pub start: usize,
    pub first: f64,
    pub high: f64,
    pub peak: usize,
    pub low: f64,
    pub leave: usize,
    pub entries: usize,
    pub last: usize,
    pub active: usize,
    pub pad: f64,
}
impl Mark {
    fn see(&mut self, j: usize, y: State) {
        let x = y.x[0];
        if x > self.high {
            self.high = x;
            self.peak = j
        }
        self.low = self.low.min(x);
        self.pad = self.pad.max(y.x[1].abs());
        if y.v != [0.; 2] {
            self.active = j;
        }
        if x.abs() >= MARK {
            if self.start == 0 {
                self.start = j;
                self.first = x;
            }
            if self.entries == 0 || self.last + 1 < j {
                self.entries += 1
            }
            self.last = j;
        } else if self.start != 0 && self.leave == 0 {
            self.leave = j
        }
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Record {
    pub marks: [Mark; 3],
    pub end: [State; 3],
    pub fixed: usize,
    pub near: usize,
    pub far: usize,
    pub first_stop: usize,
    pub former_reset: usize,
    pub common_rest: usize,
    pub common_blank: usize,
    pub first_sent: usize,
    pub first_arrival: usize,
    pub field: f64,
    pub source: f64,
    pub initial: f64,
    pub stored: f64,
    pub dry: f64,
    pub slip: f64,
    pub numerical: f64,
    pub removed: f64,
    pub sent: f64,
    pub initial_p: f64,
    pub final_p: f64,
    pub support: f64,
    pub residual: f64,
    pub drift: f64,
    pub local: f64,
    pub impulse: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Trial {
    pub layout: Layout,
    pub q: usize,
    pub speed: f64,
    pub packet: Option<Packet>,
}
impl Trial {
    pub fn rate(&self) -> usize {
        SECTIONS.saturating_mul(self.q)
    }
    pub fn new(layout: Layout, q: usize, speed: f64) -> Self {
        Self {
            layout,
            q,
            speed,
            packet: None,
        }
    }
    /// The ratio multiplies the shoe's dry-force limit. For abs(ratio)
    /// below one a packet alone cannot move even the unloaded shoe.
    pub fn tail(mut self, gap: usize, width: usize, ratio: f64) -> Self {
        self.packet = Some(Packet {
            gap: gap.saturating_mul(self.q),
            cells: width.saturating_mul(self.q),
            velocity: ratio * self.layout.sites[1].drag[1] / self.layout.branch.z,
        });
        self
    }
    pub fn make(&self) -> Result<Felt> {
        if !matches!(self.q, 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128 | 256) {
            return Err("invalid mechanical mesh");
        }
        Felt::new(self.layout, self.rate(), self.speed, self.packet)
    }
    pub fn run(&self) -> Result<Record> {
        self.observe(|_| 1., |_, _, _| {})
    }

    /// The copy filter acts *only* on the outgoing branch. An ordinary
    /// run has a constant unit transmission. The observer cannot see a
    /// clock, a copy filter, an energy ledger or an output mark.
    pub fn observe(
        &self,
        filter: impl Fn(usize) -> f64,
        mut visit: impl FnMut(usize, &Felt, &Step),
    ) -> Result<Record> {
        let mut world = self.make()?;
        let [start, initial_p] = world.totals();
        let mut r = Record {
            source: 0.5 * self.speed * self.speed,
            initial: start,
            initial_p,
            ..Record::default()
        };
        let mut total = [Sum::default(); 7];
        let rate = self.rate();
        let mut moved = false;
        let mut remote_moved = false;
        for j in 1..=HORIZON * rate {
            let step = world.intercept(filter(j))?;
            let sites = world.sites();
            if step.incoming[0] != 0. && r.near == 0 {
                r.near = j
            }
            if step.incoming[1] != 0. && r.far == 0 {
                r.far = j
            }
            if step.incoming[3] != 0. && r.first_arrival == 0 {
                r.first_arrival = j
            }
            if step.sent != 0. && r.first_sent == 0 {
                r.first_sent = j
            }
            moved |= sites[0] != State::default();
            remote_moved |= sites[1] != State::default();
            if moved && sites[0].v == [0.; 2] {
                if r.first_stop == 0 {
                    r.first_stop = j
                }
                if r.near == 0 && r.former_reset == 0 && sites[0] == State::default() {
                    r.former_reset = j
                }
                if r.near == 0 && remote_moved && sites[1].v == [0.; 2] {
                    if r.common_rest == 0 {
                        r.common_rest = j
                    }
                    if r.common_blank == 0 && sites[..2].iter().all(|y| y.x[0].abs() < MARK) {
                        r.common_blank = j
                    }
                }
            }
            for (m, &site) in r.marks.iter_mut().zip(sites.iter()) {
                m.see(j, site)
            }
            for p in &step.contact {
                total[0].add(p.dry);
                total[1].add(p.slip);
                total[2].add(p.numerical);
                r.local = r.local.max(p.residual.abs());
                r.impulse = r.impulse.max(p.impulse_error);
            }
            total[3].add(step.removed);
            total[4].add(step.support);
            total[5].add(self.layout.branch.z * step.sent.powi(2) / rate as f64);
            total[6].add(step.wave_work);
            r.local = r.local.max(step.error.abs());
            r.impulse = r.impulse.max(step.momentum_error.abs());
            visit(j, &world, &step);
            if j % rate == 0 && world.fixed() {
                r.fixed = j;
                break;
            }
        }
        r.end = world.sites();
        [
            r.dry,
            r.slip,
            r.numerical,
            r.removed,
            r.support,
            r.sent,
            r.drift,
        ] = total.map(Sum::get);
        [r.stored, r.final_p] = world.totals();
        r.field = world.field_energy();
        r.drift += start - r.source - r.field;
        r.residual = r.stored + r.dry + r.slip + r.numerical + r.removed - start;
        if !(r.residual.abs() < 1e-12
            && r.drift.abs() < 1e-12
            && (r.final_p + r.support - r.initial_p).abs() < 1e-12)
        {
            return Err("unbalanced trial");
        }
        Ok(r)
    }
}

/// Standard copies for a single pair of materials. The packet is
/// prepared at launch in its spatial position on the returning rail.
pub fn standard(name: &str, case: &str, q: usize, speed: f64) -> Result<Trial> {
    let d = crate::setups::setup(name)?;
    if name == "echo" && !matches!(case, "main" | "empty" | "reverse") {
        return Err("the echo experiment starts with empty lines");
    }
    let mut t = Trial::new(d, q, speed);
    let (gap, width, sign) = match name {
        "fork" => (240, 24, -0.875),
        "pair" => (192, 24, 0.75),
        _ => (192, 16, 0.75),
    };
    match case {
        "main" => (),
        "both" => t = t.tail(gap, width, sign),
        "opposite" => t = t.tail(gap, width, -sign),
        "later" => t = t.tail(288, width, sign),
        "tail" => {
            t.speed = 0.;
            t = t.tail(gap, width, sign)
        }
        "empty" => t.speed = 0.,
        "reverse" => t.speed = -speed,
        "mirror" => {
            t.speed = -speed;
            t = t.tail(gap, width, -sign);
        }
        _ => return Err("unknown preparation"),
    }
    Ok(t)
}

/// Retreat of the first positive lobe. The end belongs to the window.
/// Derive it once from the intact trial, never from an altered copy.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub peak: usize,
    pub blank: usize,
    pub flight: usize,
}
impl Window {
    pub fn new(t: Trial, r: &Record) -> Result<Self> {
        let b = r.marks[1];
        let flight = t.layout.branch_ticks(t.rate());
        if !(b.first > 0.
            && b.peak >= b.start
            && b.peak < b.leave
            && b.leave < flight
            && t.layout.tip.is_none())
        {
            return Err("no isolated positive retreat on this apparatus");
        }
        Ok(Self {
            peak: b.peak,
            blank: b.leave,
            flight,
        })
    }
    pub fn during(self, j: usize) -> bool {
        self.peak < j && j <= self.blank
    }
    pub fn factor(self, cut: Cut, j: usize) -> f64 {
        let w = self.during(j);
        let pass = match cut {
            Cut::Intact => true,
            Cut::Omit => !w,
            Cut::Keep => w || j > self.flight,
            Cut::Before => j <= self.peak || j > self.flight,
            Cut::After => j > self.blank,
            Cut::Flip if w => return -1.,
            Cut::Flip => true,
            Cut::Strict => w,
            Cut::None => false,
        };
        if pass {
            1.
        } else {
            0.
        }
    }
}

/// Interventions on a laboratory copy. Keep, Before and After restore
/// the path after the first flight. Strict and None never restore it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    Intact,
    Omit,
    Keep,
    Before,
    After,
    Flip,
    Strict,
    None,
}
impl Cut {
    pub const ALL: [Self; 8] = [
        Self::Intact,
        Self::Omit,
        Self::Keep,
        Self::Before,
        Self::After,
        Self::Flip,
        Self::Strict,
        Self::None,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Intact => "main",
            Self::Omit => "omit",
            Self::Keep => "keep",
            Self::Before => "before",
            Self::After => "after",
            Self::Flip => "flip",
            Self::Strict => "strict",
            Self::None => "mute",
        }
    }
}
