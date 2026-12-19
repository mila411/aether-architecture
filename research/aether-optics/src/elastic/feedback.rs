//! Reversible thermoelastic coupling on the same material mesh.
//! The reference absolute temperature is one. The free energy of one
//! triangle is W₀ + θ D, plus the caloric term. θ = T − 1 and
//! D = a W₀ − β ln(J)/2. Auxiliary springs and the diagonal junction
//! network have fixed stiffness at fixed internal variables. Phase
//! entropy is accounted for separately during the junction reaction.

use super::plasticity::{Plasticity, RestShape};
use super::{filled, Branch, Dissipation, ElasticSheet, Node, Triangle};

/// Signed slopes per unit temperature rise. The cold material has T = 1.
/// Use after [ElasticSheet::with_dissipation]. All slopes default to zero.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThermalFeedback {
    /// Small-strain linear expansion coefficient of a free sheet.
    pub expansion: f64,
    /// Fractional slope of the elastic moduli, G/G₀ = 1 + a (T − 1).
    pub modulus_slope: f64,
    /// Logarithmic slope of all three viscosities. The auxiliary optical
    /// relaxation time scales too, keeping that spring stiffness fixed.
    /// The main flow times in [super::Viscoplasticity] and
    /// [ElasticSheet::with_transverse_flow] are specified independently.
    pub viscosity_slope: f64,
}

impl ThermalFeedback {
    pub(super) fn thermoelastic(self) -> bool {
        self.expansion != 0. || self.modulus_slope != 0.
    }

    pub(super) fn stiffness(self, rise: f64) -> f64 {
        1. + self.modulus_slope * rise
    }

    fn pressure_coefficient(self, tri: Triangle, lambda_ratio: f64) -> f64 {
        self.expansion * 2. * (1. + lambda_ratio) * tri.material.shear_modulus()
    }

    pub(super) fn transport(
        self,
        mut p: Dissipation,
        rise: f64,
    ) -> Result<Dissipation, &'static str> {
        let factor = self.viscosity_factor(rise)?;
        for value in [
            &mut p.shear_viscosity,
            &mut p.bulk_viscosity,
            &mut p.optical_viscosity,
            &mut p.optical_relaxation_time,
        ] {
            let scaled = *value * factor;
            if !scaled.is_finite() || (*value > 0. && scaled == 0.) {
                return Err("unrepresentable temperature-dependent viscosity");
            }
            *value = scaled;
        }
        Ok(p)
    }

    pub(super) fn viscosity_factor(self, rise: f64) -> Result<f64, &'static str> {
        let scale = (self.viscosity_slope * rise).exp();
        if scale.is_finite() && scale.recip().is_finite() {
            Ok(scale)
        } else {
            Err("temperature outside viscosity law")
        }
    }
}

/// Constitutive quantities at the quadrature point of a material element.
#[derive(Clone, Copy, Debug)]
pub(super) struct Response {
    pub scale: f64,
    pub pressure: f64,
    pub rest: RestShape,
    pub hardening: f64,
}

impl Response {
    pub const COLD: Self = Self {
        scale: 1.,
        pressure: 0.,
        rest: RestShape::VIRGIN,
        hardening: 0.,
    };
}

#[derive(Debug, Clone)]
pub(super) struct Coupling {
    pub law: ThermalFeedback,
    dt: f64,
    // Lump D onto the same vertices that hold heat capacity. Only
    // successfully committed states may supply the next entropy update.
    current: Vec<f64>,
    trial: Vec<f64>,
    // Allocated only when a temperature-dependent spring first flows.
    // Both reversible stages then use the same post-flow reference D.
    change: Vec<f64>,
}

