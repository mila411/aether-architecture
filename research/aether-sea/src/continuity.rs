//! Motion without persistent grains.
//!
//! The medium stores one real, periodic distribution of rotational activity
//! as complex moments, and optionally a scalar delayed response. No locations,
//! individual oscillators, successor links, clocks or optical records. An
//! angle is an internal phase, not the location of a carrier. A common phase
//! space and an integration parameter are still assumed.
//!
//! [Motion::step] never looks for an object. [Motion::islands] searches a
//! single snapshot from scratch. [Passage] can transport a diagnostic
//! distribution afterwards, with no path back into the equation of motion.
//!
//! ```
//! use aether_sea::continuity::{Drive, Law, Motion};
//! let mut field = Motion::ripple(48, Law::default(), 0.01, 0.)?;
//! assert_eq!(field.strain(), None);
//! assert!(field.islands(2.5, 256)?.is_empty());
//! for _ in 0..1000 { field.step(0.005, Drive::default())?; }
//! let one = field.islands(2.5, 256)?;
//! assert_eq!(one.len(), 1);
//! let mut audit = field.restrict(&one[0])?;
//! for _ in 0..300 {
//!     let flow = field.step(0.005, Drive::default())?;
//!     audit.follow(flow)?;
//! }
//! let two = field.islands(2.5, 256)?;
//! assert_eq!(two.len(), 2);
//! for region in &two {
//!     assert!(audit.inside(region) > 0.);
//! }
//! # Ok::<(), &'static str>(())
//! ```
mod inertia;
pub mod local;
mod modes;
pub use inertia::{Inertial, Relaxation};
mod sight;
mod transport;

use crate::Result;
use modes::{Mode, Spectrum};
pub use sight::{Glow, Island, Light};
use transport::Velocity;
pub use transport::{Passage, Portion};

/// How the second harmonic responds to the present motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Response {
    /// No adaptation and no auxiliary state.
    Constant,
    /// Use |Z₁|⁴ immediately. Only the spectrum persists.
    Instant,
    /// Use q² with q relaxing towards |Z₁|² over the given interval.
    Delayed(f64),
}

/// A signed second harmonic and this particular response are hypotheses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub diffusion: f64,
    pub first: f64,
    pub second: f64,
    pub response: Response,
    /// Angular frequency of the entire medium, factored out exactly.
    pub spin: f64,
}

impl Default for Law {
    fn default() -> Self {
        Self {
            diffusion: 0.1,
            first: 2.,
            second: -16.,
            response: Response::Instant,
            spin: 1.,
        }
    }
}

impl Law {
    /// Optional slow response to extend the lifetime of the first crest.
    pub fn delayed() -> Self {
        Self {
            response: Response::Delayed(8.),
            ..Self::default()
        }
    }
}

/// Optical torque in phase with the first mean field and in quadrature.
/// This is an external exposure, identical everywhere. The zero drive
/// suffices for both concentration and division.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drive {
    pub focus: f64,
    pub twist: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Motion {
    law: Law,
    density: Spectrum,
    strain: Option<f64>,
}

impl Motion {
    /// Unit mean, with a weak first harmonic. Zero amplitude is an exact
    /// homogeneous control. There is no second harmonic at preparation.
    pub fn ripple(order: usize, law: Law, amplitude: f64, phase: f64) -> Result<Self> {
        if !(0. ..=0.5).contains(&amplitude) || !phase.is_finite() {
            return Err("invalid ripple");
        }
        let mut modes = Spectrum::empty(order)?;
        modes.z[0] = Mode(1., 0.);
        modes.z[1] = Mode::turn(phase) * amplitude;
        Self::new(
            law,
            modes,
            matches!(law.response, Response::Delayed(_)).then_some(0.),
        )
    }

    fn new(law: Law, density: Spectrum, strain: Option<f64>) -> Result<Self> {
        let valid_response = match (law.response, strain) {
            (Response::Delayed(tau), Some(q)) => {
                tau.is_finite() && tau > 0. && (0. ..=1.).contains(&q)
            }
            (Response::Constant | Response::Instant, None) => true,
            _ => false,
        };
        if !(law.diffusion > 0.
            && law.diffusion.is_finite()
            && law.first.is_finite()
            && law.second.is_finite()
            && law.spin.is_finite()
            && valid_response)
        {
            return Err("invalid constitutive coefficients");
        }
        Ok(Self {
            law,
            density,
            strain,
        })
    }

