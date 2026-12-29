//! Laboratory only. No data from this module is an input to the material.
use crate::{
    Coil, Geometry, Inventory, Opening, Reading, Result, Setup, Sum, Vector, C, SOURCE_MASS,
};

/// The narrow entrance in the positive experiment. See the exploratory plan.
pub fn narrow() -> Opening {
    Opening {
        clearance: 0.012,
        edge: 0.002,
    }
}

pub fn source_price(e: f64) -> f64 {
    e + e * e / (2. * SOURCE_MASS * C * C)
}

#[derive(Debug, Clone, Default)]
pub struct Passage {
    pub start: usize,
    pub end: usize,
    total: Sum,
    first: Sum,
    second: Sum,
}
impl Passage {
    pub fn energy(&self) -> f64 {
        self.total.get()
    }
    /// Centroid of interval centres relative to the first lit tick.
    pub fn mean(&self) -> f64 {
        self.first.get() / self.energy()
    }
    pub fn variance(&self) -> f64 {
        (self.second.get() / self.energy() - self.mean().powi(2)).max(0.)
    }
}

fn observe(v: &mut Vec<Passage>, tick: usize, e: f64) {
    if e == 0. {
        return;
    }
    if v.last().is_none_or(|p| p.end != tick) {
        v.push(Passage {
            start: tick,
            ..Passage::default()
        });
    }
    let p = v.last_mut().unwrap();
    let t = (tick - p.start) as f64 + 0.5;
    p.total.add(e);
    p.first.add(e * t);
    p.second.add(e * t * t);
    p.end = tick + 1;
}

/// One uninterrupted episode of nonzero work. Coordinates are observations,
/// never thresholds for starting or stopping a payment.
#[derive(Clone, Debug, Default)]
pub struct Mark {
    pub start: usize,
    pub end: usize,
    pub sites: usize,
    pub impulse: Sum,
    pub absolute: Sum,
    pub work: Sum,
    pub core: Sum,
    pub middle: [Sum; 2],
    pub moment: Sum,
    pub peak_density: f64,
}

