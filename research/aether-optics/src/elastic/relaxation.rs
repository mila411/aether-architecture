//! Maxwell relaxation of an auxiliary or the main transverse spring.
//! Its state is a relaxed material gradient, independent of lab rotations.

use super::feedback::{mean_rise, midpoint_rise, release, Coupling};
use super::{filled, Dissipation, ElasticSheet, Heat, LightProbes, Node, Triangle};

#[derive(Clone, Copy, Debug)]
pub(super) struct Branch<const N: usize> {
    pub modulus: f64,
    pub primary: bool,
    pub relaxed: [[f64; 2]; N],
    half_over_tau: f64,
}

#[derive(Clone, Debug)]
pub(super) struct Relaxation<const N: usize> {
    pub flow_time: Option<f64>,
    pub state: Vec<Branch<N>>,
    pub scratch: Vec<Branch<N>>,
}

impl<const N: usize> Relaxation<N> {
    pub fn new(
        mesh: &[Triangle],
        nodes: &[Node<N>],
        cells: &[Dissipation],
        dt: f64,
    ) -> Result<Option<Self>, &'static str> {
        if !cells
            .iter()
            .any(|p| p.optical_relaxation_time > 0. && p.optical_viscosity > 0.)
        {
            return Ok(None);
        }
        let empty = Branch {
            modulus: 0.,
            primary: false,
            relaxed: [[0.; 2]; N],
            half_over_tau: 0.,
        };
        let mut state = filled(mesh.len(), empty)?;
        for (i, (&tri, branch)) in mesh.iter().zip(&mut state).enumerate() {
            let p = cells[i / 2];
            let tau = p.optical_relaxation_time;
            if tau == 0. || p.optical_viscosity == 0. {
                continue;
            }
            let modulus = p.relaxation_modulus();
            let stiffness = tri.material.shear_modulus() + modulus;
            let speed = (stiffness / tri.material.density()).sqrt();
            if !(modulus > 0. && stiffness.is_finite() && speed * dt <= 0.25) {
                return Err("reduce Δt to resolve the unrelaxed transverse wave");
            }
            // If attached after a pluck, initialize stress-free. Attaching a
            // dissipative law must not add energy to an already running sheet.
            let [a, b, c] = tri.nodes.map(|i| &nodes[i].q.u);
            branch.modulus = modulus;
            branch.half_over_tau = 0.5 * dt / tau;
            branch.relaxed =
                std::array::from_fn(|m| [tri.sign * (b[m] - a[m]), tri.sign * (c[m] - a[m])]);
        }
        Ok(Some(Self {
            state,
            flow_time: None,
            scratch: filled(mesh.len(), empty)?,
        }))
    }

    pub fn clear(&mut self) {
        for b in &mut self.state {
            b.relaxed = [[0.; 2]; N];
        }
    }

    // At fixed geometry e = ∇_X u − z decays as exp(−t/τ). The
    // cold spring energy is J H |F⁻ᵀ e|²/4 per half-cell. Flow of
    // the main spring also changes D. Neither step changes velocities.
    pub fn relax<const REVERSE: bool, const M: usize>(
        &mut self,
        mesh: &[Triangle],
        nodes: &[Node<N>],
        (energy, capacity): (&mut [f64], &[f64]),
        heat: &mut Heat,
        mut feedback: Option<&mut Coupling>,
        mut probes: Option<&mut LightProbes<M>>,
    ) -> Result<(), &'static str> {
        let response = feedback
            .as_ref()
            .map(|c| c.law)
            .filter(|law| law.viscosity_slope != 0.);
        for k in 0..mesh.len() {
            // Primary spring heating is coupled to temperature. Reverse
            // the order of its local half steps around the elastic drift.
            let index = if REVERSE && self.flow_time.is_some() {
                mesh.len() - 1 - k
            } else {
                k
            };
            let tri = mesh[index];
            let branch = &mut self.scratch[index];
            if branch.modulus == 0. {
                continue;
            }
            let g = tri
                .gradient(nodes)
                .ok_or("invalid geometry during stress relaxation")?;
            let [a, b, c, d] = g.inv_t;
            let [i, j, k] = tri.nodes.map(|i| &nodes[i].q.u);
            let decay = |scale: f64| -(-branch.half_over_tau / scale).exp_m1();
            let mut norm = 0.;
            for (m, z) in branch.relaxed.iter().enumerate() {
                let x = tri.sign * (j[m] - i[m]) - z[0];
                let y = tri.sign * (k[m] - i[m]) - z[1];
                norm += (a * x + b * y).powi(2) + (c * x + d * y).powi(2);
            }
            let store = 0.25 * branch.modulus * g.j * norm;
            // Main shear flow uses its specified time. For the auxiliary
            // spring scale τ with η to preserve the fixed H = η/τ.
            let f = if branch.primary {
                decay(1.)
            } else if let Some(law) = response {
                let rise = mean_rise(tri, energy, capacity);
                let first = decay(law.viscosity_factor(rise)?);
                let midpoint = midpoint_rise(tri, rise, store * first * (2. - first), capacity);
                decay(law.viscosity_factor(midpoint)?)
            } else {
                decay(1.)
            };
            if let Some(light) = probes.as_deref_mut() {
                light.relax(index, tri, f);
            }
            for (m, z) in branch.relaxed.iter_mut().enumerate() {
                z[0] += f * (tri.sign * (j[m] - i[m]) - z[0]);
                z[1] += f * (tri.sign * (k[m] - i[m]) - z[1]);
            }
            let dq = store * f * (2. - f);
            if branch.primary && dq > 0. {
                let scale = release::<REVERSE>(tri, dq, energy, capacity, feedback.as_deref_mut())?;
                heat.relaxation += scale * dq;
            } else {
                heat.relaxation += dq;
                for node in tri.nodes {
                    energy[node] += dq / 3.;
                }
            }
        }
        Ok(())
    }
}

