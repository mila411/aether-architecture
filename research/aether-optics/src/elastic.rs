//! Free, deformable material in two dimensions. One energy generates
//! the in-plane stress and the transverse signal equations. Coordinates
//! are in reference cells and times in reference light crossing times.

mod annealing;
pub use annealing::Annealing;
mod body;
pub use body::{BodyState, EmbeddedBody};
mod bonds;
pub use bonds::{BondCell, BondExchange};
mod bath;
pub use bath::{HeatBath, HeatExchange};
mod dissipation;
mod drag;
mod feedback;
pub use drag::{LightDrag, LightProbes, ProbeReading};
mod flow;
pub use flow::{FlowElement, FlowPatch, VelocityGradient};
mod fluctuations;
pub use fluctuations::{FluctuationExchange, ThermalFluctuations};
mod frozen;
pub use frozen::{BondFlux, FrozenOptics, OpticalFlux};
mod mobile;
pub use mobile::{MobileBody, MobileId, MobileState};
mod phase;
pub use phase::{PhaseCell, PhaseTransition};
mod plasticity;
pub use plasticity::{Compaction, DeformationElement, Viscoplasticity};
mod relaxation;
use feedback::Response;
pub use feedback::ThermalFeedback;
use relaxation::Branch;
use std::sync::Arc;

use crate::{Material, Wind};
use dissipation::Thermal;
pub use dissipation::{Dissipation, Heat, ThermalNode};

/// State interpolated at a laboratory point. The material and its local
/// strain rate are constant within each linear triangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalState<const N: usize> {
    /// Host density ρ₀/J and background shear modulus. Attached masses
    /// are separate, included in [ElasticSheet::node_mass]. The extra
    /// directional stiffness is available from [BondCell::optical_tensor].
    pub material: Material,
    pub area_ratio: f64,
    /// Rise above the initial temperature, interpolated from material nodes.
    pub temperature_rise: f64,
    /// Element mean used for stress and transport at this point.
    pub element_temperature_rise: f64,
    /// Effective coefficients at this element. A lossless sheet
    /// returns the default transport coefficients.
    pub dissipation: Dissipation,
    pub velocity: [f64; 2],
    /// Spatial velocity derivatives, ∂x vx + ∂y vy and ∂x vy − ∂y vx.
    pub divergence: f64,
    pub vorticity: f64,
    pub light: [f64; N],
    /// Material time derivative, following the particles.
    pub light_rate: [f64; N],
}

/// Global diagnostics of the sheet in the lab frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Balance {
    /// Includes all attached and mobile masses, as do the momenta and kinetic energies.
    pub mass: f64,
    /// Subset of mass in attached and mobile bodies.
    pub body_mass: f64,
    /// Sensible energy in attached and mobile bodies, already included in thermal.
    pub body_thermal: f64,
    pub momentum: [f64; 2],
    pub angular_momentum: f64,
    pub kinetic: f64,
    /// In-plane elastic and structural energy at the reference temperature.
    pub strain: f64,
    /// Part of strain stored by the preference for the initial rest shape.
    pub hardening: f64,
    /// Part of strain stored by changing the bond populations.
    pub bond_storage: f64,
    /// Reference free energy of disorder and its interfaces, part of strain.
    pub phase_storage: f64,
    /// Structural entropy S Σp. Also the phase correction to internal
    /// energy because the reference temperature equals one.
    pub phase_entropy: f64,
    /// Transverse kinetic plus reference-temperature transverse strain energy.
    pub optical: f64,
    /// Recoverable energy in the relaxing stress, already part of `optical`.
    pub relaxation: f64,
    /// Sensible energy relative to the cold sheet. Reversible changes
    /// in temperature can make this differ from generated heat.
    pub thermal: f64,
    /// Thermoelastic correction to internal energy, −T₀ ∂W/∂T.
    pub thermoelastic: f64,
    /// Thermal contribution to available work relative to T₀ = 1.
    /// Diagnostic only, already accounted for in the energy balance.
    pub thermal_availability: f64,
    /// Dissipative work by origin and the signed latent heat.
    /// See [Self::net_heating] for the net transfer with random stress.
    pub generated: Heat,
    /// Reverse work of fluctuating stresses and sampling diagnostics.
    pub fluctuations: FluctuationExchange,
    /// Heat exchanged with the external bath, zero for insulated sheets.
    pub exchange: HeatExchange,
    pub min_area_ratio: f64,
}

impl Balance {
    /// Mechanical and transverse energy, including any uniform drift.
    pub fn field_energy(self) -> f64 {
        self.kinetic + self.strain + self.optical
    }

    /// Heat from dissipative channels less the work returned to motion
    /// by random stresses. Excludes bath exchange, latent and adiabatic work.
    pub fn net_heating(self) -> f64 {
        self.generated.total() - self.fluctuations.to_motion
    }

    /// Energy currently in the sheet, including the stored heat exactly once.
    pub fn energy(self) -> f64 {
        self.field_energy() + self.thermal + self.thermoelastic + self.phase_entropy
    }

    /// Sheet energy plus net heat released to the bath. In the absence
    /// of other work or extractions this is constant up to integration error.
    /// Add [BodyState::energy] or [MobileState::energy] on extraction.
    /// Subtract the incoming kinetic energy of each mobile birth.
    pub fn accounted_energy(self) -> f64 {
        self.energy() + self.exchange.net()
    }

    /// Entropy change of the sheet and the reservoir together (T₀ = 1).
    /// Individual random exchanges can reduce this quantity.
    pub fn total_entropy_change(self) -> f64 {
        self.entropy_change() + self.exchange.net()
    }

    /// Sheet entropy relative to the initial reference state (T₀ = 1).
    pub fn entropy_change(self) -> f64 {
        self.thermal - self.thermal_availability + self.thermoelastic + self.phase_entropy
    }

    /// Work available relative to equilibrium at T₀ = 1, E − T₀ S.
    pub fn availability(self) -> f64 {
        self.field_energy() + self.thermal_availability
    }
}

// x,y are displacements relative to the integer reference lattice. A
// uniform translation leaves their differences exactly zero.
#[derive(Debug, Clone, Copy)]
struct Dof<const N: usize> {
    x: f64,
    y: f64,
    u: [f64; N],
}

