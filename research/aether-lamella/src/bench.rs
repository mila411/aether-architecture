//! After-the-step observations. Neither the labels nor the comparison
//! of the stations participates in the contact law.
use crate::{
    bridge::Receiver,
    rate,
    world::{Balance, Bound, Passage, Setup, World},
    Launch, Result, State, MARK,
};
use aether_harp::Sum;
use aether_stylus::bench::{band, Track};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Past {
    #[default]
    Mixed,
    Equal,
    Dark,
    Opposite,
    Reverse,
    Still,
}
impl Past {
    pub const ALL: [Self; 6] = [
        Self::Mixed,
        Self::Equal,
        Self::Dark,
        Self::Opposite,
        Self::Reverse,
        Self::Still,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Mixed => "mixed",
            Self::Equal => "equal",
            Self::Dark => "dark",
            Self::Opposite => "opposite",
            Self::Reverse => "reverse",
            Self::Still => "still",
        }
    }
    pub fn speeds(self, l: Launch) -> [f64; 3] {
        let Launch { bare: a, late: b } = l;
        match self {
            Self::Mixed => [a, a, b],
            Self::Equal => [a; 3],
            Self::Dark => [a, a, 0.],
            Self::Opposite => [a, a, -a],
            Self::Reverse => [-a, -a, -b],
            Self::Still => [0.; 3],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub tick: usize,
    pub s: [State; 3],
    pub r: Receiver,
    pub p: Passage,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SiteLog {
    pub hand: Track,
    pub detector: Track,
    pub initial_peak: f64,
    pub later_peak: f64,
    pub after_loss: f64,
    pub first_slip: usize,
    pub last_early: usize,
    pub renewed: usize,
    pub last_slip: usize,
    pub slip_distance: f64,
    pub signed_slip: f64,
}
fn date(slot: &mut usize, t: usize, condition: bool) {
    if *slot == 0 && condition {
        *slot = t
    }
}
impl SiteLog {
    fn add(&mut self, i: usize, split: usize, s: State, slip: f64) {
        let x = s.y[0];
        self.hand.see(i, x);
        self.detector.see(i, s.y[1]);
        if i < split {
            self.initial_peak = self.initial_peak.max(x.abs())
        } else {
            self.later_peak = self.later_peak.max(x.abs())
        }
        if self.hand.loss != 0 {
            self.after_loss = self.after_loss.max(x.abs())
        }
        if slip != 0. {
            date(&mut self.first_slip, i, true);
            if i < split {
                self.last_early = i
            } else {
                date(&mut self.renewed, i, true)
            }
            self.last_slip = i;
            self.slip_distance += slip.abs();
            self.signed_slip += slip;
        }
    }
    pub fn lost(self, split: usize) -> bool {
        self.hand.first > 0 && self.hand.loss > self.hand.first && self.hand.loss < split
    }
    pub fn blank(self, split: usize) -> bool {
        self.lost(split) && self.hand.entries == 1 && self.hand.now == 0
    }
    pub fn back(self, split: usize) -> bool {
        self.lost(split) && self.hand.again >= split
    }
}

#[derive(Clone, Debug, Default)]
pub struct Observation {
    pub until: usize,
    pub split: usize,
    /// Matched flight of the two measuring arms. Zero excludes a skewed pair.
    pub flight: usize,
    pub log: [SiteLog; 3],
    /// First differences at C including the completely elastic part.
    pub wave: usize,
    pub stretch: usize,
    pub core: usize,
    pub out: usize,
    pub hand: usize,
    pub peak_stretch: f64,
    pub peak_core: f64,
    pub peak_before: f64,
    pub detector_mismatches: usize,
    pub first_yield: usize,
    pub front: usize,
    pub paid: usize,
    pub receipt: usize,
    pub reply: usize,
    pub first_set: f64,
    pub first_sign: i8,
    pub peak_set: f64,
    pub peak_y: f64,
    /// Minimum input force reserve from the possible split to the first
    /// output slip. A nonpositive reserve does not certify a strict margin.
    pub reserve: f64,
    pub work_before: f64,
    pub peak_set_before: f64,
    pub peak_balance: f64,
    pub peak_impulse: f64,
}
impl Observation {
    pub fn preslip(&self) -> bool {
        self.flight > 0
            && self.wave >= self.split
            && self.out >= self.wave
            && self.front >= self.out + self.flight
            && self.paid >= self.front
            && self.receipt >= self.paid
            && self.reserve > 0.
            && (self.first_yield == 0 || self.first_yield > self.receipt)
    }
    pub fn untouched(&self) -> bool {
        self.preslip() && self.log[..2].iter().all(|s| s.last_early == 0)
    }
    pub fn split_return(&self) -> bool {
        let [a, b, _] = self.log;
        (a.blank(self.split) && b.back(self.split)) || (b.blank(self.split) && a.back(self.split))
    }
    pub fn both_blank(&self) -> bool {
        self.log[..2].iter().all(|s| s.blank(self.split))
    }
    fn add(&mut self, v: Sample, limit: f64) {
        let Sample { tick: i, s, r, p } = v;
        let [a, b, _] = s;
        let [u, w, _] = p.stations;
        let e = p.echo;
        let [y, z, _] = e.from;
        let [sy, sz, _] = e.to;
        let first = self.split;
        for (k, t) in p.stations.iter().enumerate() {
            self.log[k].add(i, first, s[k], t.c.slip[1]);
            if k < 2 {
                date(&mut self.first_yield, i, i >= first && t.c.moving());
                if i >= first && self.receipt == 0 {
                    self.reserve = self.reserve.min(limit - t.c.force[1].abs())
                }
            }
            self.peak_balance = self
                .peak_balance
                .max(t.a.error.abs())
                .max(t.b.error.abs())
                .max(t.c.residual.abs());
            self.peak_impulse = self
                .peak_impulse
                .max(t.a.force_error)
                .max(t.b.force_error)
                .max(t.c.impulse_error);
        }
        self.peak_balance = self.peak_balance.max(e.residual.abs());
        date(&mut self.wave, i, u.incident != w.incident);
        date(&mut self.stretch, i, a.elastic[1] != b.elastic[1]);
        date(&mut self.core, i, a.y[1] != b.y[1]);
        date(&mut self.out, i, u.c.pair_out != w.c.pair_out);
        date(&mut self.hand, i, a.y[0] != b.y[0]);
        date(&mut self.front, i, y != z);
        date(&mut self.paid, i, e.work > 0.);
        if e.slip != 0. && self.receipt == 0 {
            self.receipt = i;
            self.first_set = e.slip;
            self.first_sign = if e.slip > 0. { 1 } else { -1 };
        }
        // The reflected field differs from a locked differential pair
        // only when the two returning components depart from the swap.
        if sy != z || sz != y {
            date(&mut self.reply, i, true)
        }
        let de = (a.elastic[1] - b.elastic[1]).abs();
        self.peak_stretch = self.peak_stretch.max(de);
        self.peak_core = self.peak_core.max((a.y[1] - b.y[1]).abs());
        self.detector_mismatches += usize::from(band(a.y[1]) != band(b.y[1]));
        if i >= first && self.first_yield == 0 {
            self.peak_before = self.peak_before.max(de);
            self.work_before += e.work;
            self.peak_set_before = self.peak_set_before.max(r.permanent().abs());
        }
        self.peak_y = self.peak_y.max(r.y.abs());
        self.peak_set = self.peak_set.max(r.permanent().abs());
    }
}

/// Global energy, including terminal work that is internal to the world.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ledger {
    pub start: Balance,
    pub end: Balance,
    pub road_heat: f64,
    pub skin_heat: f64,
    pub viscous: f64,
    pub port: f64,
    pub numerical: f64,
    pub plastic_loss: f64,
    pub receiver_heat: f64,
    pub receiver_viscous: f64,
    pub receiver_loss: f64,
    pub sent: f64,
    pub paid: f64,
    pub energy_error: f64,
    pub momentum_error: f64,
    pub line_error: f64,
    pub load_error: f64,
}
#[derive(Debug, Clone, Default)]
pub struct Book([Sum; 11]);
impl Book {
    pub fn add(&mut self, p: Passage) {
        let b = &mut self.0;
        for r in p.stations {
            let c = r.c;
            b[0].add(r.a.dry + r.b.dry + c.heat[0]);
            b[1].add(c.heat[1]);
            b[2].add(c.viscous);
            b[3].add(r.a.slip + r.b.slip + c.terminal);
            b[4].add(r.a.numerical + r.b.numerical + c.inertia);
            b[5].add(c.return_loss);
            b[9].add(-c.pair_work);
        }
        b[6].add(p.echo.heat);
        b[7].add(p.echo.viscous);
        b[8].add(p.echo.loss);
        b[10].add(p.echo.work);
    }
    pub fn finish(self, start: Balance, end: Balance) -> Result<Ledger> {
        let amounts = self.0.map(Sum::get);
        let [road_heat, skin_heat, viscous, port, numerical, plastic_loss, receiver_heat, receiver_viscous, receiver_loss, sent, paid] =
            amounts;
        let energy_error = end.energy - start.energy + amounts[..9].iter().sum::<f64>();
        let momentum_error = end.momentum - start.momentum;
        let load_error = paid
            - ((end.receiver - start.receiver) + receiver_heat + receiver_viscous + receiver_loss);
        let line_error = sent - (paid + (end.arms - start.arms));
        if !(energy_error.abs() < 1e-14
            && momentum_error.abs() < 1e-12
            && load_error.abs() < 1e-16
            && line_error.abs() < 1e-16)
        {
            return Err("closed budget");
        }
        Ok(Ledger {
            start,
            end,
            road_heat,
            skin_heat,
            viscous,
            port,
            numerical,
            plastic_loss,
            receiver_heat,
            receiver_viscous,
            receiver_loss,
            sent,
            paid,
            energy_error,
            momentum_error,
            line_error,
            load_error,
        })
    }
}

#[derive(Clone, Debug)]
pub struct ResultRun {
    pub observed: Observation,
    pub end: [State; 3],
    pub receiver: Receiver,
    pub ledger: Ledger,
    pub bound: Bound,
}
impl ResultRun {
    pub fn fixed(&self, i: usize) -> bool {
        let x = self.end[i].y[0];
        (x.abs() - MARK).abs() > self.bound.hand_travel[i]
    }
    pub fn both_fixed(&self) -> bool {
        self.fixed(0) && self.fixed(1)
    }
    pub fn retained(&self) -> bool {
        self.receiver.permanent().abs() > self.bound.set_travel
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Trial {
    pub setup: Setup,
    pub past: Past,
    pub q: usize,
    pub duration: usize,
}
impl Default for Trial {
    fn default() -> Self {
        Self {
            setup: Setup::default(),
            past: Past::Mixed,
            q: 4,
            duration: 32,
        }
    }
}

#[derive(Clone, Debug)]
struct Meter {
    start: Balance,
    limit: f64,
    book: Book,
    seen: Observation,
}
impl Meter {
    fn new(w: &World, until: usize) -> Self {
        let [a, b] = w.lengths();
        let limit = w.material().limit[1];
        let seen = Observation {
            until,
            split: a + 3 * b + 1,
            reserve: limit,
            ..Observation::default()
        };
        Self {
            seen,
            start: w.total(),
            limit,
            book: Book::default(),
        }
    }
    fn step(&mut self, i: usize, w: &mut World) -> Result<Sample> {
        let p = w.advance()?;
        let v = Sample {
            tick: i,
            s: w.surfaces(),
            r: w.receiver(),
            p,
        };
        self.book.add(p);
        self.seen.add(v, self.limit);
        Ok(v)
    }
    fn finish(self, w: &World) -> Result<ResultRun> {
        let ledger = self.book.finish(self.start, w.total())?;
        let end = w.surfaces();
        for (a, s) in self.seen.log.iter().zip(end) {
            if (s.set() - a.signed_slip).abs() > 1e-14 {
                return Err("plastic ledger");
            }
        }
        Ok(ResultRun {
            observed: self.seen,
            end,
            receiver: w.receiver(),
            ledger,
            bound: w.bound(),
        })
    }
}
impl Trial {
    fn begin(self, l: Launch) -> Result<(World, Meter)> {
        if !(28..=1024).contains(&self.duration) {
            return Err("duration");
        }
        let w = World::new(self.setup, self.q, self.past.speeds(l))?;
        let mut m = Meter::new(&w, self.duration * rate(self.q)?);
        let [a, b, _] = self.setup.bridge.length;
        if a == b {
            m.seen.flight = self.q * a;
        }
        Ok((w, m))
    }
    pub fn run(self, l: Launch, mut see: impl FnMut(Sample)) -> Result<ResultRun> {
        let (mut w, mut m) = self.begin(l)?;
        for i in 1..=m.seen.until {
            see(m.step(i, &mut w)?)
        }
        m.finish(&w)
    }
    /// Keep both complete worlds advancing. The terminal is free on
    /// one copy and locked from birth on the other.
    pub fn compare(mut self, l: Launch, mut see: impl FnMut(Sample, Sample)) -> Result<Pair> {
        self.setup.bridge.locked = false;
        let (mut a, mut x) = self.begin(l)?;
        self.setup.bridge.locked = true;
        let (mut b, mut y) = self.begin(l)?;
        let (mut reaction, mut changed, mut different) = (0, 0, 0);
        let mut peak = 0_f64;
        for i in 1..=x.seen.until {
            let p = x.step(i, &mut a)?;
            let q = y.step(i, &mut b)?;
            for k in 0..2 {
                date(
                    &mut reaction,
                    i,
                    p.p.stations[k].incoming != q.p.stations[k].incoming,
                );
                date(&mut changed, i, p.s[k] != q.s[k]);
                date(&mut different, i, p.s[k].y[0] != q.s[k].y[0]);
                peak = peak.max((p.s[k].y[0] - q.s[k].y[0]).abs());
            }
            see(p, q)
        }
        let flight = self.setup.bridge.length[0].min(self.setup.bridge.length[1]) * self.q;
        if (reaction != 0 && (x.seen.reply == 0 || reaction < x.seen.reply + flight))
            || (changed != 0 && (reaction == 0 || changed < reaction))
        {
            return Err("reaction precedes its signal");
        }
        Ok(Pair {
            free: x.finish(&a)?,
            locked: y.finish(&b)?,
            reaction,
            changed,
            different,
            peak,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Pair {
    pub free: ResultRun,
    pub locked: ResultRun,
    pub reaction: usize,
    pub changed: usize,
    pub different: usize,
    pub peak: f64,
}
impl Pair {
    fn common_loss(&self) -> bool {
        let a = &self.free.observed;
        let b = &self.locked.observed;
        a.flight > 0
            && self.reaction >= b.split + 2 * a.flight
            && self.changed >= self.reaction
            && a.log[..2]
                .iter()
                .zip(&b.log[..2])
                .all(|(z, w)| (z.hand.first, z.hand.loss) == (w.hand.first, w.hand.loss))
    }
    pub fn prevented(&self) -> bool {
        self.common_loss() && self.locked.observed.split_return() && self.free.observed.both_blank()
    }
    pub fn induced(&self) -> bool {
        self.common_loss() && self.free.observed.split_return() && self.locked.observed.both_blank()
    }
}
