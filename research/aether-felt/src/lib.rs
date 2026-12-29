#![forbid(unsafe_code)]
//! Felt. Three material catches on two elastic paths. The two spans
//! from A to B meet at a join. Only B's shoe can drive the branch to C.
//! A circuit has no time counter, clearance, message or stored heat.
pub mod bench;
mod contact;
pub mod setups;
pub mod source;
mod thread;
use aether_harp::{Result, Sum};
use contact::Port;
pub use contact::{Flow, Shoe, State};
use thread::Thread;
pub use thread::{junction, Span};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub primary: [Span; 2],
    pub branch: Span,
    /// Optional distal part of B to C. The proximal part is `branch`.
    pub tip: Option<Span>,
    pub sites: [Shoe; 3],
}
impl Layout {
    pub fn spans(self) -> impl Iterator<Item = Span> {
        [self.primary[0], self.primary[1], self.branch]
            .into_iter()
            .chain(self.tip)
    }
    pub fn branch_ticks(self, rate: usize) -> usize {
        self.branch.cells(rate) + self.tip.map_or(0, |s| s.cells(rate))
    }
    pub fn primary_ticks(self, rate: usize) -> usize {
        self.primary.iter().map(|s| s.cells(rate)).sum()
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Packet {
    /// Number of empty cells between the shoe and the leading edge.
    pub gap: usize,
    pub cells: usize,
    pub velocity: f64,
}
#[derive(Debug, Clone)]
pub struct Felt {
    layout: Layout,
    body: [State; 3],
    ports: [Port; 3],
    lines: Vec<Thread>,
    h: f64,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Step {
    pub contact: [Flow; 3],
    /// Velocities incident at A, B, the shoe at B and C.
    pub incoming: [f64; 4],
    pub sent: f64,
    pub removed: f64,
    pub support: f64,
    pub wave_work: f64,
    pub error: f64,
    pub momentum_error: f64,
}
impl Step {
    pub fn heat(&self) -> f64 {
        self.contact.iter().map(Flow::heat).sum()
    }
    pub fn numerical(&self) -> f64 {
        self.contact.iter().map(|p| p.numerical).sum()
    }
    pub fn loss(&self) -> f64 {
        self.heat() + self.numerical() + self.removed
    }
}

impl Felt {
    /// An elastic exchange with a stationary unit mass starts the
    /// primary. The optional packet is an independently paid initial field.
    pub fn new(layout: Layout, rate: usize, velocity: f64, packet: Option<Packet>) -> Result<Self> {
        if !(64..=16384).contains(&rate)
            || rate % 16 != 0
            || layout.sites[0].mass[0] != 1.
            || !(0. ..=1.).contains(&velocity.abs())
        {
            return Err("invalid strike or resolution");
        }
        let h = 1. / rate as f64;
        let [l, r] = layout.primary;
        let c = layout.branch;
        let mut lines = layout
            .spans()
            .map(|s| Thread::new(s, rate))
            .collect::<Result<Vec<_>>>()?;
        if let Some(p) = packet {
            lines[2].prepare(p.gap, p.cells, p.velocity)?
        }
        let [a, b, w] = layout.sites;
        let ports = [
            Port::new(a, [l.z, 0.], h)?,
            Port::new(b, [r.z, c.z], h)?,
            Port::new(w, [layout.tip.unwrap_or(c).z, 0.], h)?,
        ];
        let mut body = [State::default(); 3];
        body[0].v[0] = velocity;
        Ok(Self {
            layout,
            body,
            ports,
            lines,
            h,
        })
    }
    /// Initialise a copy with the measured returning waveform already
    /// in flight on the proximal rail. There is no per-step input.
    pub fn replay(layout: Layout, rate: usize, velocity: f64, samples: &[f64]) -> Result<Self> {
        let mut copy = Self::new(layout, rate, velocity, None)?;
        for (k, &speed) in samples.iter().enumerate() {
            copy.lines[2].prepare(k, 1, speed)?
        }
        Ok(copy)
    }
    pub fn sites(&self) -> [State; 3] {
        self.body
    }
    pub fn cell(&self, span: usize, k: usize) -> [f64; 2] {
        self.lines[span].cell(k)
    }
    pub fn field_energy(&self) -> f64 {
        self.lines
            .iter()
            .map(|line| line.totals()[0])
            .collect::<Sum>()
            .get()
    }
    pub fn totals(&self) -> [f64; 2] {
        let (mut e, mut p) = (Sum::default(), Sum::default());
        for i in 0..3 {
            let d = self.layout.sites[i];
            e.add(d.energy(self.body[i]));

            for j in 0..2 {
                p.add(d.mass[j] * self.body[i].v[j])
            }
        }
        for line in &self.lines {
            let [work, impulse] = line.totals();
            e.add(work);
            p.add(impulse);
        }
        [e.get(), p.get()]
    }
    /// A certificate for the laboratory only. Exact zero speed alone
    /// would be insufficient, as both the forces and all rails matter.
    pub fn fixed(&self) -> bool {
        (0..3).all(|i| self.layout.sites[i].holds(self.body[i]))
            && self.lines.iter().all(Thread::empty)
    }
    /// Squared physical distance of two states on the same apparatus.
    pub fn difference_energy(&self, other: &Self) -> Result<f64> {
        if self.layout != other.layout || self.h != other.h {
            return Err("different apparatus");
        }
        Ok((0..3)
            .map(|i| {
                let (a, b) = (self.body[i], other.body[i]);
                let d = State {
                    x: [0, 1].map(|j| a.x[j] - b.x[j]),
                    v: [0, 1].map(|j| a.v[j] - b.v[j]),
                };
                self.layout.sites[i].energy(d)
            })
            .chain(
                self.lines
                    .iter()
                    .zip(&other.lines)
                    .map(|(a, b)| a.difference(b)),
            )
            .collect::<Sum>()
            .get())
    }
    pub fn step(&mut self) -> Result<Step> {
        self.interval(1.)
    }

    /// Bench control on a copy only. A matched absorber can intercept
    /// the shoe's outgoing characteristic without changing its load.
    /// A factor of -1 reverses polarity at equal energy. The frame takes
    /// the corresponding signed impulse.
    pub fn intercept(&mut self, factor: f64) -> Result<Step> {
        if !(-1. ..=1.).contains(&factor) {
            return Err("active filter");
        }
        self.interval(factor)
    }

    fn interval(&mut self, factor: f64) -> Result<Step> {
        let h = self.h;
        let [l, r] = self.layout.primary.map(|s| s.z);
        let c = self.layout.branch.z;
        // Sample all incoming characteristics before changing any cell.
        let [u, a] = self.lines[0].ends();
        let [b, v] = self.lines[1].ends();
        let [towards_c, p] = self.lines[2].ends();
        // A second, equally passive, impedance step can return a part
        // of the shoe's own motion before C has received anything.
        let (w, relay) = if let Some(tip) = self.layout.tip {
            let [w, back] = self.lines[3].ends();
            (w, Some(junction([c, tip.z], [towards_c, back])))
        } else {
            (towards_c, None)
        };
        let [vl, vr] = junction([l, r], [u, v]);
        let old = self.body;
        let input = [[a, 0.], [b, p], [w, 0.]];
        let contact = std::array::from_fn(|i| self.ports[i].step(&mut self.body[i], input[i]));
        let [left, remote, right] = contact;
        let sent = remote.out[1] * factor;
        let mut s = Step {
            contact,
            incoming: [a, b, p, w],
            sent,
            removed: h * c * (remote.out[1].powi(2) - sent.powi(2)),
            support: h * c * (remote.out[1] - sent),
            ..Step::default()
        };
        let mut de = 0.;
        let mut dp = 0.;
        for (i, before) in old.into_iter().enumerate() {
            let d = self.layout.sites[i];
            de += d.energy(self.body[i]) - d.energy(before);
            s.support += s.contact[i].support;
            for j in 0..2 {
                dp += d.mass[j] * (self.body[i].v[j] - before.v[j]);
            }
        }
        let mut pairs = [
            [left.out[0], vl],
            [vr, remote.out[0]],
            [sent, right.out[0]],
            [0.; 2],
        ];
        if let Some([reflected, through]) = relay {
            pairs[2][1] = reflected;
            pairs[3] = [through, right.out[0]];
        }
        for (line, enter) in self.lines.iter_mut().zip(pairs) {
            let leave = line.ends();
            for j in 0..2 {
                let mass = line.mass();
                s.wave_work += mass * (enter[j] * enter[j] - leave[j] * leave[j]);
                dp += mass * (enter[j] - leave[j]);
            }
            line.advance(enter)
        }
        s.error = de + s.wave_work + s.loss();
        s.momentum_error = dp + s.support;
        if !(s.error.abs() < 1e-12
            && s.momentum_error.abs() < 1e-12
            && s.removed >= 0.
            && s.contact
                .iter()
                .all(|p| p.heat() >= 0. && p.residual.abs() < 1e-12 && p.impulse_error < 1e-12))
        {
            return Err("unbalanced step");
        }
        Ok(s)
    }
}
