//! Quasi-static preparation of a small homogeneous piece of matter.
//! This is a constitutive choice for the observer, not a transformation
//! applied to measured light times. No flight data enter the relaxation.

use crate::Material;

use super::Bench;

type Vec2 = [f64; 2];

/// Two deformed basis vectors of the carried material, in instrument axes.
/// A single piece carries all mirrors, including the light clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ruler {
    x: Vec2,
    y: Vec2,
}

impl Ruler {
    /// Control with supports insensitive to uniform translation.
    pub const RIGID: Self = Self {
        x: [1., 0.],
        y: [0., 1.],
    };

    /// Physical displacement of an etched mark, relative to the centre.
    /// Only the experimenter can inspect it.
    pub fn mark(self, [x, y]: Vec2) -> Vec2 {
        [x * self.x[0] + y * self.y[0], x * self.x[1] + y * self.y[1]]
    }

    fn area(self) -> f64 {
        self.x[0] * self.y[1] - self.x[1] * self.y[0]
    }
}

/// Preparation diagnostics. Steps count minimizer updates, not clock ticks.
#[derive(Clone, Copy, Debug)]
pub struct Equilibrium {
    pub ruler: Ruler,
    pub steps: usize,
    pub initial_energy: f64,
    pub final_energy: f64,
    /// Frobenius norm of the deviation of the bond metric from identity.
    pub residual: f64,
}

/// Inverse of the spatial operator I − w wᵀ/b² of a steady co-moving
/// disturbance. The coefficient b is the speed of the binding field.
#[derive(Clone, Copy)]
struct Metric {
    xx: f64,
    xy: f64,
    yy: f64,
}

fn dot(a: Vec2, b: Vec2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

impl Metric {
    // W(F) = ||Fᵀ H F − I||²/4, ∂W/∂F = H F (Fᵀ H F − I).
    fn energy_gradient(self, f: Ruler) -> (f64, Ruler) {
        let apply = |[x, y]: Vec2| [self.xx * x + self.xy * y, self.xy * x + self.yy * y];
        let hf = Ruler {
            x: apply(f.x),
            y: apply(f.y),
        };
        let a = dot(f.x, hf.x) - 1.;
        let b = 0.5 * (dot(f.x, hf.y) + dot(f.y, hf.x));
        let d = dot(f.y, hf.y) - 1.;
        (
            0.25 * (a * a + 2. * b * b + d * d),
            Ruler {
                x: hf.mark([a, b]),
                y: hf.mark([b, d]),
            },
        )
    }
}

impl Bench {
    /// Release an initially unstrained ruler in a uniformly translating
    /// medium. Find the equilibrium by reducing its elastic energy, with
    /// both shear and normal deformations allowed. This models preparation,
    /// not the energy budget of the subsequent optical experiment.
    pub fn relax(self, binding: Material) -> Result<Equilibrium, &'static str> {
        let b = binding.speed();
        let u = self.wind.speed() / b;
        if u >= 1. {
            return Err("steady binding requires motion slower than the binding field");
        }
        let [x, y] = self.wind.components().map(|v| v / b);
        let det = (1. - u) * (1. + u);
        let h = Metric {
            xx: (1. - y * y) / det,
            xy: x * y / det,
            yy: (1. - x * x) / det,
        };
        let mut f = Ruler::RIGID;
        let initial_energy = h.energy_gradient(f).0;
        for steps in 0..256 {
            let (energy, grad) = h.energy_gradient(f);
            let residual = 2. * energy.sqrt();
            if residual <= 1e-13 {
                return Ok(Equilibrium {
                    ruler: f,
                    steps,
                    initial_energy,
                    final_energy: energy,
                    residual,
                });
            }
            // Bound the step using the largest eigenvalue of H and
            // reject a reflected cell or an uphill update.
            let mut rate = 0.4 * det / (1. + residual);
            let mut trial = None;
            for _ in 0..24 {
                let move_column = |a: Vec2, g: Vec2| [a[0] - rate * g[0], a[1] - rate * g[1]];
                let next = Ruler {
                    x: move_column(f.x, grad.x),
                    y: move_column(f.y, grad.y),
                };
                if next.area() > 0. && h.energy_gradient(next).0 < energy {
                    trial = Some(next);
                    break;
                }
                rate *= 0.5;
            }
            f = trial.ok_or("binding relaxation stalled")?;
        }
        Err("binding relaxation did not converge")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_matches_independent_energy_differences_under_shear() {
        let h = Metric {
            xx: 1.4,
            xy: -0.15,
            yy: 1.1,
        };
        let f = Ruler {
            x: [0.9, 0.17],
            y: [-0.1, 0.8],
        };
        let (_, g) = h.energy_gradient(f);
        for col in 0..2 {
            for row in 0..2 {
                let perturb = |delta| {
                    let mut p = f;
                    if col == 0 {
                        p.x[row] += delta;
                    } else {
                        p.y[row] += delta;
                    }
                    h.energy_gradient(p).0
                };
                let numeric = (perturb(1e-6) - perturb(-1e-6)) / 2e-6;
                let analytic = [g.x, g.y][col][row];
                assert!((numeric - analytic).abs() < 1e-9);
            }
        }
    }
}
