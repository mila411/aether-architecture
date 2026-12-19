//! Optical extraction and finite communication in the rotating phase frame.
//!
//! The two streams carry separately conserved activity and radiant energy.
//! A detector can take the latter without deleting the former. Its deposit
//! stays at the place of absorption. Neither a crest finder nor a reader
//! participates in this update. The input to each step is a local drift.
//!
//! A checkpoint includes the source history needed for signals in flight.
//! Rotating sums are a cache, rebuilt on restart. No elapsed time, particle
//! names, recorded answers or scheduled exposures are part of the medium.
use crate::Result;
use std::{
    collections::VecDeque,
    f64::consts::{PI, TAU},
};

pub mod afterlight;
mod signals;
use signals::Messages;

/// Which source the strain and the drift respond to. Activity can replace
/// light separately in either term for an intervention on the coupling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Coupling {
    #[default]
    Both,
    Strain,
    Drift,
    Neither,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub cells: usize,
    /// Steps per unit time. dx = TAU / cells.
    pub rate: usize,
    /// Radius of one transmission in cells on either side, at most half a turn.
    pub radius: usize,
    /// Travel time per cell, in steps. Zero is the instantaneous control.
    pub lag: usize,
    pub speed: f64,
    pub diffusion: f64,
    pub damping: f64,
    pub coupling: Coupling,
}

impl Default for Law {
    fn default() -> Self {
        Self {
            cells: 240,
            rate: 240,
            radius: 120,
            lag: 1,
            speed: PI,
            diffusion: 0.1,
            damping: 0.05,
            coupling: Coupling::Both,
        }
    }
}

impl Law {
    pub fn dt(self) -> f64 {
        1. / self.rate as f64
    }
    pub fn dx(self) -> f64 {
        TAU / self.cells as f64
    }

    fn validate(self) -> Result {
        if !(8..=4096).contains(&self.cells)
            || !(1..=self.cells / 2).contains(&self.radius)
            || !(1..=65536).contains(&self.rate)
            || self.lag > 16
            || self.lag * self.radius * self.cells > 8_388_608
            || !(0. ..=10.).contains(&self.damping)
            || !(1e-4..=100.).contains(&self.speed)
            || !(self.speed * self.dx() * 0.5..=100.).contains(&self.diffusion)
            || self.speed * self.dt() > self.dx()
        {
            return Err("invalid grid, memory bound or positive transport coefficients");
        }
        Ok(())
    }
}

/// At each phase + and - denote the directions of travel. They are not
/// the stimulus signs. Excitations may move relative to their old deposit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub activity: [f64; 2],
    pub light: [f64; 2],
    pub stored: f64,
    pub q: f64,
    pub p: f64,
}

impl Cell {
    pub fn density(self) -> f64 {
        self.activity[0] + self.activity[1]
    }
    pub fn intensity(self) -> f64 {
        self.light[0] + self.light[1]
    }
    pub fn mechanical(self) -> f64 {
        0.5 * (self.q * self.q + self.p * self.p)
    }

    fn valid(&self) -> bool {
        self.activity
            .into_iter()
            .chain(self.light)
            .chain([self.stored])
            .all(|x| (0. ..=1e6).contains(&x))
            && self.q.abs() <= 1e6
            && self.p.abs() <= 1e6
    }
}

/// Each row contains one source sample per phase, oldest row first.
/// In a mixed coupling experiment two distinct histories are required.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub cells: Vec<Cell>,
    pub history: VecDeque<Vec<f64>>,
    pub other: VecDeque<Vec<f64>>,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Budget {
    pub activity: f64,
    pub light: f64,
    pub stored: f64,
    pub mechanical: f64,
}

/// The driven oscillators have a separate work and dissipation balance.
/// Counts include clipping in very dim cells as well as at crests.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Exchange {
    pub work: f64,
    pub heat: f64,
    pub limited: usize,
}

#[derive(Clone)]
pub struct Medium {
    law: Law,
    cells: Vec<Cell>,
    primary: Messages,
    other: Option<Messages>,
    scratch: Vec<Cell>,
}

impl Medium {
    /// Constant prehistory. This is a preparation, not a cold start with
    /// an initially empty communication channel.
    pub fn new(law: Law, init: impl Fn(f64) -> Cell) -> Result<Self> {
        law.validate()?;
        let cells: Vec<_> = (0..law.cells).map(|i| init(i as f64 * law.dx())).collect();
        let history = |light: bool| {
            let row = cells
                .iter()
                .map(|c| if light { c.intensity() } else { c.density() })
                .collect::<Vec<_>>();
            VecDeque::from(vec![row; law.radius * law.lag])
        };
        let state = State {
            history: history(law.coupling != Coupling::Neither),
            other: if matches!(law.coupling, Coupling::Strain | Coupling::Drift) {
                history(false)
            } else {
                VecDeque::new()
            },
            cells,
        };
        Self::restore(law, state)
    }

    pub fn restore(law: Law, state: State) -> Result<Self> {
        law.validate()?;
        if state.cells.len() != law.cells || !state.cells.iter().all(Cell::valid) {
            return Err("invalid stream or strain");
        }
        let primary = Messages::new(law, state.history)?;
        let other = match law.coupling {
            Coupling::Strain | Coupling::Drift => Some(Messages::new(law, state.other)?),
            _ if state.other.is_empty() => None,
            _ => return Err("unexpected second history"),
        };
        Ok(Self {
            law,
            cells: state.cells,
            primary,
            other,
            scratch: vec![Cell::default(); law.cells],
        })
    }

    pub fn state(&self) -> State {
        State {
            cells: self.cells.clone(),
            history: self.primary.history.clone(),
            other: self
                .other
                .as_ref()
                .map(|m| m.history.clone())
                .unwrap_or_default(),
        }
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }
    pub fn law(&self) -> Law {
        self.law
    }

