//! Local viscous stresses, absorption and heat transport.
//! The reversible part of the sheet does not need a thermal time step.
//! Linear subflows are exact for fixed geometry and coefficients.
//! Temperature-dependent viscosities and radiation use midpoint predictors.

use super::bath::Reservoir;
use super::body::Attachment;
use super::bonds::Bonds;
use super::feedback::{mean_rise, midpoint_rise, Coupling, Response};
use super::fluctuations::Fluctuations;
use super::mobile::Mobiles;
use super::plasticity::Plasticity;
use super::relaxation::Relaxation;
use super::{filled, ElasticSheet, Gradient, LightProbes, Node, Triangle};

/// Time is measured in crossings of one reference cell. Viscosities have
/// units of modulus times time. All properties follow the material.
/// Defaults give a perfectly elastic, insulated material of unit specific heat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dissipation {
    /// Resistance to changes of shape at fixed area.
    pub shear_viscosity: f64,
    /// Resistance to changes of area.
    pub bulk_viscosity: f64,
    /// Resistance to a spatial gradient of transverse velocity.
    pub optical_viscosity: f64,
    /// Zero selects instantaneous Kelvin–Voigt stress. A positive τ
    /// gives a Maxwell element of stiffness optical_viscosity / τ in
    /// parallel with the transverse spring (standard linear solid).
    pub optical_relaxation_time: f64,
    /// Local resistance to transverse velocity per unit mass, in 1/time.
    pub absorption_rate: f64,
    /// Heat capacity per unit mass at fixed deformation.
    pub specific_heat: f64,
    /// Isotropic conductivity in reference coordinates.
    pub conductivity: f64,
}

impl Default for Dissipation {
    fn default() -> Self {
        Self {
            shear_viscosity: 0.,
            bulk_viscosity: 0.,
            optical_viscosity: 0.,
            optical_relaxation_time: 0.,
            absorption_rate: 0.,
            specific_heat: 1.,
            conductivity: 0.,
        }
    }
}

impl Dissipation {
    /// Equal shear, area and transverse viscosities, no local absorption.
    /// A single material parameter is sufficient to study how a pulse fades.
    pub fn viscous(viscosity: f64) -> Self {
        Self {
            shear_viscosity: viscosity,
            bulk_viscosity: viscosity,
            optical_viscosity: viscosity,
            ..Self::default()
        }
    }

    /// Additional unrelaxed stiffness H = η / τ of the optical spring.
    /// Instantaneous viscosity has no auxiliary spring.
    pub fn relaxation_modulus(self) -> f64 {
        if self.optical_relaxation_time > 0. {
            self.optical_viscosity / self.optical_relaxation_time
        } else {
            0.
        }
    }

    fn validate(self) -> Result<(), &'static str> {
        if self.specific_heat <= 0.
            || !self.specific_heat.is_finite()
            || ![
                self.shear_viscosity,
                self.bulk_viscosity,
                self.optical_viscosity,
                self.optical_relaxation_time,
                self.absorption_rate,
                self.conductivity,
            ]
            .iter()
            .all(|x| x.is_finite() && *x >= 0.)
        {
            return Err(
                "expected finite nonnegative transport coefficients and positive specific heat",
            );
        }
        Ok(())
    }

    fn has_instantaneous_viscosity(self) -> bool {
        self.shear_viscosity > 0.
            || self.bulk_viscosity > 0.
            || (self.optical_viscosity > 0. && self.optical_relaxation_time == 0.)
    }
}