impl<const N: usize> Dof<N> {
    const ZERO: Self = Self {
        x: 0.,
        y: 0.,
        u: [0.; N],
    };

    fn add(&mut self, a: f64, rhs: Self) {
        self.x += a * rhs.x;
        self.y += a * rhs.y;
        for (v, w) in self.u.iter_mut().zip(rhs.u) {
            *v += a * w;
        }
    }

    fn admissible_rate(&self, mass: f64) -> bool {
        (mass * (self.x * self.x + self.y * self.y + self.u.iter().map(|x| x * x).sum::<f64>()))
            .is_finite()
    }

    fn finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.u.iter().all(|x| x.is_finite())
    }
}

#[derive(Debug, Clone, Copy)]
struct Node<const N: usize> {
    q: Dof<N>,
    v: Dof<N>,
    f: Dof<N>,
}

impl<const N: usize> Node<N> {
    const REST: Self = Self {
        q: Dof::ZERO,
        v: Dof::ZERO,
        f: Dof::ZERO,
    };
}

/// The two local reference axes in each triangle run along lattice
/// directions. Both are reversed in the second half of each square.
#[derive(Debug, Clone, Copy)]
struct Triangle {
    nodes: [usize; 3],
    sign: f64,
    material: Material,
}

#[derive(Debug, Clone, Copy)]
struct Gradient {
    // F and F⁻ᵀ, row-major
    f: [f64; 4],
    inv_t: [f64; 4],
    j: f64,
}

impl Gradient {
    // ‖F‖² − 2J = (F11−F22)² + (F12+F21)² vanishes for a rigid rotation.
    fn strain_energy(self, mu: f64, lambda: f64) -> f64 {
        let [xx, xy, yx, yy] = self.f;
        let log = self.j.ln();
        let shear = (xx - yy).powi(2) + (xy + yx).powi(2);
        0.25 * (mu * (shear + 2. * (self.j - 1. - log)) + lambda * log * log)
    }

    // Both elastic springs contribute to the optical force and the
    // in-plane reaction. Return the corresponding half-cell energy.
    fn light_term<const N: usize>(
        self,
        cols: &mut [Dof<N>; 2],
        n: usize,
        cold: f64,
        stiffness: f64,
        [rx, ry]: [f64; 2],
    ) -> f64 {
        let scale = cold * stiffness;
        let [a, b, c, d] = self.inv_t;
        let [col_x, col_y] = cols;
        let gx = a * rx + b * ry;
        let gy = c * rx + d * ry;
        col_x.u[n] += scale * (a * gx + c * gy);
        col_y.u[n] += scale * (b * gx + d * gy);
        // d[J G |g|²/2]/dF = J G (|g|² I/2 − g ⊗ g) F⁻ᵀ.
        let normal = 0.5 * scale * (gy * gy - gx * gx);
        let shear = -scale * gx * gy;
        col_x.x += normal * a + shear * c;
        col_x.y += shear * a - normal * c;
        col_y.x += normal * b + shear * d;
        col_y.y += shear * b - normal * d;
        0.25 * cold * (gx * gx + gy * gy)
    }
}

impl Triangle {
    fn gradient<const N: usize>(self, nodes: &[Node<N>]) -> Option<Gradient> {
        self.geometry(self.nodes.map(|i| [nodes[i].q.x, nodes[i].q.y]))
    }

    fn geometry(self, [[ax, ay], [bx, by], [cx, cy]]: [[f64; 2]; 3]) -> Option<Gradient> {
        let s = self.sign;
        let xx = 1. + s * (bx - ax);
        let xy = s * (cx - ax);
        let yx = s * (by - ay);
        let yy = 1. + s * (cy - ay);
        let j = xx * yy - xy * yx;
        if !(j > 0. && j.is_finite()) {
            return None;
        }
        Some(Gradient {
            f: [xx, xy, yx, yy],
            inv_t: [yy / j, -yx / j, -xy / j, xx / j],
            j,
        })
    }

    // Each drift is linear in time. If F₀ and F₁ both have positive
    // determinants, check the interior too. With z = t/(1−t) ≥ 0 the
    // sign is that of J₀ + mixed z + J₁ z².
    fn valid_drift<const N: usize>(self, start: Option<Gradient>, new: &[Node<N>]) -> bool {
        let (Some(start), Some(end)) = (start, self.gradient(new)) else {
            return false;
        };
        let [a, b, c, d] = start.f;
        let [e, f, g, h] = end.f;
        let mixed = a * h + d * e - b * g - c * f;
        mixed.is_finite() && mixed > -2. * start.j.sqrt() * end.j.sqrt()
    }

    // Return ∂Ψ/∂F and ∂Ψ/∂(∇X u) as two columns. Accumulate the same
    // potential used for the forces, once per half-cell.
    fn stress<const N: usize>(
        self,
        nodes: &[Node<N>],
        lambda_ratio: f64,
        branch: Option<&Branch<N>>,
        response: Response,
        balance: &mut Balance,
    ) -> Result<[Dof<N>; 2], &'static str> {
        let g = self
            .gradient(nodes)
            .ok_or("collapsed or inverted material triangle")?;
        let [a, b, c, d] = g.inv_t;
        let cold = self.material.shear_modulus();
        let mu = cold * response.scale;
        let lambda = mu * lambda_ratio;
        let ([xx, xy, yx, yy], extra) = response.rest.stress(g, mu, lambda);
        let pressure = lambda * g.j.ln() - mu - response.pressure + extra;
        let col_x = Dof {
            x: mu * xx + pressure * a,
            y: mu * yx + pressure * c,
            ..Dof::ZERO
        };
        let col_y = Dof {
            x: mu * xy + pressure * b,
            y: mu * yy + pressure * d,
            ..Dof::ZERO
        };
        balance.min_area_ratio = balance.min_area_ratio.min(g.j);
        balance.hardening += response.hardening;
        balance.strain += response.rest.energy(g, cold, cold * lambda_ratio) + response.hardening;

