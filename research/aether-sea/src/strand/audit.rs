//! External comparison of energies at a common *audit* cut. The live
//! simulation goes straight past the cut without shortening an interval
//! or broadcasting a barrier. Each leg of the audit is reconstructed
//! from the last local data on or before the requested section.
use super::{dot, Order, Run, Strand};
use crate::Result;

#[derive(Clone, Copy, Debug)]
pub struct Audit {
    pub start: f64,
    pub end: f64,
    pub heat: f64,
    pub momentum_change: f64,
    /// The same energy function applied to the latest local records
    /// without aligning them. Deliberately not an energy of the loop.
    pub mixed_residual: f64,
    pub age_spread: f64,
    pub events: usize,
}
impl Audit {
    pub fn residual(self) -> f64 {
        self.end - self.start + self.heat
    }
}

impl Strand {
    fn energy(&self) -> Result<f64> {
        let rho = self.law.density();
        let mut sum = 0.;
        for (i, (a, bond)) in self.particles.iter().zip(&self.bonds).enumerate() {
            let j = (i + 1) % self.bonds.len();
            let b = &self.particles[j];
            let l = b.x - a.x + if j == 0 { self.length } else { 0. };
            if l <= 0. {
                return Err("inverted segment on audit cut");
            }
            sum += a.mass
                * (self.law.potential(a.state)
                    + 0.5 * (a.speed * a.speed + dot(a.state.p, a.state.p)));
            sum += 0.5 * rho * self.longitudinal.powi(2) * (l - bond.rest).powi(2) / bond.rest;
            for (d, spring) in self.law.springs().iter().enumerate() {
                let diff = b.state.n[d] - a.state.n[d];
                sum += 0.5 * rho * spring * diff * diff / l;
                if let Some(s) = self.law.shear {
                    if s.axes.active().contains(&d) {
                        sum += 0.5 * s.rigidity * (diff - bond.natural[d]).powi(2) / l;
                    }
                }
            }
        }
        Ok(sum)
    }

    /// Independently sum elapsed intervals and take a section of a new
    /// launch. No audit time enters the interaction rule. Only durations
    /// from [super::Meeting] and the pre/post states are used.
    pub fn audit(&self, at: f64, limit: usize, order: Order) -> Result<Audit> {
        let n = self.bonds.len();
        if !at.is_finite() || at <= 0. || !(1..=10_000_000).contains(&limit) || !self.fresh() {
            return Err("audit requires a fresh launch, a positive time and an event limit");
        }
        if self.bonds.iter().any(|b| b.rates != [1.; 2]) {
            return Err("this audit needs shared duration units");
        }
        let mut live = Run::new(self.clone(), order);
        let mut aligned = self.clone();
        let (mut age, mut last) = (vec![0.; n], vec![0.; n]);
        let (mut heat, mut mixed) = (0., 0.);
        let mut remaining = n;
        for events in 1..=limit {
            let event = live.advance()?;
            let i = event.edge;
            let j = (i + 1) % n;
            mixed += event.heat;
            for (p, d) in [i, j].into_iter().zip(event.elapsed) {
                if age[p] <= at && age[p] + d > at {
                    remaining -= 1;
                }
                age[p] += d;
            }
            if (age[i] <= at) != (age[j] <= at) {
                return Err("ambiguous encounter at requested audit cut");
            }
            if age[i] <= at {
                heat += event.heat;
                aligned.bonds[i] = live.ring.bonds[i];
                for p in [i, j] {
                    aligned.particles[p] = live.ring.particles[p];
                    last[p] = age[p];
                }
            }
            if remaining == 0 {
                for (p, t) in aligned.particles.iter_mut().zip(last) {
                    let dt = at - t;
                    p.x += dt * p.speed;
                    heat += p.mass * p.state.flight(self.law, dt);
                    p.check()?;
                }
                let start = self.energy()?;
                return Ok(Audit {
                    start,
                    end: aligned.energy()?,
                    heat,
                    momentum_change: aligned.momentum() - self.momentum(),
                    mixed_residual: live.ring.energy()? - start + mixed,
                    age_spread: age.iter().copied().fold(0., f64::max)
                        - age.iter().copied().fold(f64::INFINITY, f64::min),
                    events,
                });
            }
        }
        Err("audit cut exceeds event limit")
    }
}
