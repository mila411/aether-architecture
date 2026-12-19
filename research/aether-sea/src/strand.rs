//! A one-dimensional material loop. The *order* of neighbours is fixed,
//! their positions and distances are dynamical. Each pair owns its next
//! impulse. A particle stores two remaining durations and no epoch. There
//! is no global time, event heap, end time, or readout in [Strand].
//!
//! This is a longitudinal reduction with the same [Turn] and shear law,
//! not a replacement for 2D pressure, gravity or curl. See [Strand::meet].
//!
//! ```
//! use aether_sea::{Law, Turn, strand::{Cadence, Strand}};
//! let mut ring = Strand::new(Law::default(), 1.5, &[1.; 8],
//!     Cadence { max: 0.05, seed: Some(211) }, |_| (0.3, Turn::default()))?;
//! let edge = (0..8).find(|&i| ring.ready(i)).unwrap();
//! let event = ring.meet(edge)?;
//! assert!(event.elapsed[0] > 0. && event.length > 0.);
//! # Ok::<(), &'static str>(())
//! ```
use crate::{dot, motion, prepare, Law, Result, Turn, Vector};
use std::collections::VecDeque;
mod audit;
mod relays;
pub use audit::Audit;

/// The seed selects independent, changing intervals. None is a control
/// in which all interactions use the same fixed interval.
#[derive(Clone, Copy, Debug)]
pub struct Cadence {
    pub max: f64,
    pub seed: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bond {
    rest: f64,
    natural: Vector,
    // Durations of one bond unit measured locally at the two ends.
    rates: [f64; 2],
    started: bool,
    interval: f64,
    max: f64,
    seed: Option<u64>,
}

impl Bond {
    fn draw(&mut self) -> f64 {
        self.interval = self.max
            * self
                .seed
                .as_mut()
                .map_or(1., |s| 0.8 + 0.4 * prepare::draw(s));
        self.interval
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Particle {
    x: f64,
    speed: f64,
    mass: f64,
    state: Turn,
    // Incoming and outgoing bond, in this particle's own durations.
    waits: [f64; 2],
}

impl Particle {
    fn first(&self, left: usize, right: usize) -> usize {
        if self.waits[0] < self.waits[1] || (self.waits[0] == self.waits[1] && left < right) {
            left
        } else {
            right
        }
    }

    fn fly(&mut self, side: usize, next: f64, law: Law) -> f64 {
        let elapsed = self.waits[side];
        self.waits[1 - side] -= elapsed;
        self.waits[side] = next;
        self.x += elapsed * self.speed;
        self.state.flight(law, elapsed) * self.mass
    }
    fn check(&self) -> Result {
        if !self.x.is_finite() || !self.speed.is_finite() {
            return Err("invalid motion on the strand");
        }
        self.state.validate()
    }
}

/// Only the two positions at a meeting are mutually simultaneous.
/// `left` is unwrapped. Add `length` for the unwrapped right position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meeting {
    pub edge: usize,
    pub left: f64,
    pub length: f64,
    pub state: [Turn; 2],
    /// Time spent in free flight by each participant since its own last contact.
    pub elapsed: [f64; 2],
    pub heat: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Strand {
    law: Law,
    longitudinal: f64,
    length: f64,
    particles: Vec<Particle>,
    bonds: Vec<Bond>,
}

impl Strand {
    /// The i-th length belongs to the outgoing segment of particle i.
    /// The first particle starts at zero. The initializer supplies its
    /// actual velocity and polarization, never its subsequent trajectory.
    pub fn new(
        law: Law,
        longitudinal: f64,
        lengths: &[f64],
        cadence: Cadence,
        mut init: impl FnMut(f64) -> (f64, Turn),
    ) -> Result<Self> {
        law.validate()?;
        let n = lengths.len();
        if !(3..=65536).contains(&n)
            || !(0.01..=100.).contains(&longitudinal)
            || lengths.iter().any(|x| !(1e-5..=1e3).contains(x))
            || !(1e-10..=1.).contains(&cadence.max)
        {
            return Err("invalid material loop");
        }
        let h = lengths.iter().copied().fold(f64::INFINITY, f64::min);
        motion::check_step(law, h, cadence.max)?;
        if cadence.max * longitudinal > 0.3 * h {
            return Err("unresolved longitudinal motion");
        }
        let mut particles = Vec::with_capacity(n);
        let mut bonds = Vec::with_capacity(n);
        let mut x = 0.;
        for (i, &rest) in lengths.iter().enumerate() {
            let (speed, state) = init(x);
            let p = Particle {
                x,
                speed,
                state,
                mass: 0.5 * law.density() * (rest + lengths[(i + n - 1) % n]),
                waits: [0.; 2],
            };
            p.check()?;
            particles.push(p);
            let mut b = Bond {
                rest,
                natural: [0.; 5],
                rates: [1.; 2],
                started: false,
                interval: 0.,
                max: cadence.max,
                seed: cadence
                    .seed
                    .map(|s| s ^ (i as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15)),
            };
            b.draw();
            bonds.push(b);
            x += rest;
        }
        for (i, b) in bonds.iter_mut().enumerate() {
            let j = (i + 1) % n;
            particles[i].waits[1] = 0.5 * b.interval;
            particles[j].waits[0] = 0.5 * b.interval;
            if let Some(s) = law.shear {
                for d in s.axes.active() {
                    b.natural[d] = particles[j].state.n[d] - particles[i].state.n[d];
                }
            }
        }
        Ok(Self {
            law,
            longitudinal,
            length: x,
            particles,
            bonds,
        })
    }

    pub fn circumference(&self) -> f64 {
        self.length
    }

    fn fresh(&self) -> bool {
        self.bonds.iter().all(|b| !b.started)
    }

    /// Experimental change of physics, before the first meeting only.
    /// One unit of bond time advances the left and right particles by
    /// the two supplied local durations. Flight uses particle units,
    /// impulse and relaxation use bond units. The default is [1, 1].
    ///
    /// The product of right/left ratios around the loop need not equal
    /// one. In that case no choice of constant clock rates works globally.
    /// The local protocol may stall. It never repairs these ratios.
    pub fn set_clock_rates(&mut self, rates: &[[f64; 2]]) -> Result {
        if !self.fresh()
            || rates.len() != self.bonds.len()
            || rates.iter().flatten().any(|x| !(0.5..=2.).contains(x))
        {
            return Err("invalid contact clocks");
        }
        let fastest = rates.iter().flatten().copied().fold(1., f64::max);
        let max = fastest * self.bonds[0].max;
        let shortest = self
            .bonds
            .iter()
            .map(|b| b.rest)
            .fold(f64::INFINITY, f64::min);
        motion::check_step(self.law, shortest, max)?;
        if max * self.longitudinal > 0.3 * shortest {
            return Err("unresolved local clock");
        }
        let n = self.particles.len();
        for (i, (b, &r)) in self.bonds.iter_mut().zip(rates).enumerate() {
            b.rates = r;
            self.particles[i].waits[1] = 0.5 * b.interval * r[0];
            self.particles[(i + 1) % n].waits[0] = 0.5 * b.interval * r[1];
        }
        Ok(())
    }

    /// Launch a wave without resetting the natural differences.
    /// Intended for a fresh loop, when all particles are simultaneous.
    pub fn excite(&mut self, mut wave: impl FnMut(f64) -> (f64, f64)) -> Result {
        if !self.fresh() {
            return Err("prepare an optical wave before the first encounter");
        }
        let mut next = self.particles.clone();
        for p in &mut next {
            let (angle, rate) = wave(p.x);
            prepare::illuminate(&mut p.state, angle, rate)?;
        }
        self.particles = next;
        Ok(())
    }

    /// Unwrapped position, longitudinal velocity and orientation at a
    /// particle's last contact (initially, at preparation). Adjacent
    /// particles generally represent different local ages.
    pub fn particle(&self, i: usize) -> Option<(f64, f64, Turn)> {
        self.particles.get(i).map(|p| (p.x, p.speed, p.state))
    }

    /// Total longitudinal momentum on this asynchronous cut. Each
    /// committed encounter includes *both* of its opposite impulses.
    pub fn momentum(&self) -> f64 {
        self.particles.iter().map(|p| p.mass * p.speed).sum()
    }

    /// Which of the two neighbours this particle is waiting for.
    /// A loop in which everyone waits in the same direction is blocked.
    pub fn next_edge(&self, particle: usize) -> Option<usize> {
        let n = self.bonds.len();
        self.particles
            .get(particle)
            .map(|p| p.first((particle + n - 1) % n, particle))
    }

    /// Check only the two parties. An exact tie at a particle goes to the
    /// lower edge ID. Readiness is unchanged by any disjoint encounter.
    pub fn ready(&self, i: usize) -> bool {
        let n = self.bonds.len();
        if i >= n {
            return false;
        }
        let j = (i + 1) % n;
        self.next_edge(i) == Some(i) && self.next_edge(j) == Some(i)
    }

    /// Advance a ready encounter. Only its endpoints and one material
    /// memory change. An unavailable pair or a failure leaves all three intact.
    pub fn meet(&mut self, i: usize) -> Result<Meeting> {
        if !self.ready(i) {
            return Err("pair is not locally ready");
        }
        let j = (i + 1) % self.bonds.len();
        let (mut a, mut b) = (self.particles[i], self.particles[j]);
        let mut bond = self.bonds[i];
        let event = self.link(i).advance(&mut a, &mut b, &mut bond)?;
        self.particles[i] = a;
        self.particles[j] = b;
        self.bonds[i] = bond;
        Ok(event)
    }

    fn link(&self, edge: usize) -> Link {
        Link {
            edge,
            law: self.law,
            longitudinal: self.longitudinal,
            seam: if edge + 1 == self.bonds.len() {
                self.length
            } else {
                0.
            },
        }
    }
}

// The same local kernel for a serial worklist and separate owners.
// It can see neither the other segments nor a dispatcher.
#[derive(Clone, Copy)]
struct Link {
    edge: usize,
    law: Law,
    longitudinal: f64,
    seam: f64,
}
impl Link {
    fn advance(self, a: &mut Particle, b: &mut Particle, bond: &mut Bond) -> Result<Meeting> {
        bond.started = true;
        let dt = bond.interval;
        let gap = 0.5 * (dt + bond.draw());
        let elapsed = [a.waits[1], b.waits[0]];
        let mut heat =
            a.fly(1, gap * bond.rates[0], self.law) + b.fly(0, gap * bond.rates[1], self.law);
        let l = b.x - a.x + self.seam;
        if !(0.5..=1.5).contains(&(l / bond.rest)) || (a.speed - b.speed).abs() * dt > 0.25 * l {
            return Err("material segment left the small strain regime");
        }
        // dE/dl gives the axial force on the left particle. The
        // polarization spring pays for elongating its own segment.
        let rho = self.law.density();
        let mut traction = rho * self.longitudinal.powi(2) * (l / bond.rest - 1.);
        let mut impulse = motion::link(self.law.springs(), a.state.n, b.state.n);
        let jump = std::array::from_fn(|d| b.state.n[d] - a.state.n[d]);
        traction -= 0.5 * rho * dot(impulse, jump) / (l * l);
        for v in &mut impulse {
            *v *= rho * dt / l;
        }
        if let Some(s) = self.law.shear {
            // Convert the existing per-area 2D transfer to a 1D
            // segment. The midpoint stress also acts longitudinally.
            let t = s.event(l, dt).transfer(a.state.n, b.state.n, bond.natural);
            bond.natural = t.natural;
            heat += t.heat / l;
            let force = t.impulse.map(|v| v * rho * l / dt);
            traction -= 0.5 * dot(force, force) / s.rigidity;
            for (x, f) in impulse.iter_mut().zip(force) {
                *x += dt * f;
            }
        }
        a.state.kick(impulse, 1. / a.mass);
        b.state.kick(impulse, -1. / b.mass);
        a.speed += dt * traction / a.mass;
        b.speed -= dt * traction / b.mass;
        a.check()?;
        b.check()?;
        if !(heat >= 0. && heat.is_finite() && bond.natural.iter().all(|x| x.is_finite())) {
            return Err("invalid strand interaction");
        }
        Ok(Meeting {
            edge: self.edge,
            left: a.x,
            length: l,
            state: [a.state, b.state],
            elapsed,
            heat,
        })
    }
}

/// Select among disjoint, already authorized encounters. This changes
/// the work order. Only [Cadence] changes when the forces act.
#[derive(Clone, Copy, Debug)]
pub enum Order {
    Front,
    Back,
    Any(u64),
}

/// A convenience worklist for a single process. Alternatively, use
/// [Strand::ready] and [Strand::meet] at a pair directly.
pub struct Run {
    ring: Strand,
    pending: VecDeque<usize>,
    order: Order,
}
impl Run {
    pub fn new(ring: Strand, order: Order) -> Self {
        let pending = (0..ring.bonds.len()).filter(|&i| ring.ready(i)).collect();
        Self {
            ring,
            pending,
            order,
        }
    }
    pub fn ring(&self) -> &Strand {
        &self.ring
    }

    /// No pair can move. This can occur with inconsistent local rates.
    pub fn blocked(&self) -> bool {
        self.pending.is_empty()
    }

    /// No two ready pairs share a particle. Only three pairs can
    /// become ready on a commit. No comparison of distant clocks.
    pub fn advance(&mut self) -> Result<Meeting> {
        let n = self.ring.bonds.len();
        let mut choice = self.order;
        let size = self.pending.len();
        if size == 0 {
            return Err("no locally ready pair");
        }
        let index = match &mut choice {
            Order::Front => 0,
            Order::Back => size - 1,
            Order::Any(seed) => ((prepare::draw(seed) + 0.5) * size as f64) as usize,
        };
        let i = self.pending[index];
        let event = self.ring.meet(i)?;
        match choice {
            Order::Front => self.pending.pop_front(),
            _ => self.pending.swap_remove_back(index),
        };
        self.order = choice;
        for edge in [(i + n - 1) % n, i, (i + 1) % n] {
            if self.ring.ready(edge) {
                self.pending.push_back(edge);
            }
        }
        Ok(event)
    }
}