/// Cumulative dissipative work, plus a separate signed latent term.
/// Reversible thermoelastic
/// exchange can also change the temperature. The reverse work of random
/// stresses is recorded in [super::Balance::fluctuations]. Conduction
/// only redistributes heat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heat {
    pub shear: f64,
    pub bulk: f64,
    /// In-plane work released by relaxation of the shear metric.
    pub plastic_shear: f64,
    /// In-plane work released by a reduction of relaxed area.
    pub compaction: f64,
    /// In-plane work released as the relaxed area recovers.
    pub decompaction: f64,
    /// Dissipation from bond exchange driven by either or both fields.
    pub rearrangement: f64,
    /// Irreversible part of structural phase changes.
    pub phase: f64,
    /// Signed reversible heat absorbed by disorder. Excluded from
    /// [Self::total]. The phase contributes `phase - latent` to sensible heat.
    pub latent: f64,
    /// Work of the instantaneous transverse viscous stress.
    pub optical_viscosity: f64,
    /// Work of the relaxing transverse stress.
    pub relaxation: f64,
    /// Optical work dissipated directly into the host.
    pub absorption: f64,
    /// In-plane slip dissipated by mobile bodies.
    pub mobile_drag: f64,
    /// Heat dissipated through optical contacts, including removed bodies.
    /// A sliding contact can also do work on the planar degrees of freedom.
    pub body_absorption: f64,
}

impl Heat {
    pub fn mechanical(self) -> f64 {
        self.shear
            + self.bulk
            + self.mobile_drag
            + self.plastic_shear
            + self.compaction
            + self.decompaction
    }

    pub fn optical(self) -> f64 {
        self.optical_viscosity + self.relaxation + self.absorption + self.body_absorption
    }

    pub fn total(self) -> f64 {
        self.mechanical() + self.optical() + self.rearrangement + self.phase
    }
}

/// Thermal state of a material node. The zero of energy is the initial
/// temperature, common to the entire sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThermalNode {
    pub energy: f64,
    pub capacity: f64,
}

impl ThermalNode {
    pub fn temperature_rise(self) -> f64 {
        self.energy / self.capacity
    }
}

#[derive(Clone, Debug)]
pub(super) struct Thermal<const N: usize> {
    pub(super) memory: Option<Relaxation<N>>,
    pub(super) plasticity: Option<Plasticity>,
    pub(super) bonds: Option<Bonds>,
    pub(super) feedback: Option<Coupling>,
    pub(super) bath: Option<Reservoir>,
    pub(super) fluctuations: Option<Fluctuations>,
    pub(super) cells: Vec<Dissipation>,
    pub(super) order: Vec<usize>,
    pub(super) capacity: Vec<f64>,
    pub(super) bodies: Vec<Attachment<N>>,
    pub(super) mobiles: Mobiles<N>,
    pub(super) absorption: Vec<f64>,
    pub(super) energy: Vec<f64>,
    pub(super) scratch: Vec<f64>,
    pub(super) generated: Heat,
}

pub(super) fn cell_order(
    [width, height]: [usize; 2],
    include: impl Fn(usize) -> bool,
) -> Result<Vec<usize>, &'static str> {
    // Each group consists of squares with disjoint vertices. The
    // distance traversed by one sweep is independent of the sheet size.
    let mut order = Vec::new();
    order
        .try_reserve_exact((width - 1) * (height - 1))
        .map_err(|_| "thermal allocation failed")?;
    for dy in 0..2 {
        for dx in 0..2 {
            for y in (dy..height - 1).step_by(2) {
                for x in (dx..width - 1).step_by(2) {
                    let i = y * (width - 1) + x;
                    if include(i) {
                        order.push(i);
                    }
                }
            }
        }
    }

    Ok(order)
}