        let [i, j, k] = self.nodes.map(|i| &nodes[i].q.u);
        let mut cols = [col_x, col_y];
        let scale = cold * g.j;
        for n in 0..N {
            let rx = self.sign * (j[n] - i[n]);
            let ry = self.sign * (k[n] - i[n]);
            if !branch.is_some_and(|b| b.primary) {
                balance.optical += g.light_term(&mut cols, n, scale, response.scale, [rx, ry]);
            }
            if let Some(spring) = branch {
                let [zx, zy] = spring.relaxed[n];
                let factor = if spring.primary { response.scale } else { 1. };
                let energy = g.light_term(
                    &mut cols,
                    n,
                    spring.modulus * g.j,
                    factor,
                    [rx - zx, ry - zy],
                );
                balance.relaxation += energy;
                balance.optical += energy;
            }
        }
        Ok(cols)
    }
}

/// A two-dimensional compressible elastic sheet with N transverse modes.
/// All modes share the same geometry. Initial spacing is one. All edges
/// are traction-free. [Self::with_dissipation] adds viscous losses and
/// heat transport. [Self::with_phase_transition] gives diagonal junctions
/// a thermal order parameter. [Self::with_viscoplasticity] changes the relaxed shape.
/// [Self::with_heat_bath] exchanges heat with an environment
/// held at the reference temperature. The default is lossless and insulated.
///
/// `lambda_ratio` is the ratio λ/G of the first Lamé parameter to the
/// shear modulus. The time step must resolve the fastest small-strain
/// longitudinal wave. Strong nonlinear deformation needs finer steps.
///
/// ```
/// use aether_optics::{ElasticSheet, Material};
/// let mut sheet = ElasticSheet::<1>::uniform(11, 9, Material::REFERENCE, 0.1)?;
/// sheet.impulse([5., 4.], [0., 0.], [0.2])?;
/// for _ in 0..20 { sheet.advance()?; }
/// assert!(sheet.balance().kinetic > 0.);
/// assert!(sheet.at([6., 4.]).unwrap().light[0] != 0.);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Debug, Clone)]
pub struct ElasticSheet<const N: usize = 1> {
    width: usize,
    dt: f64,
    lambda_ratio: f64,
    tick: u64,
    mass: Vec<f64>,
    // Immutable topology and material data are shared by cloned histories.
    // Keep the fallibly allocated buffer in place when wrapping it.
    mesh: Arc<Vec<Triangle>>,
    // Clones share a past until a successful tick separates their histories.
    // Probes hold only a weak reference, so an unbranched step never needs
    // a new identity, even when sampling several signals.
    history: Arc<()>,
    state: Vec<Node<N>>,
    scratch: Vec<Node<N>>,
    potential: Balance,
    thermal: Option<Thermal<N>>,
    stage: Option<Stage>,
}

// Fixed O(nodes) scratch storage independent of the number of optical modes.
#[derive(Clone, Debug)]
struct Stage {
    position: Vec<[f64; 2]>,
    heat: Vec<f64>,
}

fn edge_kick(dt: f64) -> f64 {
    (3. - 5_f64.sqrt()) * 0.25 * dt
}

fn filled<T: Clone>(n: usize, value: T) -> Result<Vec<T>, &'static str> {
    let mut data = Vec::new();
    data.try_reserve_exact(n)
        .map_err(|_| "sheet allocation failed")?;
    data.resize(n, value);
    Ok(data)
}

