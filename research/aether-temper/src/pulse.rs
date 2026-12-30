//! A single optical preparation, empty contacts, one counterfactual.
//! The free world has no intervention. In its twin only A's flow rate
//! changes, with exactly the same temperature and line contents.
use crate::{
    bench::{poised, Log},
    Chamber, Head, Material, Result, Setup, A, B, C,
};

#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub origin: usize,
    pub speed: f64,
    pub flight: usize,
    pub z: f64,
    pub rate: f64,
    pub spring: f64,
    pub drag: f64,
    pub cap: f64,
}
impl Pulse {
    pub fn setup(self) -> Result<Setup> {
        if !matches!(self.origin, A | B) || !(1..=64).contains(&self.flight) {
            return Err("pulse preparation");
        }
        let mut s = poised(0., 0.);
        s.heads[self.origin].v = self.speed;
        s.z = self.z;
        s.lengths = [self.flight * 64; 2];
        s.materials[A].rate = self.rate;
        let b = &mut s.materials[B];
        b.spring = self.spring;
        b.drag = self.drag;
        b.limit = self.cap;
        Ok(s)
    }
    /// At B's launch, arrest the copy just before its wave reaches A.
    /// At A's launch, arrest the copy before the first round trip.
    pub fn compare(self, q: usize, duration: usize) -> Result<Twins> {
        let hz = aether_lamella::rate(q)?;
        let split = if self.origin == B { 1 } else { 2 };
        compare(
            self.setup()?,
            q,
            hz * split * self.flight,
            hz.checked_mul(duration).ok_or("duration")?,
        )
    }
}

pub struct Twins {
    pub fork: usize,
    pub at_cut: [Head; 3],
    pub charged: [f64; 2],
    pub relaxed: [f64; 2],
    pub arrival: usize,
    pub first_out: Option<usize>,
    pub first_in: Option<usize>,
    pub first_change: Option<usize>,
    pub live: Log,
    pub held: Log,
    pub peaks: [f64; 2],
    pub crossing_work: [f64; 2],
    pub residual: [f64; 4],
}

impl Twins {
    /// A return after one clean loss vs no further mark of either sign.
    pub fn verdict(&self) -> i8 {
        let a = self.live.sites[B].hand;
        let b = self.held.sites[B].hand;
        if a.first.is_none()
            || a.first != b.first
            || a.lost != b.lost
            || a.lost.is_none_or(|t| t >= self.arrival)
        {
            return 0;
        }
        let Some(change) = self.first_change else {
            return 0;
        };
        let restored = |m: crate::bench::Mark| {
            m.back
                .is_some_and(|t| t >= change && m.opposite.is_none_or(|u| u > t))
        };
        if restored(a) && b.entries == 1 {
            1
        } else if restored(b) && a.entries == 1 {
            -1
        } else {
            0
        }
    }
}

pub fn compare(s: Setup, q: usize, fork: usize, until: usize) -> Result<Twins> {
    if fork >= until || until > 100_000_000 {
        return Err("fork must precede end");
    }
    let mut free = Chamber::new(s, q)?;
    let mut live = Log::new(&free);
    for _ in 0..fork {
        let step = free.advance()?;
        live.observe(&free, &step);
    }
    let at_cut = free.heads();
    let state = free.total();
    let charged = [state.mechanical, state.heat];
    let mut relaxed = [0.; 2];
    let mut stop = free.arrest_a();
    let mut held = live.clone();
    let arrival = fork + live.flight[0] + 1;
    let (mut first_out, mut first_in, mut first_change) = (None, None, None);
    let mut peaks = [0.0_f64; 2];
    let mut work = [0.; 2];
    let mut crossing_work = [0.; 2];
    for t in fork + 1..=until {
        let a = free.advance()?;
        let b = stop.advance()?;
        live.observe(&free, &a);
        held.observe(&stop, &b);
        relaxed[0] += a.paid[A].flow_heat;
        relaxed[1] += b.paid[A].flow_heat;
        if a.outgoing[0] != b.outgoing[0] {
            first_out.get_or_insert(t);
        }
        if a.incoming[1] != b.incoming[1] {
            first_in.get_or_insert(t);
        }
        if free.heads()[B] != stop.heads()[B] {
            first_change.get_or_insert(t);
        }
        if t >= arrival {
            for (i, (record, c)) in [(live.sites[B], a.paid[B]), (held.sites[B], b.paid[B])]
                .into_iter()
                .enumerate()
            {
                peaks[i] = peaks[i].max(record.last.y * f64::from(record.hand.sign));
                work[i] += c.work;
                if record.hand.back == Some(t) {
                    crossing_work[i] = work[i]
                }
            }
        }
    }
    if first_in
        != first_out
            .map(|t| t + live.flight[0])
            .filter(|t| *t <= until)
        || first_change.is_some_and(|t| first_in.is_none_or(|i| i > t))
    {
        return Err("changed destination before arrival");
    }
    live.check(&free)?;
    held.check(&stop)?;
    let a = live.residual(&free);
    let b = held.residual(&stop);
    let residual = std::array::from_fn(|i| a[i].abs().max(b[i].abs()));
    Ok(Twins {
        at_cut,
        charged,
        relaxed,
        fork,
        arrival,
        first_out,
        first_in,
        first_change,
        live,
        held,
        peaks,
        crossing_work,
        residual,
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Ends {
    pub mass: f64,
    pub rate: f64,
    pub z: f64,
    pub spring_b: f64,
    pub rate_b: f64,
}
impl Default for Ends {
    fn default() -> Self {
        Self {
            mass: 0.5,
            rate: 4.,
            z: 3.,
            spring_b: 1.,
            rate_b: 0.5,
        }
    }
}
impl Ends {
    pub fn setup(self, speed: f64) -> Setup {
        let mut s = poised(speed, 0.);
        s.z = self.z;
        for i in [A, C] {
            s.materials[i] = Material {
                mass: self.mass,
                spring: 0.125,
                drag: 0.0625,
                rate: self.rate,
                ..Material::default()
            };
        }
        s.materials[B].spring = self.spring_b;
        s.materials[B].rate = self.rate_b;
        s
    }
}