impl<const N: usize> ElasticSheet<N> {
    /// Attach uniform dissipation to the sheet, initially at thermal equilibrium.
    ///
    /// ```
    /// use aether_optics::{Dissipation, ElasticSheet, Material};
    /// let mut sheet = ElasticSheet::<1>::uniform(9, 7, Material::REFERENCE, 0.05)?
    ///     .with_dissipation(Dissipation {
    ///         shear_viscosity: 0.2, bulk_viscosity: 0.1, optical_viscosity: 0.05,
    ///         absorption_rate: 0.3, conductivity: 0.1, ..Default::default()
    ///     })?;
    /// sheet.pluck([4., 3.], [0.1])?;
    /// for _ in 0..20 { sheet.advance()?; }
    /// let balance = sheet.balance();
    /// assert!(balance.thermal > 0. && balance.generated.mechanical() > 0.);
    /// assert!(sheet.at([4., 3.]).unwrap().temperature_rise > 0.);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_dissipation(self, properties: Dissipation) -> Result<Self, &'static str> {
        self.with_dissipation_fn(|_, _| properties)
    }

    /// Specify properties once per reference square, in row-major order.
    /// Attaching twice would discard the current heat budget and is rejected.
    pub fn with_dissipation_fn(
        mut self,
        mut properties: impl FnMut(usize, usize) -> Dissipation,
    ) -> Result<Self, &'static str> {
        if self.thermal.is_some() {
            return Err("thermal properties already assigned");
        }
        let [width, height] = self.dimensions();
        let count = self.mass.len();
        let mut capacity = filled(count, 0.)?;
        let mut absorption = filled(count, 0.)?;
        let mut cells = filled(self.mesh.len() / 2, Dissipation::default())?;
        for (cell, p) in cells.iter_mut().enumerate() {
            *p = properties(cell % (width - 1), cell / (width - 1));
            p.validate()?;
            for tri in &self.mesh[2 * cell..2 * cell + 2] {
                let share = tri.material.density() / 6.;
                for i in tri.nodes {
                    capacity[i] += p.specific_heat * share;
                    absorption[i] += p.absorption_rate * share;
                }
            }
        }
        for ((c, rate), m) in capacity.iter().zip(&mut absorption).zip(&self.mass) {
            *rate /= m;
            if !(c.is_finite() && c.recip().is_finite() && rate.is_finite()) {
                return Err("unrepresentable heat capacity or absorption rate");
            }
        }
        let order = cell_order([width, height], |i| {
            cells[i].has_instantaneous_viscosity() || cells[i].conductivity > 0.
        })?;
        self.thermal = Some(Thermal {
            plasticity: None,
            bonds: None,
            feedback: None,
            bath: None,
            fluctuations: None,
            memory: Relaxation::new(&self.mesh, &self.state, &cells, self.dt)?,
            cells,
            bodies: Vec::new(),
            mobiles: Mobiles::new(width),
            order,
            capacity,
            absorption,
            energy: filled(count, 0.)?,
            scratch: filled(count, 0.)?,
            generated: Heat::default(),
        });
        Ok(self)
    }

    /// Instantaneous work per unit time lost to local absorption, by
    /// transverse mode, at a material node. Integrating over a receiver
    /// region measures the energy it actually absorbs. This readout
    /// includes any bonded body. Sliding apertures have their own
    /// [super::MobileState::last_absorbed]. This excludes viscous heating and does not
    /// perturb the field.
    pub fn absorption_power(&self, x: usize, y: usize) -> Option<[f64; N]> {
        let th = self.thermal.as_ref()?;
        if x >= self.width || y >= self.dimensions()[1] {
            return None;
        }
        let i = y * self.width + x;
        Some(th.power(i, self.mass[i], self.state[i].v.u))
    }

    /// Read a node in material coordinates. Absent on an unconfigured sheet.
    pub fn thermal_node(&self, x: usize, y: usize) -> Option<ThermalNode> {
        let heat = self.thermal.as_ref()?;
        (x < self.width && y < self.dimensions()[1]).then(|| heat.node(y * self.width + x))
    }
}

impl<const N: usize> Thermal<N> {
    pub(super) fn power<const M: usize>(&self, i: usize, m: f64, rates: [f64; M]) -> [f64; M] {
        let rate = if self.absorption[i] != 0. {
            self.absorption[i]
        } else {
            self.bodies.iter().find_map(|b| b.rate(i)).unwrap_or(0.)
        };
        rates.map(|w| (rate * m) * w * w)
    }

    pub(super) fn begin_structure(&mut self) {
        if let Some(p) = &mut self.plasticity {
            p.begin();
        }
        if let Some(b) = &mut self.bonds {
            b.begin();
        }
    }