impl<const N: usize> ElasticSheet<N> {
    /// Enable temperature feedback on an initially unstrained, cold sheet.
    /// Mass is attached to vertices. Expansion changes the area J and
    /// therefore the local density ρ₀/J without modifying any vertex mass.
    ///
    /// ```
    /// use aether_optics::{Dissipation, ElasticSheet, Material, ThermalFeedback};
    /// let mut s = ElasticSheet::<1>::uniform(7, 5, Material::REFERENCE, 0.05)?
    ///     .with_dissipation(Dissipation::viscous(0.2))?
    ///     .with_thermal_feedback(ThermalFeedback {
    ///         expansion: 0.04, modulus_slope: -0.3, viscosity_slope: 0.8,
    ///     })?;
    /// s.pluck([3., 2.], [0.2])?;
    /// for _ in 0..40 { s.advance()?; }
    /// let local = s.at([3., 2.]).unwrap();
    /// assert!(local.material.shear_modulus() < 1.);
    /// assert!(local.dissipation.shear_viscosity > 0.2);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_thermal_feedback(mut self, law: ThermalFeedback) -> Result<Self, &'static str> {
        if ![law.expansion, law.modulus_slope, law.viscosity_slope]
            .iter()
            .all(|v| v.is_finite())
        {
            return Err("expected finite thermal feedback coefficients");
        }
        let th = self
            .thermal
            .as_mut()
            .ok_or("assign heat capacity and dissipation first")?;
        if th.feedback.is_some()
            || self.potential.strain != 0.
            || self.potential.optical != 0.
            || th.energy.iter().any(|&q| q != 0.)
        {
            return Err("configure feedback once on a cold, unstrained sheet");
        }
        if law != ThermalFeedback::default() {
            let count = if law.thermoelastic() {
                self.state.len()
            } else {
                0
            };
            let coupling = Coupling {
                law,
                dt: self.dt,
                current: filled(count, 0.)?,
                trial: filled(count, 0.)?,
                change: Vec::new(),
            };
            for (i, &tri) in self.mesh.iter().enumerate() {
                coupling.response(
                    tri,
                    th.cells[i / 2],
                    self.lambda_ratio,
                    0.,
                    th.bonds.as_ref().map_or([0.; 2], |b| b.law.moduli()),
                )?;
            }
            th.feedback = Some(coupling);
        }
        Ok(self)
    }
}

impl Coupling {
    pub fn begin(&mut self) {
        self.change.fill(0.);
    }

