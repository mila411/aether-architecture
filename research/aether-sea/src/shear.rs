//! A Maxwell shear on each oriented edge. The two ends feel opposite
//! impulses. The natural differences on the positive edges are the only
//! extra state. There is no concept of the speed or the location of a body.
use crate::{dot, Law, Result, Sea, Vector};
use std::ops::Range;

mod linear;
pub use linear::LinearResponse;

/// Which microscopic deformations load the same transient spring?
/// Every bond, in either spatial direction, uses the same selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axes {
    /// A deliberately uncoupled control for a dark rotating hole.
    Light,
    /// Optical displacement and depletion of the background.
    Surface,
    /// Include even the rapid internal rotation of a stationary clock.
    All,
    /// Control. All axes bear stress, but the optical and remaining
    /// components have separate strain magnitudes for the nonlinear rate.
    Split,
}

impl Axes {
    pub(crate) fn active(self) -> Range<usize> {
        match self {
            Self::Light => 3..4,
            Self::Surface => 3..5,
            Self::All | Self::Split => 0..5,
        }
    }

    fn difference(self, a: Vector, b: Vector) -> Vector {
        let mut d = [0.; 5];
        for j in self.active() {
            d[j] = b[j] - a[j];
        }
        d
    }
}

/// Uniform material properties. Inertia is per area. The original
/// potential and non-optical cohesion remain energies per unit mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shear {
    pub density: f64,
    pub rigidity: f64,
    pub tau: f64,
    pub axes: Axes,
    /// Optional strain at which the instantaneous relaxation rate doubles.
    /// None is the linear Maxwell element, with no amplitude selectivity.
    pub thinning: Option<f64>,
}

impl Shear {
    pub(crate) fn validate(self) -> Result {
        if !(1e-8..=1e8).contains(&self.density)
            || !(1e-8..=1e8).contains(&self.rigidity)
            || !(1e-8..=1e8).contains(&self.tau)
            || self.thinning.is_some_and(|a| !(1e-10..=1e8).contains(&a))
        {
            return Err("invalid relaxing shear");
        }
        Ok(())
    }

    /// High frequency, infinitesimal, continuum transverse speed.
    pub fn speed(self) -> f64 {
        (self.rigidity / self.density).sqrt()
    }

    pub(crate) fn event(self, h: f64, dt: f64) -> Event {
        let half = 0.5 * dt / self.tau;
        Event {
            material: self,
            impulse: self.rigidity * dt / (self.density * h * h),
            half,
            nonlinear: self
                .thinning
                .map_or(0., |y| half / ((h * y).powi(2) * (1. + half).powi(3))),
        }
    }
}

impl Law {
    /// Replace the permanent optical spring. This leaves any explicit
    /// friction selected by the caller intact. Use `conservative` first
    /// to isolate the loss caused by the new constitutive law.
    pub fn with_shear(self, s: Shear) -> Self {
        Self {
            shear: Some(s),
            light: 0.,
            ..self
        }
    }