    pub(super) fn forces_change(&self) -> bool {
        self.memory.is_some()
            || self.feedback.is_some()
            || self.plasticity.is_some()
            || self.bonds.is_some()
    }

    pub(super) fn response(
        &self,
        tri: Triangle,
        index: usize,
        lambda_ratio: f64,
    ) -> Result<Response, &'static str> {
        let mut response = if let Some(coupling) = &self.feedback {
            let rise = mean_rise(tri, &self.scratch, &self.capacity);
            coupling.response(
                tri,
                self.cells[index / 2],
                lambda_ratio,
                rise,
                self.bonds.as_ref().map_or([0.; 2], |b| b.law.moduli()),
            )?
        } else {
            Response::COLD
        };
        if let Some(p) = &self.plasticity {
            response.rest = p.scratch[index];
            response.hardening = p.hardening(index, tri.material.shear_modulus());
        }
        Ok(response)
    }

    pub(super) fn adiabatic(
        &mut self,
        mesh: &[Triangle],
        nodes: &[Node<N>],
        lambda_ratio: f64,
    ) -> Result<(), &'static str> {
        if let Some(feedback) = &mut self.feedback {
            feedback.adiabatic(
                mesh,
                nodes,
                lambda_ratio,
                &mut self.scratch,
                &self.capacity,
                (
                    self.plasticity.as_ref(),
                    self.memory
                        .as_ref()
                        .filter(|m| m.flow_time.is_some())
                        .map(|m| m.scratch.as_slice()),
                ),
            )?;
        }
        Ok(())
    }

    pub(super) fn validate_temperature(&self) -> Result<(), &'static str> {
        if !self.scratch.iter().zip(&self.capacity).all(|(&q, &c)| {
            let rise = q / c;
            q.is_finite()
                && rise.is_finite()
                && if self.feedback.is_some()
                    || self.fluctuations.is_some()
                    || self.bonds.as_ref().is_some_and(|b| b.phase.is_some())
                {
                    rise > -1.
                } else {
                    q >= 0.
                }
        }) {
            return Err("unrepresentable heat or temperature");
        }
        Ok(())
    }

    pub(super) fn commit_temperature(&mut self) -> Result<(), &'static str> {
        self.validate_temperature()?;
        if let Some(coupling) = &mut self.feedback {
            coupling.commit();
        }
        std::mem::swap(&mut self.energy, &mut self.scratch);
        Ok(())
    }

    pub(super) fn node(&self, i: usize) -> ThermalNode {
        ThermalNode {
            energy: self.energy[i],
            capacity: self.capacity[i],
        }
    }

    fn absorb<const M: usize>(
        &mut self,
        nodes: &mut [Node<N>],
        mass: &[f64],
        dt: f64,
        mut probes: Option<&mut LightProbes<M>>,
    ) -> f64 {
        let mut heat = 0.;
        for (i, p) in nodes.iter_mut().enumerate() {
            if self.absorption[i] == 0. {
                continue;
            }
            let f = -(-self.absorption[i] * dt).exp_m1();
            if let Some(light) = probes.as_deref_mut() {
                light.absorb(i, f);
            }
            let mut norm = 0.;
            for w in &mut p.v.u {
                norm += *w * *w;
                *w -= *w * f;
            }
            let dq = 0.5 * mass[i] * norm * f * (2. - f);
            self.scratch[i] += dq;
            heat += dq;
        }
        heat
    }

    // The reference triangle's two axis-aligned edges each contribute
    // κ/2 to the conductance. Solve the two-capacity exchange analytically.
    fn exchange(&mut self, a: usize, b: usize, conductance_dt: f64) {
        let flux = heat_flux(
            self.scratch[a],
            self.capacity[a],
            self.scratch[b],
            self.capacity[b],
            conductance_dt,
        );
        self.scratch[a] -= flux;
        self.scratch[b] += flux;
    }

    // The two sweeps bracket a reversible Verlet step. Reverse the order
    // of every local subflow in the second sweep (symmetric splitting).
    pub(super) fn sweep<const REVERSE: bool, const M: usize>(
        &mut self,
        mesh: &[Triangle],
        mass: &[f64],
        nodes: &mut [Node<N>],
        dt: f64,
        heat: &mut Heat,
        mut probes: Option<&mut LightProbes<M>>,
    ) -> Result<(), &'static str> {
        let response = self
            .feedback
            .as_ref()
            .map(|c| c.law)
            .filter(|law| law.viscosity_slope != 0.);
        if REVERSE {
            if let Some(b) = &mut self.bonds {
                b.react::<true, N>(mesh, nodes, &mut self.scratch, &self.capacity, heat)?;
            }
            if let Some(p) = &mut self.plasticity {
                p.flow::<true, N>(
                    mesh,
                    nodes,
                    &mut self.scratch,
                    &self.capacity,
                    self.feedback.as_mut(),
                    heat,
                )?;
            }
            if let Some(memory) = &mut self.memory {
                memory.relax::<REVERSE, M>(
                    mesh,
                    nodes,
                    (&mut self.scratch, &self.capacity),
                    heat,
                    self.feedback.as_mut(),
                    probes.as_deref_mut(),
                )?;
            }
        } else {
            self.scratch.copy_from_slice(&self.energy);
            if let Some(c) = &mut self.feedback {
                c.begin();
            }
            if let Some(random) = &mut self.fluctuations {
                random.begin();
            }
            if let Some(bath) = &mut self.bath {
                bath.half_step::<false>(&mut self.scratch, &self.capacity)?;
            }
            self.mobiles.sweep::<false, M>(
                nodes,
                mass,
                (&mut self.scratch, &self.capacity),
                dt,
                heat,
                probes.as_deref_mut(),
            )?;
            for body in &mut self.bodies {
                body.exchange::<false>(&mut self.scratch, &self.capacity, dt)?;
                body.absorb(
                    nodes,
                    mass,
                    &mut self.scratch,
                    dt,
                    heat,
                    probes.as_deref_mut(),
                )?;
            }
            heat.absorption += self.absorb(nodes, mass, dt, probes.as_deref_mut());
        }

        for j in 0..self.order.len() {
            let cell = self.order[if REVERSE { self.order.len() - 1 - j } else { j }];
            let material = self.cells[cell];
            for half in 0..2 {
                let tri = mesh[2 * cell + if REVERSE { 1 - half } else { half }];
                let [a, b, c] = tri.nodes;
                let k = 0.5 * material.conductivity * dt;
                if !REVERSE && k > 0. {
                    self.exchange(a, b, k);
                    self.exchange(a, c, k);
                }
                // Random stress replaces the in-plane viscosity rows
                // and their predictor. The optical material remains passive.
                let random = self.fluctuations.is_some();
                let mut passive = material;
                if random {
                    if !REVERSE {
                        self.stress::<false>(tri, nodes, mass, material, dt, heat)?;
                    }
                    passive.shear_viscosity = 0.;
                    passive.bulk_viscosity = 0.;
                }
                if passive.has_instantaneous_viscosity() {
                    // Predict the midpoint temperature of this triangle's
                    // viscous step. The trial work and kicks are discarded.
                    let effective = if let Some(law) = response {
                        let rise = mean_rise(tri, &self.scratch, &self.capacity);
                        let initial = law.transport(passive, rise)?;
                        let velocities = tri.nodes.map(|i| nodes[i].v);
                        let predicted = tri.relax::<N, REVERSE, 0>(
                            nodes,
                            mass,
                            initial,
                            dt,
                            &mut Heat::default(),
                            None,
                        )?;
                        for (i, v) in tri.nodes.into_iter().zip(velocities) {
                            nodes[i].v = v;
                        }
                        law.transport(passive, midpoint_rise(tri, rise, predicted, &self.capacity))?
                    } else {
                        passive
                    };
                    let dq = tri.relax::<N, REVERSE, M>(
                        nodes,
                        mass,
                        effective,
                        dt,
                        heat,
                        probes.as_deref_mut(),
                    )?;
                    for i in tri.nodes {
                        self.scratch[i] += dq / 3.;
                    }
                }
                if random && REVERSE {
                    self.stress::<true>(tri, nodes, mass, material, dt, heat)?;
                }
                if REVERSE && k > 0. {
                    self.exchange(a, c, k);
                    self.exchange(a, b, k);
                }
            }
        }
        if REVERSE {
            heat.absorption += self.absorb(nodes, mass, dt, probes.as_deref_mut());
            for body in &mut self.bodies {
                body.absorb(
                    nodes,
                    mass,
                    &mut self.scratch,
                    dt,
                    heat,
                    probes.as_deref_mut(),
                )?;
                body.exchange::<true>(&mut self.scratch, &self.capacity, dt)?;
            }
            self.mobiles.sweep::<true, M>(
                nodes,
                mass,
                (&mut self.scratch, &self.capacity),
                dt,
                heat,
                probes,
            )?;
            if let Some(bath) = &mut self.bath {
                bath.half_step::<true>(&mut self.scratch, &self.capacity)?;
            }
        } else {
            if let Some(memory) = &mut self.memory {
                memory.scratch.copy_from_slice(&memory.state);
                memory.relax::<REVERSE, M>(
                    mesh,
                    nodes,
                    (&mut self.scratch, &self.capacity),
                    heat,
                    self.feedback.as_mut(),
                    probes,
                )?;
            }
            self.begin_structure();
            if let Some(p) = &mut self.plasticity {
                p.flow::<false, N>(
                    mesh,
                    nodes,
                    &mut self.scratch,
                    &self.capacity,
                    self.feedback.as_mut(),
                    heat,
                )?;
            }
            if let Some(b) = &mut self.bonds {
                b.react::<false, N>(mesh, nodes, &mut self.scratch, &self.capacity, heat)?;
            }
        }
        Ok(())
    }

    pub(super) fn commit(&mut self, step: Heat) -> Result<(), &'static str> {
        let mut generated = self.generated;
        generated.shear += step.shear;
        generated.bulk += step.bulk;
        generated.plastic_shear += step.plastic_shear;
        generated.compaction += step.compaction;
        generated.decompaction += step.decompaction;
        generated.rearrangement += step.rearrangement;
        generated.phase += step.phase;
        generated.latent += step.latent;
        generated.optical_viscosity += step.optical_viscosity;
        generated.relaxation += step.relaxation;
        generated.absorption += step.absorption;
        generated.body_absorption += step.body_absorption;
        generated.mobile_drag += step.mobile_drag;
        if !generated.total().is_finite() || !generated.latent.is_finite() {
            return Err("unrepresentable dissipated heat");
        }
        self.commit_temperature()?;
        if let Some(random) = &mut self.fluctuations {
            random.commit();
        }
        if let Some(bath) = &mut self.bath {
            bath.commit();
        }
        if let Some(memory) = &mut self.memory {
            std::mem::swap(&mut memory.state, &mut memory.scratch);
        }
        if let Some(p) = &mut self.plasticity {
            std::mem::swap(&mut p.state, &mut p.scratch);
        }
        if let Some(b) = &mut self.bonds {
            b.commit();
        }
        for body in &mut self.bodies {
            body.commit();
        }
        self.mobiles.commit();
        self.generated = generated;
        Ok(())
    }
}