impl<const N: usize> ElasticSheet<N> {
    /// Homogeneous sheet with λ = G.
    pub fn uniform(
        width: usize,
        height: usize,
        material: Material,
        dt: f64,
    ) -> Result<Self, &'static str> {
        Self::from_fn(width, height, 1., dt, |_, _| material)
    }

    /// Material is specified per reference square, in row-major order.
    /// Width and height count nodes, so there are (width−1)(height−1) squares.
    pub fn from_fn(
        width: usize,
        height: usize,
        lambda_ratio: f64,
        dt: f64,
        mut medium: impl FnMut(usize, usize) -> Material,
    ) -> Result<Self, &'static str> {
        if N == 0
            || width < 2
            || height < 2
            || !(dt > 0. && dt.is_finite())
            || !(lambda_ratio >= 0. && lambda_ratio.is_finite())
        {
            return Err("expected a 2D sheet, transverse modes, finite λ/G ≥ 0 and Δt > 0");
        }
        let count = width.checked_mul(height).ok_or("sheet size overflow")?;
        let mut mass = filled(count, 0.)?;
        let mut mesh = Vec::new();
        mesh.try_reserve_exact((width - 1) * (height - 1) * 2)
            .map_err(|_| "mesh allocation failed")?;
        for y in 0..height - 1 {
            for x in 0..width - 1 {
                let material = medium(x, y);
                let cp = material.speed() * (lambda_ratio + 2.).sqrt();
                if cp * dt > 0.25 || !(material.shear_modulus() * lambda_ratio).is_finite() {
                    return Err("reduce Δt to resolve the fastest longitudinal wave");
                }
                let i = y * width + x;
                let j = i + width + 1;
                for (nodes, sign) in [([i, i + 1, i + width], 1.), ([j, j - 1, j - width], -1.)] {
                    // Each triangle gives 1/3 of its mass to each node.
                    for node in nodes {
                        mass[node] += material.density() / 6.;
                    }
                    mesh.push(Triangle {
                        nodes,
                        sign,
                        material,
                    });
                }
            }
        }
        if !mass.iter().all(|m| m.is_finite() && m.recip().is_finite()) {
            return Err("unrepresentable lumped mass");
        }
        Ok(Self {
            width,
            dt,
            lambda_ratio,
            tick: 0,
            mass,
            mesh: Arc::new(mesh),
            history: Arc::new(()),
            state: filled(count, Node::REST)?,
            scratch: filled(count, Node::REST)?,
            thermal: None,
            stage: None,
            potential: Balance {
                min_area_ratio: 1.,
                ..Balance::default()
            },
        })
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn time_step(&self) -> f64 {
        self.dt
    }
    pub fn dimensions(&self) -> [usize; 2] {
        [self.width, self.mass.len() / self.width]
    }

    fn position(&self, i: usize) -> [f64; 2] {
        let q = &self.state[i].q;
        [(i % self.width) as f64 + q.x, (i / self.width) as f64 + q.y]
    }

    /// Lumped reference mass including any attached [EmbeddedBody]. This is unchanged
    /// by deformation, heating or motion through the laboratory.
    pub fn node_mass(&self, x: usize, y: usize) -> Option<f64> {
        (x < self.width && y < self.dimensions()[1]).then(|| self.mass[y * self.width + x])
    }

    /// Follow a particular material point, even as it moves past probes.
    pub fn node_position(&self, x: usize, y: usize) -> Option<[f64; 2]> {
        (x < self.width && y < self.dimensions()[1]).then(|| self.position(y * self.width + x))
    }

    /// Uniform change of initial or current velocity. Subsequent steps
    /// require no external wind input.
    pub fn boost(&mut self, delta: Wind) -> Result<(), &'static str> {
        let [x, y] = delta.components();
        if !self.state.iter().zip(&self.mass).all(|(p, m)| {
            Dof {
                x: p.v.x + x,
                y: p.v.y + y,
                u: p.v.u,
            }
            .admissible_rate(*m)
        }) {
            return Err("unrepresentable uniform velocity");
        }
        if let Some(th) = &mut self.thermal {
            th.mobiles.boost([x, y])?;
        }
        for p in &mut self.state {
            p.v.x += x;
            p.v.y += y;
        }
        Ok(())
    }

    // Invert each affine triangle map. At a shared edge either element
    // gives the same interpolated displacement and velocity.
    fn locate(&self, [x, y]: [f64; 2]) -> Option<(usize, Gradient, [f64; 3])> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        for (index, &tri) in self.mesh.iter().enumerate() {
            let [ox, oy] = self.position(tri.nodes[0]);
            let g = tri.gradient(&self.state)?;
            let [a, b, c, d] = g.inv_t;
            let r = tri.sign * (a * (x - ox) + c * (y - oy));
            let s = tri.sign * (b * (x - ox) + d * (y - oy));
            let weights = [1. - r - s, r, s];
            if weights.iter().all(|z| (-1e-12..=1. + 1e-12).contains(z)) {
                let weights = weights.map(|z| z.max(0.));
                let sum = weights.iter().sum::<f64>();
                return Some((index, g, weights.map(|z| z / sum)));
            }
        }
        None
    }

    /// Passive sample at a fixed lab position. None outside the sheet.
    pub fn at(&self, point: [f64; 2]) -> Option<LocalState<N>> {
        let (index, g, w) = self.locate(point)?;
        let tri = self.mesh[index];
        let mut temperature_rise = 0.;
        let mut q = Dof::ZERO;
        let mut v = Dof::ZERO;
        for (i, z) in tri.nodes.into_iter().zip(w) {
            q.add(z, self.state[i].q);
            v.add(z, self.state[i].v);
            if let Some(thermal) = &self.thermal {
                temperature_rise += z * thermal.node(i).temperature_rise();
            }
        }
        let gradient = tri.velocity_gradient(g, &self.state);
        let mut mu = tri.material.shear_modulus();
        let mut element_temperature_rise = 0.;
        let mut dissipation = Dissipation::default();
        if let Some(th) = &self.thermal {
            element_temperature_rise = feedback::mean_rise(tri, &th.energy, &th.capacity);
            let p = th.cells[index / 2];
            dissipation = if let Some(coupling) = &th.feedback {
                mu *= coupling.law.stiffness(element_temperature_rise);
                coupling.law.transport(p, element_temperature_rise).ok()?
            } else {
                p
            };
        }
        Some(LocalState {
            material: Material::new(tri.material.density() / g.j, mu).ok()?,
            element_temperature_rise,
            dissipation,
            area_ratio: g.j,
            temperature_rise,
            velocity: [v.x, v.y],
            divergence: gradient.divergence(),
            vorticity: gradient.vorticity(),
            light: q.u,
            light_rate: v.u,
        })
    }

    /// Transfer momentum at a lab point. The same barycentric weights
    /// distribute an impulse and measure velocity at the source.
    pub fn impulse(
        &mut self,
        point: [f64; 2],
        momentum: [f64; 2],
        optical: [f64; N],
    ) -> Result<(), &'static str> {
        let (idx, _, weights) = self.locate(point).ok_or("impulse outside the sheet")?;
        let tri = self.mesh[idx];
        let kick = Dof {
            x: momentum[0],
            y: momentum[1],
            u: optical,
        };
        let mut next = tri.nodes.map(|i| self.state[i].v);
        for ((v, i), w) in next.iter_mut().zip(tri.nodes).zip(weights) {
            v.add(w / self.mass[i], kick);
            if !v.admissible_rate(self.mass[i]) {
                return Err("unrepresentable impulse");
            }
        }
        for (i, v) in tri.nodes.into_iter().zip(next) {
            self.state[i].v = v;
        }
        Ok(())
    }

    /// Add transverse velocity using an array attached to the material
    /// nodes. On a previously dark mode the work is exactly ½ Σ mᵢ wᵢ²,
    /// independent of the current elastic moduli and the deformation.
    /// A source can also add or subtract work on a mode that is in use.
    pub fn kick_profile(
        &mut self,
        mut profile: impl FnMut([usize; 2]) -> [f64; N],
    ) -> Result<(), &'static str> {
        self.scratch.copy_from_slice(&self.state);
        let mut active = false;
        for (i, p) in self.scratch.iter_mut().enumerate() {
            for (w, delta) in
                p.v.u
                    .iter_mut()
                    .zip(profile([i % self.width, i / self.width]))
            {
                active |= delta != 0.;
                *w += delta;
            }
            if !p.v.admissible_rate(self.mass[i]) {
                return Err("unrepresentable transverse kick");
            }
        }
        if !active {
            return Err("empty transverse kick");
        }
        std::mem::swap(&mut self.state, &mut self.scratch);
        Ok(())
    }

    /// Inject a fixed positive amount of work into one transverse mode.
    /// Return the positive multiplier applied to a material velocity profile.
    /// Residual waves are retained, including their interference with the kick.
    pub fn kick_with_work(
        &mut self,
        mode: usize,
        work: f64,
        mut profile: impl FnMut([usize; 2]) -> f64,
    ) -> Result<f64, &'static str> {
        if mode >= N || !work.is_finite() || work <= 0. {
            return Err("expected a valid transverse mode and positive work");
        }
        self.scratch.copy_from_slice(&self.state);
        let mut norm = 0.;
        let mut cross = 0.;
        for (i, p) in self.scratch.iter_mut().enumerate() {
            let u = profile([i % self.width, i / self.width]);
            norm += self.mass[i] * u * u;
            cross += self.mass[i] * u * p.v.u[mode];
            p.v.u[mode] = u;
        }
        if !norm.is_finite() || norm <= 0. || !cross.is_finite() {
            return Err("invalid velocity profile for fixed work");
        }
        // work = cross * gain + norm * gain² / 2. Use the root that
        // avoids cancellation for each sign of the residual projection.
        let d = cross.hypot(norm.sqrt() * work.sqrt() * std::f64::consts::SQRT_2);
        let gain = if cross >= 0. {
            work / (0.5 * d + 0.5 * cross)
        } else {
            (d - cross) / norm
        };
        if !gain.is_finite() || gain <= 0. {
            return Err("unrepresentable source gain");
        }
        let mut actual = 0.;
        for (i, p) in self.scratch.iter_mut().enumerate() {
            let old = self.state[i].v.u[mode];
            let new = old + gain * p.v.u[mode];
            p.v.u[mode] = new;
            if !p.v.admissible_rate(self.mass[i]) {
                return Err("unrepresentable transverse kick");
            }
            actual += self.mass[i] * (new - old) * (0.5 * old + 0.5 * new);
        }
        if !actual.is_finite() || (actual - work).abs() > 1e-9 * work {
            return Err("work too small relative to existing field");
        }
        std::mem::swap(&mut self.state, &mut self.scratch);
        Ok(gain)
    }

    /// Pluck the transverse field at a lab point without adding net
    /// transverse momentum. Recompute optical and material forces together.
    pub fn pluck(&mut self, point: [f64; 2], displacement: [f64; N]) -> Result<(), &'static str> {
        let (idx, _, w) = self.locate(point).ok_or("source outside the sheet")?;
        let tri = self.mesh[idx];
        if !displacement.iter().all(|v| v.is_finite()) {
            return Err("non-finite source");
        }
        self.change_light(false, |nodes| {
            for (idx, weight) in tri.nodes.into_iter().zip(w) {
                for (u, d) in nodes[idx].q.u.iter_mut().zip(displacement) {
                    *u += weight * d;
                }
            }
        })
    }

    /// Add a spatially extended transverse displacement. The profile is
    /// evaluated once at each current node position in the lab frame.
    /// This prepares a smooth beam or standing wave in a single force pass.
    pub fn pluck_profile(
        &mut self,
        mut profile: impl FnMut([f64; 2]) -> [f64; N],
    ) -> Result<(), &'static str> {
        let width = self.width;
        self.change_light(false, |nodes| {
            for (i, node) in nodes.iter_mut().enumerate() {
                let p = [(i % width) as f64 + node.q.x, (i / width) as f64 + node.q.y];
                for (u, d) in node.q.u.iter_mut().zip(profile(p)) {
                    *u += d;
                }
            }
        })
    }

    fn change_light(
        &mut self,
        clear: bool,
        edit: impl FnOnce(&mut [Node<N>]),
    ) -> Result<(), &'static str> {
        self.scratch.copy_from_slice(&self.state);
        edit(&mut self.scratch);
        if let Some(th) = &mut self.thermal {
            th.begin_structure();
            if let Some(c) = &mut th.feedback {
                c.begin();
                if let Some(m) = th.memory.as_mut().filter(|m| m.flow_time.is_some()) {
                    m.scratch.copy_from_slice(&m.state);
                    if clear {
                        for b in &mut m.scratch {
                            b.relaxed = [[0.; 2]; N];
                        }
                    }
                }
                th.scratch.copy_from_slice(&th.energy);
                th.adiabatic(&self.mesh, &self.scratch, self.lambda_ratio)?;
            }
        }
        let th = self.thermal.as_ref();
        let branches = if clear {
            None
        } else {
            th.and_then(|t| t.memory.as_ref())
                .map(|m| m.state.as_slice())
        };
        let potential = Self::internal(
            &self.mesh,
            self.lambda_ratio,
            &mut self.scratch,
            branches,
            th,
        )?;
        if let Some(th) = &mut self.thermal {
            if th.feedback.is_some() {
                th.commit_temperature()?;
            }
            if clear {
                if let Some(m) = &mut th.memory {
                    m.clear();
                }
            }
        }
        std::mem::swap(&mut self.state, &mut self.scratch);
        self.potential = potential;
        Ok(())
    }

    fn internal(
        mesh: &[Triangle],
        lambda_ratio: f64,
        nodes: &mut [Node<N>],
        branches: Option<&[Branch<N>]>,
        thermal: Option<&Thermal<N>>,
    ) -> Result<Balance, &'static str> {
        for p in &mut *nodes {
            p.f = Dof::ZERO;
        }
        let mut potential = Balance {
            min_area_ratio: f64::INFINITY,
            ..Balance::default()
        };
        for (idx, &tri) in mesh.iter().enumerate() {
            let spring = branches.map(|b| &b[idx]).filter(|b| b.modulus > 0.);
            let response = match thermal {
                Some(th) => th.response(tri, idx, lambda_ratio)?,
                None => Response::COLD,
            };
            let [fx, fy] = tri.stress(nodes, lambda_ratio, spring, response, &mut potential)?;
            let [a, b, c] = tri.nodes;
            let weight = 0.5 * tri.sign;
            nodes[a].f.add(weight, fx);
            nodes[a].f.add(weight, fy);
            nodes[b].f.add(-weight, fx);
            nodes[c].f.add(-weight, fy);
        }
        if let Some(b) = thermal.and_then(|t| t.bonds.as_ref()) {
            b.forces(mesh, nodes, &mut potential)?;
        }
        if !potential.energy().is_finite() || !nodes.iter().all(|p| p.f.finite()) {
            return Err("non-finite strain energy or force");
        }
        Ok(potential)
    }

    fn update_forces(&mut self) -> Result<Balance, &'static str> {
        let thermal = self.thermal.as_ref();
        let branches = thermal
            .and_then(|t| t.memory.as_ref())
            .map(|m| m.scratch.as_slice());
        Self::internal(
            &self.mesh,
            self.lambda_ratio,
            &mut self.scratch,
            branches,
            thermal,
        )
    }

    /// Use two half-drifts with three symmetric force kicks in the
    /// reversible part. This costs one extra force evaluation per tick
    /// and reduces the energy bias of weakly excited elastic modes.
    /// The method remains second order. Thermal stress draws, bath
    /// exchanges and the observation clock retain the original cadence.
    /// The default is velocity Verlet.
    pub fn with_two_stage_integrator(mut self) -> Result<Self, &'static str> {
        if self.stage.is_none() {
            self.stage = Some(Stage {
                position: filled(self.state.len(), [0.; 2])?,
                heat: filled(self.state.len(), 0.)?,
            });
        }
        Ok(self)
    }

    fn kick_and_drift<const M: usize>(
        &mut self,
        kick: f64,
        drift: f64,
        mut probes: Option<&mut LightProbes<M>>,
    ) -> Result<Balance, &'static str> {
        if let Some(stage) = &mut self.stage {
            for (start, node) in stage.position.iter_mut().zip(&self.scratch) {
                *start = [node.q.x, node.q.y];
            }
        }
        for (p, m) in self.scratch.iter_mut().zip(&self.mass) {
            p.v.add(kick / m, p.f);
        }
        if let Some(light) = probes.as_deref_mut() {
            light.transport::<N, false>(self, 0.5 * drift)?;
            light.drift(drift);
        }
        for p in &mut self.scratch {
            p.q.add(drift, p.v);
            if !p.q.finite() {
                return Err("non-finite displacement");
            }
        }
        for &tri in self.mesh.iter() {
            let start = match &self.stage {
                Some(stage) => tri.geometry(tri.nodes.map(|i| stage.position[i])),
                None => tri.gradient(&self.state),
            };
            if !tri.valid_drift(start, &self.scratch) {
                return Err("a material triangle collapsed during this step");
            }
        }
        if let Some(light) = probes {
            light.transport::<N, true>(self, 0.5 * drift)?;
        }
        if let Some(thermal) = &mut self.thermal {
            thermal.adiabatic(&self.mesh, &self.scratch, self.lambda_ratio)?;
        }
        self.update_forces()
    }

    /// Elastic motion between symmetric half-steps of thermal evolution.
    /// Stress relaxation also changes forces at fixed positions. Commit the
    /// fields, internal strains and heat together after validation.
    pub fn advance(&mut self) -> Result<(), &'static str> {
        self.step::<0>(None)
    }

    fn step<const M: usize>(
        &mut self,
        mut probes: Option<&mut LightProbes<M>>,
    ) -> Result<(), &'static str> {
        let tick = self.tick.checked_add(1).ok_or("sheet clock exhausted")?;
        let half = 0.5 * self.dt;
        let mut heat = Heat::default();

        self.scratch.copy_from_slice(&self.state);
        if let Some(thermal) = &mut self.thermal {
            thermal.sweep::<false, M>(
                &self.mesh,
                &self.mass,
                &mut self.scratch,
                half,
                &mut heat,
                probes.as_deref_mut(),
            )?;
            if thermal.forces_change() {
                self.update_forces()?;
            }
        }
        let (mut potential, final_kick) = if let Some(stage) = &mut self.stage {
            // Two symmetric drifts. For a linear oscillator this root of
            // 4λ²−6λ+1=0 cancels the leading energy error, not the phase error.
            let edge = edge_kick(self.dt);
            if let Some(thermal) = &self.thermal {
                stage.heat.copy_from_slice(&thermal.scratch);
            }
            if let Some(light) = probes.as_deref_mut() {
                light.kick(self, edge)?;
            }
            self.kick_and_drift(edge, half, probes.as_deref_mut())?;
            if let Some(light) = probes.as_deref_mut() {
                light.kick(self, self.dt - 2. * edge)?;
            }
            // Both evaluations of C ln(T) − D use the original D. Restore
            // the post-sweep heat so the midpoint work is counted only once.
            if let (Some(thermal), Some(stage)) = (&mut self.thermal, &self.stage) {
                thermal.scratch.copy_from_slice(&stage.heat);
            }
            (
                self.kick_and_drift(self.dt - 2. * edge, half, probes.as_deref_mut())?,
                edge,
            )
        } else {
            if let Some(light) = probes.as_deref_mut() {
                light.kick(self, half)?;
            }
            (
                self.kick_and_drift(half, self.dt, probes.as_deref_mut())?,
                half,
            )
        };
        if let Some(light) = probes.as_deref_mut() {
            light.kick(self, final_kick)?;
        }
        for (p, m) in self.scratch.iter_mut().zip(&self.mass) {
            p.v.add(final_kick / m, p.f);
            if !p.v.admissible_rate(*m) {
                return Err("unrepresentable kinetic energy");
            }
        }
        if let Some(thermal) = &mut self.thermal {
            thermal.sweep::<true, M>(
                &self.mesh,
                &self.mass,
                &mut self.scratch,
                half,
                &mut heat,
                probes.as_deref_mut(),
            )?;
            if thermal.forces_change() {
                potential = self.update_forces()?;
            }
        }
        if probes.is_some_and(|p| !p.finite()) {
            return Err("non-finite weak light");
        }
        if let Some(thermal) = &mut self.thermal {
            if !self
                .scratch
                .iter()
                .zip(&self.mass)
                .all(|(p, m)| p.v.admissible_rate(*m))
            {
                return Err("unrepresentable viscous velocity");
            }
            thermal.commit(heat)?;
        }
        if Arc::strong_count(&self.history) > 1 {
            self.history = Arc::new(());
        }
        std::mem::swap(&mut self.state, &mut self.scratch);
        self.tick = tick;
        self.potential = potential;
        Ok(())
    }

    /// Remove all transverse excitations including stored stress, returning
    /// their energy to the caller. With feedback the extraction is
    /// isentropic, so the temperature may also change reversibly.
    /// Positions, material momentum and time are preserved. This is an
    /// explicit open-system operation, never applied during free evolution.
    pub fn absorb_light(&mut self) -> Result<f64, &'static str> {
        let before = self.balance();
        self.change_light(true, |nodes| {
            for p in nodes {
                p.q.u = [0.; N];
                p.v.u = [0.; N];
            }
        })?;
        if self.thermal.as_ref().is_some_and(|t| t.feedback.is_some()) {
            let after = self.balance();
            return Ok(before.optical
                + (before.thermal - after.thermal)
                + (before.thermoelastic - after.thermoelastic));
        }
        Ok(before.optical)
    }

    /// Conservative upper bound on the norm of the transverse velocity
    /// at any point. All vibrational, elastic and non-translational kinetic
    /// energy could in principle concentrate at the lightest node. With
    /// thermal coupling to strain or phase include thermal availability too. An external input can
    /// raise the bound. The numerical integrator has finite energy error.
    /// With fluctuating stresses, present availability cannot bound all
    /// future realizations. Return infinity to prevent premature reclamation.
    pub fn signal_speed_bound(&self) -> f64 {
        if self
            .thermal
            .as_ref()
            .is_some_and(|t| t.fluctuations.is_some())
        {
            return f64::INFINITY;
        }
        let b = self.balance();
        let [vx, vy] = b.momentum.map(|p| p / b.mass);
        // Compute the kinetic energy in the centre of mass frame directly
        // to avoid subtracting two almost equal numbers in a strong wind.
        let mut energy = b.strain + b.optical;
        if self.thermal.as_ref().is_some_and(|t| {
            t.feedback.as_ref().is_some_and(|c| c.law.thermoelastic())
                || t.bonds.as_ref().is_some_and(|b| b.phase.is_some())
        }) {
            energy += b.thermal_availability;
        }
        if let Some(th) = &self.thermal {
            for body in th.mobiles.states() {
                let [x, y] = body.velocity;
                energy += 0.5 * body.body.mass * ((x - vx).powi(2) + (y - vy).powi(2));
            }
        }
        let mut lightest = f64::INFINITY;
        for (p, &m) in self.state.iter().zip(&self.mass) {
            energy += 0.5 * m * ((p.v.x - vx).powi(2) + (p.v.y - vy).powi(2));
            lightest = lightest.min(m);
        }
        std::f64::consts::SQRT_2 * energy.sqrt() / lightest.sqrt()
    }

    pub fn balance(&self) -> Balance {
        let mut b = self.potential;
        if let Some(thermal) = &self.thermal {
            b.thermal = thermal.energy.iter().sum();
            for body in &thermal.bodies {
                let node = body.thermal();
                let rise = node.temperature_rise();
                b.body_mass += body.mass();
                b.body_thermal += node.energy;
                b.thermal_availability += node.capacity * (rise - rise.ln_1p()).max(0.);
            }
            thermal.mobiles.balance(&mut b);
            b.thermal += b.body_thermal;
            b.generated = thermal.generated;
            if let Some(noise) = &thermal.fluctuations {
                b.fluctuations = noise.exchange();
            }
            if let Some(bath) = &thermal.bath {
                b.exchange = bath.exchange;
            }
            if let Some(coupling) = &thermal.feedback {
                b.thermoelastic = coupling.internal_correction();
            }
            for (&q, &c) in thermal.energy.iter().zip(&thermal.capacity) {
                let rise = q / c;
                b.thermal_availability += c * (rise - rise.ln_1p()).max(0.);
            }
        }
        for (i, (node, &m)) in self.state.iter().zip(&self.mass).enumerate() {
            let v = &node.v;
            let [x, y] = self.position(i);
            b.mass += m;
            b.momentum[0] += m * v.x;
            b.momentum[1] += m * v.y;
            b.angular_momentum += m * (x * v.y - y * v.x);
            b.kinetic += 0.5 * m * (v.x * v.x + v.y * v.y);
            b.optical += 0.5 * m * v.u.iter().map(|x| x * x).sum::<f64>();
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_force_is_the_negative_energy_gradient() {
        let sheet = ElasticSheet::<2>::from_fn(4, 3, 1.8, 0.05, |x, y| {
            Material::new(1. + x as f64 * 0.1, 0.7 + y as f64 * 0.5).unwrap()
        })
        .unwrap();
        let mut nodes = sheet.state.clone();
        for (i, p) in nodes.iter_mut().enumerate() {
            let t = i as f64;
            p.q = Dof {
                x: 0.1 * (t * 1.33).sin(),
                y: 0.09 * (0.89 * t).cos(),
                u: [0.25 * t.sin(), 0.15 * (t * 0.73).cos()],
            };
        }
        let memory = relaxation::Relaxation::new(
            &sheet.mesh,
            &nodes,
            &[Dissipation {
                optical_relaxation_time: 0.25,
                ..Dissipation::viscous(0.28)
            }; 6],
            sheet.dt,
        )
        .unwrap()
        .unwrap();
        // Displace the field relative to the relaxed gradients to
        // exercise both stresses, including the material reaction.
        nodes[1].q.u = [0.31, -0.47];
        nodes[5].q.u = [-0.25, 0.19];
        check_forces(&sheet, &mut nodes, None);
        check_forces(&sheet, &mut nodes, Some(&memory.state));
    }

    fn check_forces(sheet: &ElasticSheet<2>, nodes: &mut [Node<2>], memory: Option<&[Branch<2>]>) {
        let eval = |nodes: &mut [Node<2>]| {
            ElasticSheet::internal(&sheet.mesh, sheet.lambda_ratio, nodes, memory, None)
                .unwrap()
                .energy()
        };
        differences(nodes, eval);
    }

    #[test]
    fn hot_forces_equal_the_energy_gradient_at_fixed_nodal_entropy() {
        let mut sheet = ElasticSheet::<2>::from_fn(4, 3, 1.3, 0.04, |x, y| {
            Material::new(1. + x as f64 * 0.1, 0.7 + y as f64 * 0.5).unwrap()
        })
        .unwrap()
        .with_dissipation(Dissipation {
            optical_relaxation_time: 0.25,
            absorption_rate: 0.5,
            ..Dissipation::viscous(0.28)
        })
        .unwrap()
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.08,
            modulus_slope: 0.75,
            viscosity_slope: -1.,
        })
        .unwrap();
        sheet.pluck([1., 1.], [0.34, -0.22]).unwrap();
        sheet
            .impulse([2., 1.], [0.17, -0.14], [-0.14, 0.3])
            .unwrap();
        for _ in 0..11 {
            sheet.advance().unwrap();
        }
        let entropy = sheet.balance().entropy_change();
        assert!(entropy > 0.01);
        differences(&mut sheet.state.clone(), |nodes| {
            let mut trial = sheet.clone();
            trial
                .change_light(false, |q| q.copy_from_slice(nodes))
                .unwrap();
            let b = trial.balance();
            assert!((b.entropy_change() - entropy).abs() < 1e-13);
            nodes.copy_from_slice(&trial.state);
            b.energy()
        });
    }

    #[test]
    fn plastic_stresses_are_energy_gradients_at_fixed_history_and_entropy() {
        let mut s = ElasticSheet::<2>::from_fn(4, 3, 1.7, 0.05, |x, y| {
            Material::new(1. + x as f64 * 0.1, 0.7 + y as f64 * 0.5).unwrap()
        })
        .unwrap()
        .with_dissipation(Dissipation::viscous(0.12))
        .unwrap()
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.04,
            modulus_slope: 1.8,
            viscosity_slope: 0.,
        })
        .unwrap()
        .with_viscoplasticity(Viscoplasticity {
            compaction: Some(Compaction {
                time: 0.1,
                yield_compression: 0.001,
                limit: 0.12,
            }),
            ..Viscoplasticity::maxwell(0.3)
        })
        .unwrap();
        s.impulse([1., 1.], [0.31, -0.21], [0.3, -0.2]).unwrap();
        for _ in 0..25 {
            s.advance().unwrap();
        }
        let b = s.balance();
        assert!(b.generated.plastic_shear > 0. && b.generated.compaction > 0.);
        differences(&mut s.state.clone(), |nodes| {
            let mut trial = s.clone();
            trial
                .change_light(false, |q| q.copy_from_slice(nodes))
                .unwrap();
            let now = trial.balance();
            assert!((now.entropy_change() - b.entropy_change()).abs() < 1e-13);
            nodes.copy_from_slice(&trial.state);
            now.energy()
        });
    }

    #[test]
    fn the_combined_potential_generates_all_four_force_components() {
        let mut s = ElasticSheet::<2>::uniform(4, 3, Material::REFERENCE, 0.05)
            .unwrap()
            .with_dissipation(Dissipation::viscous(0.12))
            .unwrap()
            .with_thermal_feedback(ThermalFeedback {
                expansion: 0.05,
                modulus_slope: 1.4,
                viscosity_slope: -0.9,
            })
            .unwrap()
            .with_viscoplasticity(Viscoplasticity {
                compaction: Some(Compaction {
                    time: 0.8,
                    yield_compression: 0.0001,
                    limit: 0.15,
                }),
                ..Viscoplasticity::maxwell(0.7)
            })
            .unwrap()
            .with_annealing(Annealing {
                shear_memory: 0.2,
                area_memory: 0.3,
                activation: 6.,
            })
            .unwrap()
            .with_bond_exchange(BondExchange {
                mechanical: 0.3,
                optical: 0.8,
                cohesion: 0.004,
                rate: 0.3,
                activation: 2.,
            })
            .unwrap();
        s.impulse([1., 1.], [0.14, -0.21], [0.3, -0.2]).unwrap();
        for _ in 0..19 {
            s.advance().unwrap();
        }
        s.deposit_heat(|[x, _], p| 0.04 * x as f64 * p.capacity)
            .unwrap();
        let b = s.balance();
        assert!(b.bond_storage > 0. && b.hardening > 0.);
        differences(&mut s.state.clone(), |nodes| {
            let mut trial = s.clone();
            trial
                .change_light(false, |q| q.copy_from_slice(nodes))
                .unwrap();
            let now = trial.balance();
            assert!((now.entropy_change() - b.entropy_change()).abs() < 1e-13);
            nodes.copy_from_slice(&trial.state);
            now.energy()
        });
    }

    fn differences(nodes: &mut [Node<2>], eval: impl Fn(&mut [Node<2>]) -> f64) {
        eval(nodes);
        let h = 2e-6;
        for (i, n) in nodes.iter().enumerate() {
            for (axis, force) in [n.f.x, n.f.y, n.f.u[0], n.f.u[1]].into_iter().enumerate() {
                let energy = |s: f64| {
                    let mut perturbed = nodes.to_vec();
                    let d = &mut perturbed[i].q;
                    match axis {
                        0 => d.x += s,
                        1 => d.y += s,
                        _ => d.u[axis - 2] += s,
                    }
                    eval(&mut perturbed)
                };
                let numerical = (energy(-h) - energy(h)) / (2. * h);
                assert!(
                    (force - numerical).abs() < 2e-9,
                    "node {i}, axis {axis}: {force} vs {numerical}"
                );
            }
        }
    }

    #[test]
    fn rigid_rotation_and_translation_store_no_elastic_energy() {
        let mut sheet = ElasticSheet::<1>::uniform(7, 5, Material::REFERENCE, 0.1).unwrap();
        for (i, n) in sheet.state.iter_mut().enumerate() {
            let (x, y) = ((i % 7) as f64, (i / 7) as f64);
            n.q.x = 3. - y - x;
            n.q.y = 2. + x - y;
        }
        let balance = ElasticSheet::internal(
            &sheet.mesh,
            sheet.lambda_ratio,
            &mut sheet.state,
            None,
            None,
        )
        .unwrap();
        assert_eq!(balance.strain, 0.);
        for n in &sheet.state {
            assert_eq!([n.f.x, n.f.y], [0.; 2]);
        }
    }
}
