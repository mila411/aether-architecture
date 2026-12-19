//! Passive audit of a mixed exposure. Under Coupling::Both the light
//! drives both drift and strain. Activity is transported by the very
//! same linear map as light, without entering either drive. On a
//! *separate* copy let it carry just the light added since the cut.
//! The actual gate must always come from the original trajectory.
use super::super::{Coupling, Medium, Result};

pub struct Trace {
    copy: Medium,
    awaiting_gate: bool,
}

impl Trace {
    pub fn start(sea: &Medium) -> Result<Self> {
        if sea.law.coupling != Coupling::Both {
            return Err("activity would affect the audit trajectory");
        }
        let mut copy = sea.clone();
        for cell in &mut copy.cells {
            cell.activity = [0.; 2];
        }
        Ok(Self {
            copy,
            awaiting_gate: false,
        })
    }

    /// Read the total after local additions, before unforced transport.
    pub fn advance(&mut self, lit: &Medium) -> Result {
        if self.awaiting_gate || self.copy.law != lit.law {
            return Err("out of step with the optical source");
        }
        for (a, b) in self.copy.cells.iter_mut().zip(&lit.cells) {
            for j in 0..2 {
                let delta = b.light[j] - a.light[j];
                if delta < 0. {
                    return Err("unaccounted withdrawal before transport");
                }
                a.activity[j] += delta;
                a.light[j] = b.light[j];
            }
        }
        self.copy.step(&[])?;
        self.awaiting_gate = true;
        Ok(())
    }

    /// Observe the actual post-transport field just before absorption.
    /// Return the new share taken this tick and the new light still flying.
    pub fn partition(&mut self, moved: &Medium, gate: &[f64]) -> Result<(f64, f64)> {
        if !self.awaiting_gate || self.copy.law != moved.law {
            return Err("out of step with the optical gate");
        }
        self.copy.check_mask(gate)?;
        for (a, b) in self.copy.cells.iter().zip(&moved.cells) {
            if (a.light, a.q, a.p, a.stored) != (b.light, b.q, b.p, b.stored)
                || (0..2).any(|j| a.activity[j] > b.light[j] + 1e-12)
            {
                return Err("audit diverged from the actual trajectory");
            }
        }
        let (mut taken, mut flying) = (0., 0.);
        for (c, &f) in self.copy.cells.iter_mut().zip(gate) {
            taken += c.density() * f;
            for v in &mut c.activity {
                *v *= 1. - f;
            }
            flying += c.density();
        }
        self.copy.absorb(gate)?;
        self.awaiting_gate = false;
        let n = gate.len() as f64;
        Ok((taken / n, flying / n))
    }
}