// Exact exchange between two finite reservoirs at fixed conductance.
// Positive flux leaves the first one. Normalizing the two inverse
// capacities avoids an overflow in their sum.
pub(super) fn heat_flux(a: f64, ca: f64, b: f64, cb: f64, conductance_dt: f64) -> f64 {
    let u = ca.recip();
    let v = cb.recip();
    let scale = u.max(v);
    let (r, s) = (u / scale, v / scale);
    let share = -(-conductance_dt * scale * (r + s)).exp_m1();
    share * (a * (r / (r + s)) - b * (s / (r + s)))
}

// One row b of the velocity-gradient operator gives r = bᵀ v. Under
// M v' = −d b r, r decays at rate d bᵀ M⁻¹ b. The lost kinetic energy
// is computed analytically, independently of the integrator's energy error.
fn decay(norm: f64, strength_dt: f64) -> (f64, f64) {
    let f = -(-strength_dt * norm).exp_m1();
    let impulse = f / norm;
    (impulse, 0.5 * impulse * (2. - f))
}

// One row b of the symmetric velocity gradient. Using the same
// projection and its mass-weighted transpose for friction and noise
// keeps translations and rigid spin in the kernel of both operators.
pub(super) struct StressRow {
    nodes: [usize; 3],
    weights: [[f64; 2]; 3],
    inverse: [f64; 3],
    pub(super) norm: f64,
}