impl Mark {
    pub fn centre(&self) -> f64 {
        self.moment.get() / self.work.get()
    }
    pub fn sign(&self) -> i32 {
        let j = self.impulse.get();
        i32::from(j > 0.) - i32::from(j < 0.)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Marks {
    pub whole: Vec<Mark>,
    /// Individual central cells have their own clocks of activity.
    pub middle: [Vec<Mark>; 2],
}

fn deposit(v: &mut Vec<Mark>, tick: usize, n: usize, i: usize, j: f64, w: f64) {
    if v.last().is_none_or(|m| m.end < tick) {
        v.push(Mark {
            start: tick,
            ..Mark::default()
        })
    }
    let m = v.last_mut().unwrap();
    m.end = tick + 1;
    m.sites += 1;
    m.impulse.add(j);
    m.absolute.add(j.abs());
    m.work.add(w);
    m.peak_density = m.peak_density.max(w * (n * n) as f64);
    let x = (i as f64 + 0.5 - n as f64) / n as f64;
    m.moment.add(w * x);
    if x.abs() < 0.125 {
        m.core.add(w)
    }
    if i == n - 1 || i == n {
        m.middle[i + 1 - n].add(w)
    }
}

fn completed(v: &[Mark], through: usize) -> usize {
    v.len() - usize::from(v.last().is_some_and(|m| m.end == through))
}
impl Marks {
    pub fn closed(&self, tick: usize) -> usize {
        completed(&self.whole, tick)
    }
    pub fn closed_middle(&self, tick: usize) -> [usize; 2] {
        self.middle.each_ref().map(|r| completed(r, tick))
    }
    /// A spatial reading of the first two completed, opposite pushes.
    /// It knows neither the arm lengths nor the motion of the guides.
    pub fn estimate(&self, tick: usize) -> Option<f64> {
        if self.closed(tick) < 2 {
            return None;
        }
        let a = &self.whole[0];
        let b = &self.whole[1];
        read_centres((a.centre(), a.impulse.get()), (b.centre(), b.impulse.get()))
    }
}

/// Two spatial centroids and signed impulses. The calibration comes
/// from the resting circumference and acoustic speed of the strip.
pub fn read_centres((x, a): (f64, f64), (y, b): (f64, f64)) -> Option<f64> {
    (a > 0. && b < 0.).then_some(4. + (y - x) * 0.5)
}

#[derive(Debug, Clone, Default)]
pub struct Balance {
    pub work: Sum,
    pub rounded_away: Sum,
    pub emitted: [Sum; 2],
    pub tap: [Sum; 2],
    pub miss: [Sum; 2],
    pub transverse: [Sum; 2],
    pub caught: f64,
    pub caught_p: Vector,
    pub caught_horizontal: [f64; 2],
    pub de: f64,
    pub dp: f64,
    pub dx: f64,
    pub route_error: f64,
}
impl Balance {
    pub fn crossing(&self) -> f64 {
        self.transverse[0].get() + self.transverse[1].get()
    }
    pub fn spent(&self) -> f64 {
        self.work.get() + self.escape() + self.caught
    }
    pub fn escaped(&self, i: usize) -> f64 {
        self.tap[i].get() + self.miss[i].get()
    }
    pub fn escape(&self) -> f64 {
        self.escaped(0) + self.escaped(1)
    }
    pub fn outside_p(&self) -> Vector {
        self.caught_p + Vector::Z * ((self.escaped(1) - self.escaped(0)) / C)
    }
    /// Independent checks at arbitrary cuts, including mid-turn and
    /// mid-transit. Each steering body owns a different boundary term.
    pub fn audit(&mut self, setup: Setup, s: Inventory) -> Result<()> {
        let de = (self.spent() + s.energy() - setup.dose).abs();
        let dp = (s.momentum() + self.outside_p() - Vector::Z * (setup.dose / C)).peak();
        let dx = (s.width - (8. + s.slip[1] - s.slip[0])).abs();
        let mut route = [0.; 2];
        for (i, v) in route.iter_mut().enumerate() {
            let u = self.crossing() - s.crossing[1 - i] - self.caught_horizontal[1 - i];
            *v = (C * (s.steering[i].x + s.bend_p[i].x) + if i == 0 { u } else { -u }).abs();
        }
        if !(de <= 3e-11 * setup.dose
            && dp <= 3e-11 * setup.dose
            && dx <= 1e-10 * s.width
            && route
                .iter()
                .all(|v| *v <= 3e-10 * (setup.dose + self.crossing())))
        {
            return Err("unbalanced energy, momentum, transverse flight or width");
        }
        self.de = self.de.max(de);
        self.dp = self.dp.max(dp);
        self.dx = self.dx.max(dx);
        self.route_error = self.route_error.max(route[0]).max(route[1]);
        Ok(())
    }
}

/// Bound on integrated energy between guides, evaluated on complete
/// trips from rest with no horizontal interceptions.
pub fn limit(s: Setup) -> Option<f64> {
    (s.geometry != Geometry::Fixed)
        .then(|| C * (2. * s.dose / (1. / s.masses[0] + 1. / s.masses[1])).sqrt())
}

#[derive(Clone, Debug)]
pub struct Bench {
    pub setup: Setup,
    world: Coil,
    pub tick: usize,
    pub balance: Balance,
    pub visits: [Vec<Passage>; 2],
    pub marks: Marks,
    pub first_escape: Option<usize>,
    pub last_escape: Option<usize>,
    /// Last exclusive time of any local nonzero transfer.
    pub last_active: usize,
    pub dark_since: Option<usize>,
}

impl Bench {
    pub fn new(setup: Setup) -> Result<Self> {
        let world = Coil::new(setup)?;
        let mut balance = Balance::default();
        balance.audit(setup, world.inventory())?;
        Ok(Self {
            setup,
            world,
            tick: 0,
            balance,
            visits: Default::default(),
            marks: Default::default(),
            first_escape: None,
            last_escape: None,
            last_active: 0,
            dark_since: None,
        })
    }
    pub fn world(&self) -> &Coil {
        &self.world
    }
    pub fn intercept(&mut self) -> Result<()> {
        let before = self.world.inventory();
        let (e, p) = self.world.intercept()?;
        self.dark_since = Some(self.tick);
        self.balance.caught = e;
        self.balance.caught_p = p;
        self.balance.caught_horizontal = before.crossing;
        self.audit()?;
        Ok(())
    }

    pub fn audit(&mut self) -> Result<Inventory> {
        let s = self.world.inventory();
        self.balance.audit(self.setup, s)?;
        Ok(s)
    }

    pub fn ended(&self) -> bool {
        self.dark_since
            .is_some_and(|dark| self.tick - dark.max(self.last_active) >= 16 * self.setup.n)
    }
    pub fn count(&self) -> usize {
        self.marks.closed(self.tick)
    }
    pub fn visits(&self) -> usize {
        self.visits.iter().map(Vec::len).sum()
    }
    pub fn step(&mut self) -> Result<Reading> {
        let r = self.world.step()?;
        self.balance.rounded_away.add(r.rounded_away.get());
        let n = self.setup.n;
        for i in 0..2 {
            observe(&mut self.visits[i], self.tick, r.incoming[i]);
            self.balance.transverse[i].add(r.transverse[i]);
            self.balance.emitted[i].add(r.emitted[i]);
            if !r.escaped[i].is_empty() || !r.missed[i].is_empty() {
                self.first_escape.get_or_insert(self.tick);
                self.last_escape = Some(self.tick);
            }
            for &e in &r.escaped[i] {
                self.balance.tap[i].add(e)
            }
            for &e in &r.missed[i] {
                self.balance.miss[i].add(e)
            }
        }
        let mut active = false;
        for (i, &(j, w)) in r.band.iter().enumerate() {
            if j != 0. {
                if w <= 0. {
                    return Err("unresolved transfer");
                }
                active = true;
                self.balance.work.add(w);
                deposit(&mut self.marks.whole, self.tick, n, i, j, w);
                if i == n - 1 || i == n {
                    deposit(&mut self.marks.middle[i + 1 - n], self.tick, n, i, j, w);
                }
            }
        }
        self.tick += 1;
        if active {
            self.last_active = self.tick;
        }
        // After the last light exits, a whole acoustic period with no
        // transfer returns both skins to an identical lattice state.
        if self.last_escape == Some(self.tick - 1) && self.world.inventory().light() == 0. {
            self.dark_since = Some(self.tick);
        }
        Ok(r)
    }
    pub fn through(&mut self, tick: usize) -> Result<Inventory> {
        if tick < self.tick {
            return Err("backward laboratory cut");
        }
        while self.tick < tick {
            self.step()?;
        }
        self.audit()
    }
}

impl Bench {
    /// Test the *next* whole acoustic period on a private copy. A zero
    /// impulse throughout and identical final characteristics imply
    /// no later work. The two unloaded guides may continue to coast.
    pub fn quiet_period(&self) -> Result<Option<f64>> {
        if self.world.inventory().light() != 0. {
            return Ok(None);
        }
        let n = self.setup.n;
        let mut copy = self.world.clone();
        let mut peak = 0_f64;
        for _ in 0..16 * n {
            let [front, back] = copy.skins();
            for i in 7 * n..9 * n {
                peak = peak.max((front.speed(i) - back.speed(i)).abs());
            }
            if copy.step()?.band.iter().any(|(j, _)| *j != 0.) {
                return Ok(None);
            }
        }
        for (a, b) in copy.skins().iter().zip(self.world.skins()) {
            let (x, y) = a.waves();
            let (z, w) = b.waves();
            if x.iter()
                .chain(y)
                .zip(z.iter().chain(w))
                .any(|(l, r)| l.to_bits() != r.to_bits())
            {
                return Err("elastic characteristics failed to close");
            }
        }
        Ok(Some(peak))
    }
}