    /// Prepare from an instantaneous spectrum, including its unit zeroth
    /// mode. A sampled positivity check is a guard, not a positivity proof.
    pub fn from_moments(law: Law, moments: &[[f64; 2]], strain: Option<f64>) -> Result<Self> {
        let mut density = Spectrum::empty(moments.len().saturating_sub(1))?;
        for (z, &[x, y]) in density.z.iter_mut().zip(moments) {
            *z = Mode(x, y);
        }
        density.validate()?;
        let field = Self::new(law, density, strain)?;
        if field.minimum(1024)? < -1e-8 {
            return Err("negative initial density");
        }
        Ok(field)
    }

    /// Entire instantaneous state, together with [Self::strain]. The law
    /// and any future illumination must be specified separately.
    pub fn moments(&self) -> Vec<[f64; 2]> {
        self.density
            .active()
            .iter()
            .map(|&Mode(x, y)| [x, y])
            .collect()
    }

    pub fn strain(&self) -> Option<f64> {
        self.strain
    }
    pub fn order(&self) -> usize {
        self.density.order
    }
    pub fn mean_phase(&self) -> f64 {
        self.density.z[1].angle()
    }
    pub fn coherence(&self) -> f64 {
        self.density.z[1].abs()
    }
    pub fn harmonic(&self, m: usize) -> Option<f64> {
        self.density.active().get(m).map(|z| z.abs())
    }

    /// Relative intensity. Its integral with respect to dφ/(2π) is one.
    pub fn intensity(&self, phase: f64) -> f64 {
        self.density.at(phase)
    }

    /// Angular derivative of the reconstructed distribution. This reads
    /// the field directly, independently of optical sensitivity.
    pub fn gradient(&self, phase: f64) -> f64 {
        self.density.derivative(phase)
    }

    fn slope(
        &self,
        density: &Spectrum,
        q: f64,
        drive: Drive,
        dt: f64,
    ) -> Result<(Velocity, Spectrum, f64)> {
        let law = self.law;
        let (strength, dq) = match law.response {
            Response::Constant => (law.second, 0.),
            Response::Instant => (law.second * density.z[1].norm().powi(2), 0.),
            Response::Delayed(tau) => (law.second * q * q, (density.z[1].norm() - q) / tau),
        };
        let (velocity, slope) = self.flow(density, drive, strength, dt)?;
        Ok((velocity, slope, dq))
    }

    fn flow(
        &self,
        density: &Spectrum,
        drive: Drive,
        strength: f64,
        dt: f64,
    ) -> Result<(Velocity, Spectrum)> {
        let law = self.law;
        let velocity = Velocity {
            first: Mode(law.first + drive.focus, drive.twist) * density.z[1],
            second: density.z[2] * strength,
        };
        let n = self.order() as f64;
        // Conservative step guard. Also checks intermediate stages of RK4.
        let rate = n * (n * law.diffusion + velocity.first.abs() + velocity.second.abs());
        if !rate.is_finite() || rate * dt > 2.6 {
            return Err("reduce the step for this spectrum or drive");
        }
        Ok((velocity, velocity.slope(density, law.diffusion)))
    }

    /// Advance the continuum by one RK4 step. No age or event counter is
    /// advanced. On error the old field is retained. A spectral truncation
    /// can ring, so check resolution and the minimum in quantitative runs.
    pub fn step(&mut self, dt: f64, drive: Drive) -> Result<Passage> {
        let angle = self.law.spin * dt;
        if !dt.is_finite()
            || dt <= 0.
            || !angle.is_finite()
            || matches!(self.law.response,Response::Delayed(tau) if dt>tau)
        {
            return Err("invalid integration step");
        }
        let d = &self.density;
        let q = self.strain.unwrap_or(0.);
        let h = dt * 0.5;
        let (u, a, qa) = self.slope(d, q, drive, dt)?;
        let (v, b, qb) = self.slope(&d.add(&a, h), q + h * qa, drive, dt)?;
        let (w, c, qc) = self.slope(&d.add(&b, h), q + h * qb, drive, dt)?;
        let (x, e, qe) = self.slope(&d.add(&c, dt), q + dt * qc, drive, dt)?;
        let passage = Passage::new([u, v, w, x], dt, angle, self.law.diffusion, self.order());
        let next = d.finish([&a, &b, &c, &e], passage);
        let strain = q + dt / 6. * (qa + 2. * qb + 2. * qc + qe);
        next.validate()?;
        if !(0. ..=1.).contains(&strain) {
            return Err("strain escaped its physical range");
        }
        self.density = next;
        if let Some(old) = &mut self.strain {
            *old = strain;
        }
        Ok(passage)
    }
}
