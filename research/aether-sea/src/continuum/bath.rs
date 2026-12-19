//! Finite heat contact at fixed coordinates. Each rotation couples one
//! momentum in a calorimeter to a normalized circulation or gradient in
//! the support. No thermostat and no per-mode population targets.
use super::{Constraint, World};
use crate::{prepare, Result};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    /// One fixed circulation. An isolated probe cannot reach all modes.
    Single,
    /// A mixed reservoir makes contact with one stencil at each site.
    Whole,
}

/// One mass-normalized momentum, kept explicit when heat is reintroduced.
/// It and the sequence of contacts are external to a bare World snapshot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reservoir {
    momentum: f64,
    seed: u64,
}
impl Reservoir {
    pub fn new(energy: f64, seed: u64) -> Result<Self> {
        let mut r = Self { momentum: 0., seed };
        r.absorb(energy)?;
        Ok(r)
    }
    pub fn energy(self) -> f64 {
        0.5 * self.momentum.powi(2)
    }
    pub fn absorb(&mut self, heat: f64) -> Result {
        let e = self.energy() + heat;
        if heat < 0. || !(0.0..=1e8).contains(&e) {
            return Err("invalid energy deposit");
        }
        self.momentum = (2. * e).sqrt().copysign(self.momentum);
        Ok(())
    }
    /// One pass. The two uniform translations remain inaccessible. The
    /// gradient and circulation subspaces are mutually orthogonal.
    pub fn sweep(&mut self, world: &mut World, region: Region) -> Result {
        let c = world.model.constraint;
        if c == Constraint::Both {
            return Ok(());
        }
        let m = world.mesh;
        let mut v = world.velocity()?;
        let before = v.clone();
        let root = world.weight().sqrt();
        let mut p = *self;
        let total = if region == Region::Single {
            1
        } else {
            m.cells()
        };
        for j in 0..total {
            let i = if region == Region::Single {
                m.cells() / 2 + m.side() / 2
            } else {
                j
            };
            let grad = match c {
                Constraint::Potential => true,
                Constraint::Solenoidal => false,
                _ => region == Region::Whole && prepare::draw(&mut p.seed) > 0.,
            };
            let stencil = if grad {
                let [l, b] = m.minus(i);
                [(i, 0, 0.5), (i, 1, 0.5), (l, 0, -0.5), (b, 1, -0.5)]
            } else {
                let [r, t] = m.plus(i);
                [(i, 0, 0.5), (r, 1, 0.5), (t, 0, -0.5), (i, 1, -0.5)]
            };
            let u = root * stencil.iter().map(|&(k, a, z)| z * v[k][a]).sum::<f64>();
            let (s, c) = (TAU * prepare::draw(&mut p.seed)).sin_cos();
            let delta = (s * p.momentum + c * u - u) / root;
            p.momentum = c * p.momentum - s * u;
            for (k, a, z) in stencil {
                v[k][a] += delta * z;
            }
        }
        for ((x, y), pi) in before.iter().zip(&v).zip(&world.canonical) {
            if (0..2).any(|j| {
                !(pi[j] + (y[j] - x[j])).is_finite() || (pi[j] + (y[j] - x[j])).abs() > 1e6
            }) {
                return Err("heat pulse exceeds support limits");
            }
        }
        for ((x, y), pi) in before.iter().zip(v).zip(&mut world.canonical) {
            for j in 0..2 {
                pi[j] += y[j] - x[j];
            }
        }
        *self = p;
        Ok(())
    }
}
