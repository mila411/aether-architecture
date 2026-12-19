//! Identical local actuators, with no latch, timer or absolute orientation.
//! The apparatus can turn an existing tangential motion into axial motion.
//! Its support accepts angular momentum. No optical variable is assigned.
use super::{Cell, Result};

/// Uniform feedback attached for the duration of an experiment. Removing
/// the apparatus leaves only the current material. Gain is not saved.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Amplifier(f64);

impl Amplifier {
    pub const OFF: Self = Self(0.);
    pub const STANDARD: Self = Self(1.4);

    pub fn new(gain: f64) -> Result<Self> {
        if gain.is_finite() && gain >= 0. {
            Ok(Self(gain))
        } else {
            Err("gain must be finite and non-negative")
        }
    }

    pub fn gain(self) -> f64 {
        self.0
    }

    /// Exact flow for a fixed q. Let t be tangential speed, z axial
    /// speed, r planar radius. t' = −G r² t z², z' = G r² z t².
    /// t²+z² and the radial component are invariant. The ratio z/t
    /// grows by exp(G r² (t²+z²) dt), retaining both signs.
    pub(super) fn turn(self, c: &mut Cell, dt: f64) -> Result<()> {
        if self == Self::OFF || c.site.p[2] == 0. {
            return Ok(());
        }
        let [x, y, _] = c.site.q;
        let r = x.hypot(y);
        if r == 0. {
            return Ok(());
        }
        let [a, b] = [-y / r, x / r];
        let [px, py, z] = c.site.p;
        let t = a * px + b * py;
        if t == 0. {
            return Ok(());
        }
        let speed = t.hypot(z);
        let s = self.0 * dt * (r * speed).powi(2);
        if !(0.0..=1.).contains(&s) {
            return Err("unresolved amplifier, reduce time step or gain");
        }
        // Rationalise 1/sqrt(1+d) - 1 so a tiny z cannot cause an
        // order-epsilon change in t each time through the apparatus.
        let d = (2. * s).exp_m1() * (z / speed).powi(2);
        let scale = (1. + d).sqrt();
        let delta = -t * d / (scale * (1. + scale));
        c.site.p = [px + a * delta, py + b * delta, z * (s.exp() / scale)];
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actuator_only_steers_existing_motion() -> Result<()> {
        let amp = Amplifier::STANDARD;
        for sign in [-1., 1.] {
            let mut c = Cell::default();
            c.site.q = [0.6, 0.8, -0.4];
            c.site.p = [sign * 0.7, sign * 0.2, -sign * 0.03];
            let initial = c;
            let norm2 = |c: Cell| c.site.p.iter().map(|v| v * v).sum::<f64>();
            let radial = |c: Cell| 0.6 * c.site.p[0] + 0.8 * c.site.p[1];
            let t = c.site.spin();
            let z = c.site.p[2];
            let dt = 0.12;
            amp.turn(&mut c, dt)?;
            assert_eq!(c.site.q, initial.site.q);
            assert!((norm2(initial) - norm2(c)).abs() < 1e-15);
            assert!((radial(initial) - radial(c)).abs() < 1e-15);
            assert!(c.site.spin().abs() < t.abs());
            assert!(
                (c.site.p[2] * t / (c.site.spin() * z) - (amp.gain() * dt * (t * t + z * z)).exp())
                    .abs()
                    < 1e-15
            );
            let mut split = initial;
            amp.turn(&mut split, 0.5 * dt)?;
            amp.turn(&mut split, 0.5 * dt)?;
            for (a, b) in c.site.p.into_iter().zip(split.site.p) {
                assert!((a - b).abs() < 1e-15);
            }
        }
        Ok(())
    }
}
