//! Recovery of the material reference and controlled heat impulses.
//! Heat changes the mobility. The force driving recovery comes from
//! energy stored during deformation. See docs/notes/ANNEALING.md.

use super::{ElasticSheet, ThermalNode};

/// Additional storage in the relaxed metric, relative to the initial
/// configuration. Both memory coefficients are dimensionless. Enable
/// after [ElasticSheet::with_viscoplasticity]. All zeros keep the
/// original irreversible law and constant flow times.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Annealing {
    /// Strength of the preference for an isotropic rest metric, relative
    /// to the cold shear modulus. The shear yield threshold still applies.
    pub shear_memory: f64,
    /// Strength of the preference for the initial rest area relative to
    /// the small-strain bulk modulus. Positive enables reverse flow.
    /// Requires [super::Compaction]. Zero keeps one-way compaction.
    pub area_memory: f64,
    /// Activation energy divided by the thermal energy at T₀ = 1.
    /// Multiplies the local flow rates by exp(Q (1 − 1/T)).
    pub activation: f64,
}

// Return the relaxed fraction for the local half-step. Use θ/(1+θ)
// to retain the sign of a small temperature change. Extremely slow or
// fast rates approach 0 or 1. An invalid temperature is never clamped.
pub(super) fn fraction(ambient_step: f64, activation: f64, rise: f64) -> Result<f64, &'static str> {
    if !(rise.is_finite() && rise > -1.) {
        return Err("invalid absolute temperature during structural relaxation");
    }
    if ambient_step == 0. {
        return Ok(0.);
    }
    let exponent = activation * (rise / (1. + rise));
    Ok(-(-(ambient_step * exponent.exp())).exp_m1())
}

impl<const N: usize> ElasticSheet<N> {
    /// Enable structural energy and thermally activated flow at tick zero.
    ///
    /// ```
    /// use aether_optics::{Annealing, Dissipation, ElasticSheet, Material, Viscoplasticity};
    /// let mut sheet = ElasticSheet::<1>::uniform(7, 5, Material::REFERENCE, 0.08)?
    ///     .with_dissipation(Dissipation::viscous(0.16))?
    ///     .with_viscoplasticity(Viscoplasticity::maxwell(4.))?
    ///     .with_annealing(Annealing {
    ///         shear_memory: 0.02, activation: 6., ..Default::default()
    ///     })?;
    /// sheet.pluck([3., 2.], [0.2])?;
    /// for _ in 0..30 { sheet.advance()?; }
    /// assert!(sheet.balance().hardening > 0.);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_annealing(mut self, law: Annealing) -> Result<Self, &'static str> {
        let p = self
            .thermal
            .as_mut()
            .and_then(|t| t.plasticity.as_mut())
            .ok_or("configure plastic flow before annealing")?;
        if self.tick != 0 {
            return Err("configure annealing at tick zero");
        }
        p.anneal(law, 0.5 * self.dt, &self.mesh)?;
        Ok(self)
    }

    /// Deposit nonnegative external energy at material nodes without
    /// advancing time, straining the medium or removing light. The callback
    /// receives the old thermal state once per visited node in row-major
    /// order. To raise the temperature by θ use `θ * node.capacity`.
    ///
    /// Returns the supplied energy. Like incident light, this is external
    /// input to [super::Balance::accounted_energy], separate from internal
    /// dissipation and bath exchange. A rejected impulse has no effect.
    pub fn deposit_heat(
        &mut self,
        mut supply: impl FnMut([usize; 2], ThermalNode) -> f64,
    ) -> Result<f64, &'static str> {
        let th = self
            .thermal
            .as_mut()
            .ok_or("assign heat capacity before heating")?;
        let mut total = 0.;
        let mut stored = 0.;
        for i in 0..th.energy.len() {
            let dq = supply([i % self.width, i / self.width], th.node(i));
            if !(dq >= 0. && dq.is_finite()) {
                return Err("expected finite nonnegative external heat");
            }
            th.scratch[i] = th.energy[i] + dq;
            total += dq;
            stored += th.scratch[i];
        }
        if !total.is_finite() || !stored.is_finite() {
            return Err("unrepresentable external heat");
        }
        th.validate_temperature()?;
        if total == 0. {
            return Ok(0.);
        }
        // D is independent of T at fixed positions and internal variables.
        // Keep the committed entropy reference. Refresh the forces with the
        // new temperatures, even for a pulse deposited between two kicks.
        if th.feedback.is_some() {
            th.begin_structure();
            self.scratch.copy_from_slice(&self.state);
            let branches = th.memory.as_ref().map(|m| m.state.as_slice());
            let potential = Self::internal(
                &self.mesh,
                self.lambda_ratio,
                &mut self.scratch,
                branches,
                Some(th),
            )?;
            std::mem::swap(&mut self.state, &mut self.scratch);
            self.potential = potential;
        }
        std::mem::swap(&mut th.energy, &mut th.scratch);
        Ok(total)
    }
}