    pub fn response(
        &self,
        tri: Triangle,
        p: Dissipation,
        lambda_ratio: f64,
        rise: f64,
        extra: [f64; 2],
    ) -> Result<Response, &'static str> {
        let scale = self.law.stiffness(rise);
        let beta = self.law.pressure_coefficient(tri, lambda_ratio);
        let rho = tri.material.density();
        let mu = tri.material.shear_modulus() * scale;
        let optical = mu + p.relaxation_modulus() + extra[1];
        // Small-strain longitudinal stiffness at constant entropy.
        let longitudinal = mu * (2. + lambda_ratio)
            + (1. + rise) * beta.powi(2) / (rho * p.specific_heat)
            + extra[0];
        if !(rise > -1.
            && mu > 0.
            && scale.is_finite()
            && (beta * rise).is_finite()
            && longitudinal.is_finite()
            && optical.is_finite())
        {
            return Err("temperature outside elastic law");
        }
        if self.dt * (longitudinal.max(optical) / rho).sqrt() > 0.25 {
            return Err("reduce Δt to resolve the temperature-dependent wave speed");
        }
        if self.law.viscosity_slope != 0. {
            self.law.transport(p, rise)?;
        }
        Ok(Response {
            scale,
            pressure: beta * rise,
            rest: RestShape::VIRGIN,
            hardening: 0.,
        })
    }

    // Entropy per node is C ln(T) − D. During the reversible drift it
    // stays fixed. This includes the work done by plucking or extracting
    // a wave. Plastic flow also moves the reference for this drift.
    pub fn adiabatic<const N: usize>(
        &mut self,
        mesh: &[Triangle],
        nodes: &[Node<N>],
        lambda_ratio: f64,
        energy: &mut [f64],
        capacity: &[f64],
        history: (Option<&Plasticity>, Option<&[Branch<N>]>),
    ) -> Result<(), &'static str> {
        if !self.law.thermoelastic() {
            return Ok(());
        }
        let (plasticity, flow) = history;
        self.trial.fill(0.);
        for (index, &tri) in mesh.iter().enumerate() {
            let g = tri
                .gradient(nodes)
                .ok_or("invalid thermoelastic triangle")?;
            let mu = tri.material.shear_modulus();
            let mut slope = -0.5 * self.law.pressure_coefficient(tri, lambda_ratio) * g.j.ln();
            if self.law.modulus_slope != 0. {
                let rest = plasticity.map_or(RestShape::VIRGIN, |p| p.scratch[index]);
                let mut cold = rest.energy(g, mu, lambda_ratio * mu)
                    + plasticity.map_or(0., |p| p.hardening(index, mu));
                let [a, b, c, d] = g.inv_t;
                let [p, q, r] = tri.nodes.map(|i| &nodes[i].q.u);
                for m in 0..N {
                    let [zx, zy] = flow.map_or([0.; 2], |b| b[index].relaxed[m]);
                    let x = q[m] - p[m] - tri.sign * zx;
                    let y = r[m] - p[m] - tri.sign * zy;
                    cold += 0.25 * mu * g.j * ((a * x + b * y).powi(2) + (c * x + d * y).powi(2));
                }
                slope += self.law.modulus_slope * cold;
            }
            for i in tri.nodes {
                self.trial[i] += slope / 3.;
            }
        }
        for (i, (q, &c)) in energy.iter_mut().zip(capacity).enumerate() {
            let start = self.current[i] + self.change.get(i).copied().unwrap_or(0.);
            let delta = (self.trial[i] - start) / c;
            *q += (c + *q) * delta.exp_m1();
            if !q.is_finite() || *q <= -c {
                return Err("invalid absolute temperature after adiabatic work");
            }
        }
        Ok(())
    }

    pub fn commit(&mut self) {
        std::mem::swap(&mut self.current, &mut self.trial);
    }

    pub fn internal_correction(&self) -> f64 {
        -self.current.iter().sum::<f64>()
    }
}

// Temperature and transport coefficients use the triangle average of
// the three nodal values. Equal heat increments need not give equal ΔT.
pub(super) fn mean_rise(tri: Triangle, energy: &[f64], capacity: &[f64]) -> f64 {
    tri.nodes
        .into_iter()
        .map(|i| energy[i] / capacity[i] / 3.)
        .sum()
}

pub(super) fn midpoint_rise(tri: Triangle, rise: f64, work: f64, capacity: &[f64]) -> f64 {
    rise + tri
        .nodes
        .into_iter()
        .map(|i| (work / 18.) / capacity[i])
        .sum::<f64>()
}

// A relaxation of the main (temperature-dependent) spring lowers cold
// energy by L and D by aL. E=W₀+Cθ−D then fixes the sensible heat. Return
// the mean modulus scale to integrate the gross positive stress work.
pub(super) fn release<const REVERSE: bool>(
    tri: Triangle,
    loss: f64,
    energy: &mut [f64],
    capacity: &[f64],
    feedback: Option<&mut Coupling>,
) -> Result<f64, &'static str> {
    let slope = feedback.as_ref().map_or(0., |c| c.law.modulus_slope);
    if let Some(c) = feedback.filter(|_| slope != 0.) {
        if !REVERSE && c.change.is_empty() {
            c.change = filled(energy.len(), 0.)?;
        }
        let change = if REVERSE { &mut c.trial } else { &mut c.change };
        for i in tri.nodes {
            change[i] -= slope * loss / 3.;
        }
    }
    let dq = (1. - slope) * loss / 3.;
    let mut scale = 0.;
    for v in tri.nodes {
        let old = energy[v];
        energy[v] += dq;
        let before = 1. + slope * (old / capacity[v]);
        let after = 1. + slope * (energy[v] / capacity[v]);
        if !(before > 0. && after > 0. && energy[v] > -capacity[v]) {
            return Err("relaxation outside thermal law");
        }
        scale += (before + after) / 6.;
    }
    Ok(scale)
}