impl Gradient {
    pub(super) fn stress_row(self, k: usize, nodes: [usize; 3], inverse: [f64; 3]) -> StressRow {
        let [a, b, c, d] = self.inv_t;
        // Reversing both axes changes only the sign of the projection.
        let (u, v) = match k {
            0 => ([a, -c], [b, -d]), // ∂x vx − ∂y vy
            1 => ([c, a], [d, b]),   // ∂y vx + ∂x vy
            _ => ([a, c], [b, d]),   // div v
        };
        let weights = [[-u[0] - v[0], -u[1] - v[1]], u, v];
        let norm = weights
            .into_iter()
            .zip(inverse)
            .map(|([x, y], m)| (x * x + y * y) * m)
            .sum();
        StressRow {
            nodes,
            weights,
            inverse,
            norm,
        }
    }
}

impl StressRow {
    pub(super) fn rate<const N: usize>(&self, nodes: &[Node<N>]) -> f64 {
        let [_, u, v] = self.weights;
        let [x, y, z] = self.nodes.map(|i| &nodes[i].v);
        u[0] * (y.x - x.x) + u[1] * (y.y - x.y) + v[0] * (z.x - x.x) + v[1] * (z.y - x.y)
    }

    pub(super) fn apply<const N: usize>(&self, nodes: &mut [Node<N>], factor: f64, rate: f64) {
        for ((i, [dx, dy]), m) in self.nodes.into_iter().zip(self.weights).zip(self.inverse) {
            nodes[i].v.x += m * dx * factor * rate;
            nodes[i].v.y += m * dy * factor * rate;
        }
    }
}

