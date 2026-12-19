//! An inertial response of the whole medium. There are no event times or
//! labels here. In units of its response time the strain q moves with
//! speed p, with p' = |Z1|^2 - q - 2 damping p. It may overshoot.
use super::{Drive, Motion, Passage, Response, Spectrum, Velocity};
use crate::Result;

/// Constitutive parameters. The time constant and damping are dimensionless.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Relaxation {
    pub time: f64,
    pub damping: f64,
}

impl Default for Relaxation {
    fn default() -> Self {
        Self {
            time: 1.,
            damping: 0.05,
        }
    }
}

/// One distribution and a single, spatially shared pair of scalars.
/// The field must have the fixed second-harmonic coefficient of the
/// material. While coupled, the effective coefficient is that value times q².
#[derive(Clone, Debug, PartialEq)]
pub struct Inertial {
    field: Motion,
    response: Relaxation,
    state: [f64; 2],
}

impl Inertial {
    pub fn new(field: Motion, response: Relaxation, state: [f64; 2]) -> Result<Self> {
        if field.law.response != Response::Constant
            || !response.time.is_finite()
            || response.time <= 0.
            || !response.damping.is_finite()
            || response.damping < 0.
            || !state.iter().all(|v| v.is_finite())
        {
            return Err("invalid inertial preparation");
        }
        Ok(Self {
            field,
            response,
            state,
        })
    }
    pub fn field(&self) -> &Motion {
        &self.field
    }
    /// Return the strain and its velocity in units of the response time.
    pub fn state(&self) -> [f64; 2] {
        self.state
    }
    pub fn response(&self) -> Relaxation {
        self.response
    }
    fn derivative(
        &self,
        d: &Spectrum,
        [q, p]: [f64; 2],
        dt: f64,
    ) -> Result<(Velocity, Spectrum, [f64; 2])> {
        let (v, k) = self
            .field
            .flow(d, Drive::default(), self.field.law.second * q * q, dt)?;
        let Relaxation { time, damping } = self.response;
        Ok((
            v,
            k,
            [p / time, (d.z[1].norm() - q - 2. * damping * p) / time],
        ))
    }
    /// Advance spectrum and both scalars together at all four RK4 stages.
    /// The same stage velocities are available to passive audits.
    pub fn step(&mut self, dt: f64) -> Result<Passage> {
        let angle = self.field.law.spin * dt;
        if !(dt > 0.
            && dt.is_finite()
            && angle.is_finite()
            && dt * (1. + 2. * self.response.damping) <= self.response.time)
        {
            return Err("invalid inertial time step");
        }
        let d = &self.field.density;
        let h = dt * 0.5;
        let base = self.state;
        let add = |k: [f64; 2], s: f64| [base[0] + s * k[0], base[1] + s * k[1]];
        let (u, a, sa) = self.derivative(d, base, dt)?;
        let (v, b, sb) = self.derivative(&d.add(&a, h), add(sa, h), dt)?;
        let (w, c, sc) = self.derivative(&d.add(&b, h), add(sb, h), dt)?;
        let (x, e, se) = self.derivative(&d.add(&c, dt), add(sc, dt), dt)?;
        let flow = Passage::new(
            [u, v, w, x],
            dt,
            angle,
            self.field.law.diffusion,
            self.field.order(),
        );
        let next = d.finish([&a, &b, &c, &e], flow);
        let state =
            std::array::from_fn(|i| base[i] + dt / 6. * (sa[i] + 2. * (sb[i] + sc[i]) + se[i]));
        next.validate()?;
        if !state.iter().all(|v| v.is_finite()) {
            return Err("non-finite strain state");
        }
        self.field.density = next;
        self.state = state;
        Ok(flow)
    }
}
