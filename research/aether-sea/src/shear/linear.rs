//! Infinitesimal plane shear in a uniform, resting continuum. These
//! calculations do not drive the lattice or fit the motion of a core.
use super::Shear;
use crate::Result;

/// Linear Maxwell element, with the permanent springs excluded. For a
/// prescribed real angular frequency the forward wave has the form
/// `exp(-attenuation*x) cos(omega*t - wavenumber*x)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearResponse {
    /// In-phase shear modulus.
    pub storage: f64,
    /// Quadrature modulus in the positive frequency convention.
    pub loss: f64,
    pub wavenumber: f64,
    /// Inverse attenuation length for amplitude, not power.
    pub attenuation: f64,
}

fn positive(x: f64) -> bool {
    x.is_finite() && x > 0.
}

impl LinearResponse {
    /// Shortest relaxation time retaining at least `fraction` of the
    /// amplitude at `distance` in a medium with high-frequency speed
    /// `speed`. This condition alone does not fix the phase speed.
    pub fn minimum_tau(speed: f64, omega: f64, distance: f64, fraction: f64) -> Result<f64> {
        if ![speed, omega, distance, fraction].into_iter().all(positive) || fraction >= 1. {
            return Err(
                "expected positive speed, angular frequency, distance and 0 < fraction < 1",
            );
        }
        let rate = -fraction.ln() * speed / distance;
        let tau = 0.5 / rate / (rate / omega).hypot(1.);
        if !positive(tau) {
            return Err("relaxation time outside floating point range");
        }
        Ok(tau)
    }
}

