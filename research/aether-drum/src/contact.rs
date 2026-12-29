//! Finite optical contact. Each site holds one signed field through the
//! bend. Depth is a material coordinate, never an emitter or pulse number.
use crate::{field::Grid, Result, C};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Cosine,
    Linear,
}

#[derive(Clone, Debug)]
pub(crate) struct Bend {
    mu: Vec<f64>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Kick {
    pub push: f64,
    pub bridge: f64,
    pub work: f64,
    pub emitted: f64,
    pub midpoint: f64,
}

impl Bend {
    pub fn new(grid: Grid, profile: Profile) -> Self {
        let m = grid.rate() / 4;
        let mu = (0..=m)
            .map(|i| {
                let s = i as f64 / m as f64;
                match profile {
                    Profile::Cosine => (PI * s).cos(),
                    Profile::Linear => 1. - 2. * s,
                }
            })
            .collect();
        Self { mu }
    }
    pub fn stages(&self) -> usize {
        self.mu.len() - 1
    }

    pub fn stores(&self, column: &[f64]) -> (f64, f64) {
        let mut energy = 0.;
        let mut momentum = 0.;
        for (a, mu) in column.iter().zip(&self.mu) {
            energy += a * a;
            momentum += mu * a * a / C;
        }
        (energy, momentum)
    }

    /// First component of each cell's power balance. No serial application
    /// of the depth impulses, even when multiple lobes share the contact.
    fn impulse(&self, column: &[f64], v: f64) -> f64 {
        column
            .iter()
            .zip(self.mu.windows(2))
            .map(|(a, p)| a * a * (p[0] - p[1]) / (C - v * p[1]))
            .sum()
    }

    /// Shift the whole field by one material cell with the same velocity.
    fn advance(&self, column: &mut [f64], v: f64) -> f64 {
        let mut next = 0.;
        for (a, p) in column.iter_mut().zip(self.mu.windows(2)) {
            let moved = *a * ((C - p[0] * v) / (C - p[1] * v)).sqrt();
            *a = next;
            next = moved;
        }
        next
    }

    /// Both skins have unit mass per unit length. lambda=dt*drag/(1+dt*drag).
    /// Eliminate the bridge impulse first, then solve a single scalar
    /// midpoint condition at this position for every occupied depth.
    pub fn strike(
        &self,
        column: &mut [f64],
        a: f64,
        b: f64,
        lambda: f64,
        yield_speed: f64,
    ) -> Result<Kick> {
        let bridge = |j: f64| {
            let difference = a - b + 0.5 * j;
            lambda
                * (difference.abs() - yield_speed)
                    .max(0.)
                    .copysign(difference)
        };
        if column.is_empty() {
            let g = bridge(0.);
            return Ok(Kick {
                bridge: g,
                work: g * (a - b - g),
                midpoint: a - 0.5 * g,
                ..Kick::default()
            });
        }
        let w: f64 = column
            .iter()
            .zip(self.mu.windows(2))
            .map(|(u, p)| u * u * (p[0] - p[1]))
            .sum();
        // In |v| <= c/2 the impulse is bounded by 2w/c. The map into
        // midpoint speed is a contraction with slope at most 2w/c².
        if !(w <= C * C / 8. && a.abs().max(b.abs()) + w / C < C / 2.) {
            return Err("outside the resolved recoil sector");
        }
        let mut v = a - 0.5 * bridge(0.);
        for _ in 0..32 {
            let push = self.impulse(column, v);
            let g = bridge(push);
            let mid = a + 0.5 * (push - g);
            if (mid - v).abs() <= 4. * f64::EPSILON * (1. + mid.abs()) {
                let emitted = self.advance(column, mid);
                return Ok(Kick {
                    push,
                    bridge: g,
                    work: g * (a - b + 0.5 * push - g),
                    emitted,
                    midpoint: mid,
                });
            }
            v = mid;
        }
        Err("contact iteration did not converge")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_support_at_prescribed_speed_gives_the_same_shift_for_any_profile() {
        for n in [8, 16, 64, 128] {
            for p in [Profile::Cosine, Profile::Linear] {
                let bend = Bend::new(Grid::new(n).unwrap(), p);
                for v in [-1., 0., 1.] {
                    let mut u = vec![0.; bend.stages()];
                    u[0] = -1.;
                    let mut j = 0.;
                    let mut out = 0.;
                    for _ in 0..bend.stages() {
                        j += bend.impulse(&u, v);
                        out = bend.advance(&mut u, v);
                    }
                    assert!(out < 0.);
                    let expected = (C - v) / (C + v);
                    assert!((out * out - expected).abs() < 6e-15);
                    assert!((j - (1. + expected) / C).abs() < 4e-15);
                    assert!((out * out + j * v - 1.).abs() < 6e-15);
                    assert_eq!(bend.stores(&u), (0., 0.));
                }
            }
        }
    }
    #[test]
    fn solve_whole_column_and_yield_together() {
        let bend = Bend::new(Grid::new(16).unwrap(), Profile::Cosine);
        let mut u = [0.5, 0.625, -0.25, 0.125];
        let (e, p) = bend.stores(&u);
        let (a, b) = (0.25, -0.1);
        let k = bend.strike(&mut u, a, b, 0.5, 0.2).unwrap();
        let (ee, pp) = bend.stores(&u);
        let (x, y) = (a + k.push - k.bridge, b + k.bridge);
        assert!(k.work > 0.);
        assert!(
            (e - ee - k.emitted.powi(2) + 0.5 * (a * a + b * b - x * x - y * y) - k.work).abs()
                < 1e-14
        );
        assert!((p - pp + k.emitted.powi(2) / C - k.push).abs() < 1e-14);
        assert!(bend.strike(&mut [7.; 4], 0., 0., 0., 0.).is_err());
    }
}