impl<const N: usize> ElasticSheet<N> {
    /// Let the main transverse spring relax, removing the static shear
    /// stiffness of light while preserving its instantaneous modulus.
    /// A uniform translation of the transverse field has no gradient.
    /// Relaxation acts on gradients, never on the velocity directly.
    ///
    /// Choose a positive, fixed relaxation time at tick zero on a dark
    /// sheet with heat capacity. An instantaneous optical viscosity may
    /// remain in parallel. This replaces the optional auxiliary Maxwell
    /// model, so do not also specify a positive optical relaxation time.
    /// [super::ThermalFeedback] scales the main spring as usual.
    ///
    /// ```
    /// use aether_optics::{Dissipation, ElasticSheet, Material, Viscoplasticity};
    /// let mut s = ElasticSheet::<1>::uniform(5, 4, Material::REFERENCE, 0.05)?
    ///     .with_dissipation(Dissipation::default())?
    ///     .with_viscoplasticity(Viscoplasticity::maxwell(2.))?
    ///     .with_transverse_flow(2.)?;
    /// s.pluck([2.,2.],[0.1])?;
    /// s.advance()?;
    /// assert!(s.balance().generated.relaxation > 0.);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_transverse_flow(mut self, time: f64) -> Result<Self, &'static str> {
        let th = self
            .thermal
            .as_mut()
            .ok_or("assign heat capacity before enabling transverse flow")?;
        let half = 0.5 * self.dt / time;
        if !(time.is_finite()
            && time > 0.
            && time.recip().is_finite()
            && half.is_finite()
            && half > 0.)
        {
            return Err("expected positive, finite, resolvable transverse flow time");
        }
        if self.tick != 0
            || th.memory.is_some()
            || th.cells.iter().any(|p| p.optical_relaxation_time > 0.)
            || self
                .state
                .iter()
                .any(|p| p.q.u != [0.; N] || p.v.u != [0.; N])
        {
            return Err("enable transverse flow once on an initially dark sheet without an auxiliary spring");
        }
        let blank = Branch {
            primary: true,
            modulus: 0.,
            relaxed: [[0.; 2]; N],
            half_over_tau: half,
        };
        let mut state = filled(self.mesh.len(), blank)?;
        for (branch, tri) in state.iter_mut().zip(self.mesh.iter()) {
            branch.modulus = tri.material.shear_modulus();
        }
        th.memory = Some(Relaxation {
            flow_time: Some(time),
            state,
            scratch: filled(self.mesh.len(), blank)?,
        });
        Ok(self)
    }

    /// Time for the main transverse stress to relax, if enabled.
    pub fn transverse_flow_time(&self) -> Option<f64> {
        self.thermal.as_ref()?.memory.as_ref()?.flow_time
    }
}