impl Shear {
    /// The linearization at zero elastic strain is independent of the
    /// thinning parameter. Motion in the background can change it.
    pub fn linear_response(self, omega: f64) -> Result<LinearResponse> {
        self.validate()?;
        if !positive(omega) {
            return Err("expected positive angular frequency");
        }
        let x = omega * self.tau;
        let amp = x.hypot(1.);
        let radius = ((1. + x.recip().hypot(1.)) * 0.5).sqrt();
        let r = LinearResponse {
            storage: self.rigidity * (x / amp).powi(2),
            loss: self.rigidity * (x / amp) / amp,
            wavenumber: omega / self.speed() * radius,
            // Avoid subtracting almost equal squares in the weak-loss limit.
            attenuation: 0.5 / (self.speed() * self.tau * radius),
        };
        if ![r.storage, r.loss, r.wavenumber, r.attenuation]
            .into_iter()
            .all(positive)
        {
            return Err("response outside floating point range");
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Axes;

    const S: Shear = Shear {
        density: 0.25,
        rigidity: 4.,
        tau: 2.,
        axes: Axes::All,
        thinning: None,
    };

    #[test]
    fn the_range_bound_is_sharp_for_the_linear_medium() -> Result {
        for (omega, distance, fraction) in [(0.05, 10., 0.2), (8., 10., 0.5), (8., 1e4, 0.999)] {
            let c = S.speed();
            let tau = LinearResponse::minimum_tau(c, omega, distance, fraction)?;
            let law = Shear { tau, ..S };
            let r = law.linear_response(omega)?;
            let (q, a) = (r.wavenumber, r.attenuation);
            assert!(((q * q - a * a) * (c / omega).powi(2) - 1.).abs() < 1e-12);
            assert!((2. * q * a * c * c * tau / omega - 1.).abs() < 1e-12);
            assert!(((-a * distance).exp() - fraction).abs() < 1e-13);
            let shorter = Shear {
                tau: 0.999 * tau,
                ..law
            }
            .linear_response(omega)?;
            assert!((-shorter.attenuation * distance).exp() < fraction);
        }
        for bad in [0., -1., f64::NAN, f64::INFINITY] {
            assert!(S.linear_response(bad).is_err());
            assert!(LinearResponse::minimum_tau(4., 8., bad, 0.5).is_err());
            assert!(LinearResponse::minimum_tau(4., 8., 10., bad).is_err());
        }
        assert!(LinearResponse::minimum_tau(4., 8., 10., 1.).is_err());
        Ok(())
    }

    #[test]
    fn rotating_bond_exposes_a_weak_probe_to_a_shorter_relaxation() {
        // A circular jump in x,y has a steady solution with constant
        // relaxation rate. A tiny orthogonal probe cannot change that
        // rate to first order. Solve the scalar equation independently.
        let orbit: f64 = 0.69;
        let radius: f64 = 0.1;
        let y: f64 = 2e-6;
        let w: f64 = 8.;
        let probe: f64 = 1e-10;
        for axes in [Axes::All, Axes::Split] {
            let s = Shear {
                axes,
                thinning: Some(y),
                ..S
            };
            let (mut lo, mut hi) = (1. / s.tau, (1. + (radius / y).powi(2)) / s.tau);
            for _ in 0..90 {
                let l = 0.5 * (lo + hi);
                if (l * s.tau - 1.) * (l * l + orbit * orbit) > (radius * orbit / y).powi(2) {
                    hi = l;
                } else {
                    lo = l;
                }
            }
            let rate = if axes == Axes::All { hi } else { 1. / s.tau };
            let expected = w / w.hypot(rate);
            let strain = radius * orbit / orbit.hypot(hi);
            let mut previous = f64::INFINITY;
            for n in [22, 88, 352, 1408] {
                let dt = std::f64::consts::TAU / (w * n as f64);
                let event = s.event(1., dt);
                let mut a = [0.; 5];
                let (mut abscissa, mut ordinate) = (0., 0.);
                let warm = 64 * n;
                for i in 0..warm + n {
                    let t = (i as f64 + 0.5) * dt;
                    let (v, u) = (t * orbit).sin_cos();
                    let (sin, cos) = (t * w).sin_cos();
                    let d = [radius * u, radius * v, 0., probe * cos, 0.];
                    let z = event.transfer([0.; 5], d, a);
                    a = z.natural;
                    if i >= warm {
                        // Use the stress which actually imparts momentum.
                        let jump = z.impulse.map(|p| p * s.density / (dt * s.rigidity));
                        assert!((jump[0].hypot(jump[1]) / strain - 1.).abs() < 0.01 / (n as f64));
                        abscissa += jump[3] * cos;
                        ordinate += jump[3] * sin;
                    }
                }
                let measured = 2. * abscissa.hypot(ordinate) / (n as f64 * probe);
                let error = (measured / expected - 1.).abs();
                eprintln!("{axes:?} dt={dt:.8} predicted={expected:.9} measured={measured:.9}");
                assert!(error < 0.1 * previous && error < 0.008);
                previous = error;
            }
            assert!(previous < 2e-6);
        }
    }

    #[test]
    fn measured_bond_stress_follows_the_predicted_complex_modulus() -> Result {
        // Prescribe a unit sinusoidal jump at the edge midpoint.
        // Only the constitutive integrator supplies its conjugate stress.
        use std::f64::consts::TAU;
        for w in [0.05, 0.69, 8.] {
            let n = 1024;
            let dt = TAU / (n as f64 * w);
            let law = S.event(1., dt);
            let mut natural = [0.; 5];
            let (mut storage, mut loss) = (0., 0.);
            let start = (32. * S.tau / dt).ceil() as usize;
            for i in 0..start + n {
                let angle = w * dt * (i as f64 + 0.5);
                let (sin, cos) = angle.sin_cos();
                let mut jump = [0.; 5];
                jump[3] = cos;
                let update = law.transfer([0.; 5], jump, natural);
                natural = update.natural;
                if i >= start {
                    let stress = S.density * update.impulse[3] / dt;
                    storage += 2. * stress * cos / n as f64;
                    loss -= 2. * stress * sin / n as f64;
                }
            }
            let r = S.linear_response(w)?;
            assert!((storage / r.storage - 1.).abs() < 8e-6);
            assert!((loss / r.loss - 1.).abs() < 8e-6);
        }
        Ok(())
    }
}