    pub fn density(self) -> f64 {
        self.shear.map_or(1., |s| s.density)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Event {
    material: Shear,
    impulse: f64,
    half: f64,
    nonlinear: f64,
}

pub(crate) struct Transfer {
    pub natural: Vector,
    /// Change of velocity before projection, at the tail of the edge.
    pub impulse: Vector,
    pub heat: f64,
}

impl Event {
    pub(crate) fn transfer(self, a: Vector, b: Vector, natural: Vector) -> Transfer {
        let s = self.material;
        let mut r = s.axes.difference(a, b);
        for (v, z) in r.iter_mut().zip(natural) {
            *v -= z;
        }
        let (shift, impulse, heat) = if s.axes == Axes::Split && self.nonlinear != 0. {
            let mut optical = [0.; 5];
            optical[3] = r[3];
            r[3] = 0.;
            let (mut shift, mut impulse, heat) = self.response(r);
            let (z, p, q) = self.response(optical);
            shift[3] = z[3];
            impulse[3] = p[3];
            (shift, impulse, heat + q)
        } else {
            self.response(r)
        };
        Transfer {
            natural: std::array::from_fn(|j| natural[j] + shift[j]),
            impulse,
            heat,
        }
    }

    fn response(self, r: Vector) -> (Vector, Vector, f64) {
        let norm2 = dot(r, r);
        // Midpoint constitutive solve. With the orientations at the
        // event midpoint, the elastic jump at that instant is m*r.
        // u = m*(1+half) solves u + beta*u^3 = 1 and lies in (0,1].
        let beta = self.nonlinear * norm2;
        let u = if beta < 1e-9 {
            1. - beta
        } else {
            let x = (3. * beta).sqrt();
            2. * ((1.5 * x).asinh() / 3.).sinh() / x
        };
        let m = u / (1. + self.half);
        // Use the same stress for impulse and positive heat. Form
        // 2*(1-m) without subtracting nearly identical numbers.
        let shift = 2. * (self.half + beta * u.powi(3)) / (1. + self.half);
        (
            r.map(|v| v * shift),
            r.map(|v| v * (self.impulse * m)),
            self.material.rigidity * m * shift * norm2,
        )
    }
}

pub(crate) type Rest = [Vector; 2];

impl Sea {
    pub(crate) fn neighbour(&self, i: usize, direction: usize) -> usize {
        match direction {
            0 if (i + 1).is_multiple_of(self.nx) => i + 1 - self.nx,
            0 => i + 1,
            _ => (i + self.nx) % self.cells.len(),
        }
    }

    /// Difference, in the absence of stress, along the positive X and Y
    /// edges starting at each site. Inactive components are zero.
    pub fn relaxed_edges(&self) -> &[[Vector; 2]] {
        &self.rest
    }

    /// Current coefficient in `d a_w / dt = (D_w - a_w) / tau_w` on
    /// the two positive edges, including when there is no optical signal.
    /// This is an instantaneous material reading. It does not estimate
    /// the lifetime of a pulse across a changing medium.
    pub fn optical_relaxation(&self, x: usize, y: usize) -> Option<[f64; 2]> {
        let s = self.law.shear?;
        let a = self.at(x, y)?;
        let i = y * self.nx + x;
        let axes = if s.axes == Axes::Split {
            Axes::Light
        } else {
            s.axes
        };
        Some(std::array::from_fn(|d| {
            let b = &self.cells[self.neighbour(i, d)];
            let r2 = axes
                .active()
                .map(|k| (b.n[k] - a.n[k] - self.rest[i][d][k]).powi(2))
                .sum::<f64>();
            s.tau / (1. + s.thinning.map_or(0., |e0| r2 / (e0 * self.h).powi(2)))
        }))
    }

    /// Prepare an initially stress-free specimen, or release all current
    /// stress for a destructive control. Return the energy removed.
    pub fn release_shear(&mut self) -> f64 {
        let Some(s) = self.law.shear else {
            return 0.;
        };
        let energy = if self.rest.is_empty() {
            self.rest.resize(self.cells.len(), [[0.; 5]; 2]);
            0.
        } else {
            self.budget().shear
        };
        for i in 0..self.cells.len() {
            for d in 0..2 {
                let j = self.neighbour(i, d);
                self.rest[i][d] = s.axes.difference(self.cells[i].n, self.cells[j].n);
            }
        }
        energy
    }

    pub(crate) fn relax(&mut self, dt: f64, closed: bool) -> f64 {
        let Some(s) = self.law.shear else {
            return 0.;
        };
        let event = s.event(self.h, dt);
        let mut heat = 0.;
        for i in 0..self.cells.len() {
            for d in 0..2 {
                if !closed && d == 1 && i >= self.cells.len() - self.nx {
                    continue;
                }
                let j = self.neighbour(i, d);
                let t = event.transfer(self.cells[i].n, self.cells[j].n, self.rest[i][d]);
                self.rest[i][d] = t.natural;
                self.cells[i].kick(t.impulse, 1.);
                self.cells[j].kick(t.impulse, -1.);
                heat += t.heat;
            }
        }
        heat
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn medium() -> Shear {
        Shear {
            density: 0.25,
            rigidity: 4.,
            tau: 2.,
            axes: Axes::All,
            thinning: None,
        }
    }

    #[test]
    fn midpoint_stress_pays_for_exactly_the_relaxed_work() {
        let (h, dt) = (0.45, 0.025);
        let jump = [0.8, 0.6, 0., -0.4, 0.1];
        let zero = [0.; 5];
        for thinning in [None, Some(1e3), Some(0.1), Some(2e-6), Some(2e-10)] {
            let s = Shear {
                thinning,
                ..medium()
            };
            let a = s.event(h, dt).transfer(zero, jump, zero);
            let back = s.event(h, dt).transfer(jump, zero, zero);
            let after = std::array::from_fn(|j| jump[j] - a.natural[j]);
            let stored = |r| 0.5 * s.rigidity * dot(r, r);
            assert!(a.heat > 0. && a.heat == back.heat);
            assert!((stored(jump) - stored(after) - a.heat).abs() < 1e-12);
            // An independent bisection of the constitutive relation.
            let nonlinear = thinning.map_or(0., |y| dot(jump, jump) / (h * y).powi(2));
            let (mut lo, mut hi) = (0., 1.);
            for _ in 0..100 {
                let x = 0.5 * (lo + hi);
                let predicted = x * (1. + 0.5 * dt / s.tau * (1. + x * x * nonlinear));
                if predicted > 1. {
                    hi = x;
                } else {
                    lo = x;
                }
            }
            let scale = s.rigidity * dt / (s.density * h * h);
            for (j, &component) in jump.iter().enumerate() {
                assert_eq!(a.impulse[j], -back.impulse[j]);
                assert!((a.impulse[j] / (scale * hi) - component).abs() < 1e-12);
                assert!((a.natural[j] - 2. * (1. - hi) * component).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn a_held_difference_loses_stress_while_a_fast_deformation_feels_the_spring() {
        let s = medium();
        let z = [0.; 5];
        let mut fixed = z;
        fixed[3] = 0.1;
        let dt = 0.01;
        let event = s.event(1., dt);
        let mut rest = z;
        let mut heat = 0.;
        for _ in 0..1000 {
            let q = event.transfer(z, fixed, rest);
            heat += q.heat;
            rest = q.natural;
        }
        let residual = fixed[3] - rest[3];
        assert!((residual / fixed[3] - (-5f64).exp()).abs() < 1e-7);
        assert!((heat - 0.5 * s.rigidity * (0.01 - residual * residual)).abs() < 1e-13);
        let fast = event.transfer(z, fixed, z).impulse[3] * s.density / dt;
        assert!(fast / (fixed[3] * s.rigidity) > 0.997);
    }

    #[test]
    fn spin_can_shorten_the_lifetime_of_the_same_optical_stress() {
        let probe = |axes, rotation| {
            let s = Shear {
                axes,
                thinning: Some(0.001),
                ..medium()
            };
            s.event(1., 0.1)
                .transfer([0.; 5], [rotation, 0., 0., 1e-6, 0.], [0.; 5])
                .impulse[3]
        };
        assert_eq!(probe(Axes::All, 0.), probe(Axes::Split, 0.));
        assert_eq!(probe(Axes::Split, 0.1), probe(Axes::Split, 0.));
        assert!(probe(Axes::All, 0.1) < 0.2 * probe(Axes::All, 0.));
    }
}
