//! Local absorbers with two moving coordinates. Only mechanical motion
//! crosses a dark interval. Neither the exposure nor its time is stored.
//! Energies are in the same units as the two radiant streams.
use super::{Medium, Result};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

pub mod recall;
mod trace;
pub use trace::Trace;

/// At rest until excited. Both quadratures use energy-normalized units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mode {
    pub displacement: f64,
    pub velocity: f64,
}

impl Mode {
    pub fn energy(self) -> f64 {
        self.displacement.powi(2) + self.velocity.powi(2)
    }

    fn rotate(&mut self, (s, c): (f64, f64)) {
        let (q, p) = (self.displacement, self.velocity);
        self.displacement = c * q + s * p;
        self.velocity = c * p - s * q;
    }
    fn attenuate(&mut self, factor: f64) {
        self.displacement *= factor;
        self.velocity *= factor;
    }
}

/// Amplitude rates per unit time. Radiation acts only on velocity.
/// Intrinsic loss acts on both coordinates, even in darkness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response {
    pub turns: f64,
    pub radiation: f64,
    pub loss: f64,
}

impl Default for Response {
    fn default() -> Self {
        Self {
            turns: 1.,
            radiation: 2.,
            loss: 0.,
        }
    }
}

impl Response {
    fn validate(self) -> Result {
        if [self.turns, self.radiation, self.loss]
            .iter()
            .all(|v| (0.0..=100.).contains(v))
        {
            Ok(())
        } else {
            Err("invalid internal response")
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Transfer {
    pub heat: f64,
    pub emitted: f64,
}

/// One localized excitation per absorbing phase. No intensity map,
/// orientation bit, partner, or reference to the old sea survives here.
#[derive(Clone, Debug, PartialEq)]
pub struct Witness(Vec<Mode>);

impl Witness {
    /// Single exposure of initially empty modes. The pre-existing static
    /// deposits of the old instrument cannot be spent here.
    pub fn capture(sea: &mut Medium, fractions: &[f64]) -> Result<Self> {
        sea.check_mask(fractions)?;
        let mut modes = Vec::with_capacity(sea.cells.len());
        for (cell, &f) in sea.cells.iter_mut().zip(fractions) {
            let [a, b] = cell.light.map(|e| (e * f).sqrt());
            modes.push(Mode {
                displacement: (a + b) * FRAC_1_SQRT_2,
                velocity: (a - b) * FRAC_1_SQRT_2,
            });
            for x in &mut cell.light {
                *x *= 1. - f;
            }
        }
        Ok(Self(modes))
    }

    pub fn modes(&self) -> &[Mode] {
        &self.0
    }

    pub fn energy(&self) -> f64 {
        self.0.iter().map(|m| m.energy()).sum::<f64>() / self.0.len() as f64
    }

    /// Intervention which keeps the energy of every pixel, erasing
    /// direction and internal phase. No external reference in a free step.
    pub fn reset_phase(&mut self) {
        for m in &mut self.0 {
            m.displacement = m.energy().sqrt();
            m.velocity = 0.;
        }
    }

    /// Local saturation on a calibration fork or a fresh exposure.
    /// The clipping removes energy as heat. It never amplifies a mode.
    /// The reset control gives every survivor the same mechanical phase.
    pub fn saturate(&mut self, ceilings: &[f64], reset: bool) -> Result<f64> {
        if ceilings.len() != self.0.len() || ceilings.iter().any(|x| !x.is_finite() || *x < 0.) {
            return Err("invalid local ceiling");
        }
        let mut heat = 0.;
        for (m, &cap) in self.0.iter_mut().zip(ceilings) {
            let before = m.energy();
            let after = cap.min(before);
            heat += before - after;
            if after == 0. {
                *m = Mode::default();
            } else if reset {
                m.displacement = after.sqrt();
                m.velocity = 0.;
            } else if after < before {
                m.attenuate((after / before).sqrt());
            }
        }
        Ok(heat / self.0.len() as f64)
    }

    /// Irreversible loss. The return value goes to the heat account.
    pub fn quench(&mut self) -> f64 {
        let heat = self.energy();
        self.0.fill(Mode::default());
        heat
    }

    /// Exact isolated evolution, with the radiating port shut. Returns heat.
    pub fn hold(&mut self, response: Response, duration: f64) -> Result<f64> {
        response.validate()?;
        if !(0.0..=1e6).contains(&duration) {
            return Err("invalid dark interval");
        }
        let factor = (-response.loss * duration).exp();
        let heat = self.energy() * -(-2. * response.loss * duration).exp_m1();
        let rotation = (TAU * (response.turns * duration).fract()).sin_cos();
        for m in &mut self.0 {
            m.rotate(rotation);
            m.attenuate(factor);
        }
        Ok(heat)
    }

    /// Pay for the next local light source. One material time step, before
    /// transport. Split the free rotation symmetrically around the radiation
    /// loss. Isotropic heat loss commutes with both in the mode evolution.
    pub fn radiate(&mut self, sea: &mut Medium, response: Response) -> Result<Transfer> {
        response.validate()?;
        if self.0.len() != sea.cells.len() {
            return Err("different phase mesh at emission");
        }
        let dt = sea.law.dt();
        let rotation = (0.5 * TAU * response.turns * dt).sin_cos();
        let decay = (-0.5 * response.loss * dt).exp();
        let heating = -(-response.loss * dt).exp_m1();
        let leaking = -(-2. * response.radiation * dt).exp_m1();
        let leak = (-response.radiation * dt).exp();
        let mut flow = Transfer::default();
        for (m, c) in self.0.iter_mut().zip(&mut sea.cells) {
            flow.heat += m.energy() * heating;
            m.attenuate(decay);
            m.rotate(rotation);
            let paid = m.velocity.powi(2) * leaking;
            m.velocity *= leak;
            m.rotate(rotation);
            flow.heat += m.energy() * heating;
            m.attenuate(decay);
            flow.emitted += paid;
            for x in &mut c.light {
                *x += 0.5 * paid;
            }
        }
        flow.heat /= self.0.len() as f64;
        flow.emitted /= self.0.len() as f64;
        Ok(flow)
    }
}