impl Triangle {
    fn relax<const N: usize, const REVERSE: bool, const M: usize>(
        self,
        nodes: &mut [Node<N>],
        mass: &[f64],
        p: Dissipation,
        dt: f64,
        heat: &mut Heat,
        mut probes: Option<&mut LightProbes<M>>,
    ) -> Result<f64, &'static str> {
        let g = self
            .gradient(nodes)
            .ok_or("invalid geometry during viscous step")?;
        let [a, b, c, d] = g.inv_t;
        let area_dt = 0.5 * g.j * dt;
        let inverse = self.nodes.map(|i| mass[i].recip());
        let mut dissipated = 0.;
        for i in 0..3 {
            let k = if REVERSE { 2 - i } else { i };
            let eta = if k < 2 {
                p.shear_viscosity
            } else {
                p.bulk_viscosity
            };
            if eta == 0. {
                continue;
            }
            let row = g.stress_row(k, self.nodes, inverse);
            let (impulse, loss) = decay(row.norm, area_dt * eta);
            let r = row.rate(nodes);
            row.apply(nodes, -impulse, r);
            let dq = loss * r * r;
            if k < 2 {
                heat.shear += dq;
            } else {
                heat.bulk += dq;
            }
            dissipated += dq;
        }
        // Optical rows act on independent velocity components. Identical
        // coefficients for all modes keep the reduced signal basis exact.
        if p.optical_viscosity > 0. && p.optical_relaxation_time == 0. {
            let gradients = [[a, b], [c, d]];
            for i in 0..2 {
                let [u, v] = gradients[if REVERSE { 1 - i } else { i }];
                let row = [-u - v, u, v];
                let norm = row.into_iter().zip(inverse).map(|(x, m)| x * x * m).sum();
                let (impulse, loss) = decay(norm, area_dt * p.optical_viscosity);
                if let Some(light) = probes.as_deref_mut() {
                    light.dissipate(self.nodes, inverse, row, impulse);
                }
                for n in 0..N {
                    let [x, y, z] = self.nodes.map(|i| nodes[i].v.u[n]);
                    let r = u * (y - x) + v * (z - x);
                    for ((i, w), m) in self.nodes.into_iter().zip(row).zip(inverse) {
                        nodes[i].v.u[n] -= m * w * impulse * r;
                    }
                    let dq = loss * r * r;
                    heat.optical_viscosity += dq;
                    dissipated += dq;
                }
            }
        }
        Ok(dissipated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Material;

    fn example() -> ElasticSheet<1> {
        ElasticSheet::uniform(4, 3, Material::REFERENCE, 0.1)
            .unwrap()
            .with_dissipation(Dissipation {
                shear_viscosity: 0.75,
                bulk_viscosity: 1.25,
                optical_viscosity: 0.5,
                ..Default::default()
            })
            .unwrap()
    }

    #[test]
    fn rigid_motion_produces_no_instantaneous_viscous_stress_even_after_deformation() {
        let mut s = example();
        for i in 0..s.state.len() {
            let p = &mut s.state[i];
            p.q.x = (i as f64 * 0.81).sin() * 0.12;
            p.q.y = (i as f64 * 1.43).cos() * 0.14;
            let [x, y] = s.position(i);
            s.state[i].v.x = 0.4 - 0.05 * y;
            s.state[i].v.y = 0.7 + 0.05 * x;
            s.state[i].v.u[0] = 0.15;
        }
        let mut heat = Heat::default();
        s.thermal
            .as_mut()
            .unwrap()
            .sweep::<false, 0>(&s.mesh, &s.mass, &mut s.state, 0.1, &mut heat, None)
            .unwrap();
        assert!(heat.total() < 1e-28);
    }

    #[test]
    fn infinitesimal_work_recovers_the_continuum_rates_on_a_stretched_sheet() {
        let mut s = example();
        for i in 0..s.state.len() {
            let [x, y] = s.position(i);
            s.state[i].q.x = x * 0.5 + y * 0.2;
            s.state[i].q.y = -y * 0.25;
            let [x, y] = s.position(i);
            s.state[i].v.x = 0.2 * x + 0.4 * y;
            s.state[i].v.y = -0.1 * x + 0.05 * y;
            s.state[i].v.u[0] = -0.3 * x + 0.2 * y;
        }
        let dt = 1e-9;
        let area = 6. * 1.5 * 0.75;
        let mut heat = Heat::default();
        s.thermal
            .as_mut()
            .unwrap()
            .sweep::<false, 0>(&s.mesh, &s.mass, &mut s.state, dt, &mut heat, None)
            .unwrap();
        let compare = |work: f64, power: f64| assert!((work / (area * dt) - power).abs() < 1e-8);
        compare(heat.shear, 0.75 * (0.15 * 0.15 + 0.3 * 0.3));
        compare(heat.bulk, 1.25 * 0.25 * 0.25);
        compare(heat.optical_viscosity, 0.5 * (0.3 * 0.3 + 0.2 * 0.2));
    }

    #[test]
    fn conduction_relaxes_temperatures_and_conserves_energy_at_unequal_capacities() {
        let mut h = example().thermal.unwrap();
        h.capacity[0] = 2.;
        h.capacity[1] = 4.;
        h.scratch[0] = 6.;
        h.scratch[1] = 2.;
        h.exchange(0, 1, 0.3);
        let difference = h.scratch[0] / 2. - h.scratch[1] / 4.;
        assert!((difference - 2.5 * (-0.75_f64 * 0.3).exp()).abs() < 1e-14);
        assert_eq!(h.scratch[0] + h.scratch[1], 8.);
        h.exchange(0, 1, 1e5);
        assert!((h.scratch[0] / 2. - h.scratch[1] / 4.).abs() < 1e-14);
    }
}