    pub fn budget(&self) -> Budget {
        let mut b = Budget::default();
        for c in &self.cells {
            b.activity += c.density();
            b.light += c.intensity();
            b.stored += c.stored;
            b.mechanical += c.mechanical();
        }
        let n = self.cells.len() as f64;
        Budget {
            activity: b.activity / n,
            light: b.light / n,
            stored: b.stored / n,
            mechanical: b.mechanical / n,
        }
    }

    fn check_mask(&self, fractions: &[f64]) -> Result {
        if fractions.len() != self.cells.len() || fractions.iter().any(|v| !(0. ..=1.).contains(v))
        {
            return Err("expected one fraction in [0,1] per cell");
        }
        Ok(())
    }

    /// The only receipt is radiant energy actually removed, per cell.
    pub fn absorb(&mut self, fractions: &[f64]) -> Result<Vec<f64>> {
        self.check_mask(fractions)?;
        Ok(self
            .cells
            .iter_mut()
            .zip(fractions)
            .map(|(c, &f)| {
                let taken = c.intensity() * f;
                for x in &mut c.light {
                    *x *= 1. - f;
                }
                c.stored += taken;
                taken
            })
            .collect())
    }

    /// Emit locally, in equal parts in both directions, at most the deposit.
    pub fn release(&mut self, fractions: &[f64]) -> Result {
        self.check_mask(fractions)?;
        for (c, &f) in self.cells.iter_mut().zip(fractions) {
            let amount = c.stored * f;
            c.stored -= amount;
            for v in &mut c.light {
                *v += 0.5 * amount;
            }
        }
        Ok(())
    }

    /// One intervention on strain rate. No message already sent is recalled.
    /// The return value is the removed mechanical energy per cell, averaged.
    pub fn stop(&mut self) -> f64 {
        let mut loss = 0.;
        for c in &mut self.cells {
            loss += 0.5 * c.p * c.p;
            c.p = 0.;
        }
        loss / self.cells.len() as f64
    }

    /// Simultaneous collision and streaming. A local forcing can bias a
    /// stream but cannot jump over a cell. An empty slice means no drive.
    pub fn step(&mut self, drive: &[f64]) -> Result<Exchange> {
        self.advance(drive, false)
    }

    /// Literal quadrature of all past rays. Slow, intended for checking
    /// the rolling sums on a small mesh.
    pub fn direct_step(&mut self, drive: &[f64]) -> Result<Exchange> {
        self.advance(drive, true)
    }

    fn advance(&mut self, drive: &[f64], direct: bool) -> Result<Exchange> {
        let law = self.law;
        let n = law.cells;
        if !drive.is_empty() && (drive.len() != n || drive.iter().any(|d| !d.is_finite())) {
            return Err("invalid local drift");
        }
        let h = law.dt();
        let speed = law.speed;
        let hop = speed * h / law.dx();
        // Sum of the displacement autocovariances in a neutral field.
        // This accounts for both persistence and the chance of staying put.
        let relax = 1. / (1. + (law.diffusion - 0.5 * speed * law.dx()) / (h * speed * speed));
        let mut balance = Exchange::default();
        let primary = self
            .primary
            .receive(&self.cells, law.coupling != Coupling::Neither, direct);
        let secondary = self
            .other
            .as_mut()
            .map(|m| m.receive(&self.cells, false, direct));
        self.scratch.fill(Cell::default());
        for (i, c) in self.cells.iter().enumerate() {
            let (strain, drift) = match (&secondary, law.coupling) {
                (Some(m), Coupling::Strain) => (primary[i], m[i]),
                (Some(m), Coupling::Drift) => (m[i], primary[i]),
                _ => (primary[i], primary[i]),
            };
            let target = strain.strength();
            // Implicit midpoint for the oscillator with a frozen local drive.
            let mid = (c.p + 0.5 * h * (target - c.q)) / (1. + h * law.damping + 0.25 * h * h);
            let q = c.q + 0.5 * h * mid;
            let out = &mut self.scratch[i];
            out.q = c.q + h * mid;
            out.p = c.p + h * (target - q - 2. * law.damping * mid);
            out.stored = c.stored;
            balance.work += h * mid * target;
            balance.heat += h * 2. * law.damping * mid * mid;
            let v = drift.velocity(q) + drive.get(i).copied().unwrap_or_default();
            balance.limited += usize::from(v.abs() > speed);
            let bias = (v / speed).clamp(-1., 1.);
            let dest = [
                if i + 1 == n { 0 } else { i + 1 },
                if i == 0 { n - 1 } else { i - 1 },
            ];
            let scatter = |pair: [f64; 2]| {
                let moved = 0.5 * relax * (pair[0] + pair[1]);
                [
                    (1. - relax) * pair[0] + moved * (1. + bias),
                    (1. - relax) * pair[1] + moved * (1. - bias),
                ]
            };
            let a = scatter(c.activity);
            let e = scatter(c.light);
            for k in 0..2 {
                self.scratch[i].activity[k] += (1. - hop) * a[k];
                self.scratch[dest[k]].activity[k] += hop * a[k];
                self.scratch[i].light[k] += (1. - hop) * e[k];
                self.scratch[dest[k]].light[k] += hop * e[k];
            }
        }
        if !self.scratch.iter().all(Cell::valid) {
            return Err("local solver left its supported range");
        }
        self.primary.commit();
        if let Some(m) = &mut self.other {
            m.commit();
        }
        std::mem::swap(&mut self.cells, &mut self.scratch);
        balance.work /= n as f64;
        balance.heat /= n as f64;
        Ok(balance)
    }
}
