//! A separate kinematic experiment in the medium's rest frame. Mirrors
//! and the splitter move together. No lattice, diffraction or clock model.

/// Lengths in units of the resting arm length L, times in L/c.
#[derive(Debug)]
pub struct Trip {
    pub out: f64,
    pub back: f64,
}

impl Trip {
    pub fn total(&self) -> f64 {
        self.out + self.back
    }
}

pub struct Experiment {
    pub beta: f64,
    pub length: f64,
    pub parallel: Trip,
    pub transverse: Trip,
}

// Positive root of |(dx,dy) + (β t,0)|² = t². Compute each of the
// four legs by hitting a moving endpoint, independently of the closed
// expressions for the two round trips. A retroreflector redirects the ray.
fn flight(dx: f64, dy: f64, beta: f64) -> f64 {
    let s = 1. - beta * beta;
    let root = (dx * dx + s * dy * dy).sqrt();
    if beta * dx >= 0. {
        (root + beta * dx) / s
    } else {
        (dx * dx + dy * dy) / (root - beta * dx)
    }
}

pub fn experiment(beta: f64, contract: bool) -> Experiment {
    assert!(beta.abs() < 1.);
    let length = if contract {
        (1. - beta * beta).sqrt()
    } else {
        1.
    };
    let arm = |x: f64, y: f64| Trip {
        out: flight(x, y, beta),
        back: flight(-x, -y, beta),
    };
    Experiment {
        beta,
        length,
        parallel: arm(length, 0.),
        transverse: arm(0., 1.),
    }
}

pub fn sweep() -> Vec<Experiment> {
    (0..=60)
        .flat_map(|i| {
            let beta = i as f64 / 100.;
            [experiment(beta, false), experiment(beta, true)]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn travel_times_follow_the_moving_targets_and_the_closed_solution() {
        for exp in sweep() {
            let s = 1. - exp.beta * exp.beta;
            assert!((exp.parallel.total() - 2. * exp.length / s).abs() < 1e-14);
            assert!((exp.transverse.total() - 2. / s.sqrt()).abs() < 1e-14);
            for (t, dx, dy) in [
                (exp.parallel.out, exp.length, 0.),
                (exp.parallel.back, -exp.length, 0.),
                (exp.transverse.out, 0., 1.),
                (exp.transverse.back, 0., -1.),
            ] {
                assert!(((dx + exp.beta * t).hypot(dy) - t).abs() < 1e-14);
            }
        }
    }

    #[test]
    fn contraction_changes_the_prediction() {
        let rigid = experiment(0.6, false);
        assert!((rigid.parallel.total() - 3.125).abs() < 1e-14);
        assert!((rigid.transverse.total() - 2.5).abs() < 1e-14);
        let shortened = experiment(0.6, true);
        assert!((shortened.parallel.total() - shortened.transverse.total()).abs() < 1e-14);
    }

    #[test]
    fn rigid_model_has_the_expected_small_speed_rotation_shift() {
        // D/λ ≈ 2×10^7, v/c ≈ 10^-4. Idealized prediction, not a measured shift.
        let m = experiment(1e-4, false);
        let fringes = 2. * 2e7 * (m.parallel.total() - m.transverse.total());
        assert!((fringes - 0.4).abs() < 1e-6);
    }
}

// In lab coordinates the same apparatus is stationary and the wind is
// reversed. Check each individual flight before adding the return legs.
#[test]
fn moving_aether_and_moving_apparatus_agree() {
    use aether_optics::{ArmLaw, Material, Michelson, Wind, C};

    for beta in [-0.92, -0.5, 0., 0.0001, 0.6, 0.95] {
        for law in [ArmLaw::Rigid, ArmLaw::Contracted] {
            let device = experiment(beta, law == ArmLaw::Contracted);
            let wind = Wind::new(-beta, 0.).unwrap();
            let lab = Michelson::new(Material::REFERENCE, wind, 1., 1., law)
                .unwrap()
                .observe(0.)
                .unwrap();
            for (arm, echo) in [(device.parallel, lab.a), (device.transverse, lab.b)] {
                assert!((arm.out - echo.outward.seconds * C).abs() < 1e-13);
                assert!((arm.back - echo.inward.seconds * C).abs() < 1e-13);
            }
        }
    }
}
