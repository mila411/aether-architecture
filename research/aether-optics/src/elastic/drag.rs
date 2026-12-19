//! Linear test light on a deforming sheet. Compare transport velocities
//! on exactly the same background trajectory. See docs/notes/FLOW.md.

use super::{dissipation::cell_order, feedback::mean_rise, filled, ElasticSheet, Triangle};
use crate::Wind;
use std::sync::{Arc, Weak};

/// Fraction of local material velocity added to wave velocity in the lab.
/// FULL is the ordinary sheet's kinematics. NONE is a control with the
/// same evolving geometry, density, stiffness and dissipation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightDrag(f64);

impl LightDrag {
    pub const NONE: Self = Self(0.);
    pub const FULL: Self = Self(1.);

    pub fn new(fraction: f64) -> Result<Self, &'static str> {
        if !(0.0..=1.).contains(&fraction) {
            return Err("expected a light drag fraction in [0,1]");
        }
        Ok(Self(fraction))
    }

    /// First-order Fresnel coefficient of a translating nondispersive
    /// host with a specified index n ≥ 1. An imposed comparison, never
    /// an additional correction to the velocity of the aether itself.
    pub fn fresnel(index: f64) -> Result<Self, &'static str> {
        if !(index >= 1. && index.is_finite()) {
            return Err("expected a finite host index ≥ 1");
        }
        Self::new(1. - index.recip().powi(2))
    }

    pub fn fraction(self) -> f64 {
        self.0
    }

    /// Uniform-medium reference for [Wind::flight].
    pub fn wind(self, velocity: Wind) -> Wind {
        let [x, y] = velocity.components();
        Wind::new(x * self.0, y * self.0).expect("finite wind scaled by a fraction")
    }
}

/// All weak fields are sampled at the same laboratory point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProbeReading<const M: usize> {
    /// Local material velocity in the laboratory frame.
    pub velocity: [f64; 2],
    pub displacement: [f64; M],
    /// ∂t u + α v·∇u. Comparable to LocalState::light_rate for α=1.
    pub rate: [f64; M],
    /// ∂t u at a fixed laboratory coordinate, using this element's gradient.
    pub laboratory_rate: [f64; M],
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Field<const M: usize> {
    pub(super) q: [f64; M],
    pub(super) r: [f64; M],
}

/// M independent test pulses. Their work is a normalization. They
/// exert no force and contribute no energy or heat to the background.
/// Ordinary transverse modes still do all three. Use the same sheet
/// throughout. To branch an experiment, clone both the sheet and the
/// probes before advancing either. A completed step separates sibling
/// histories, even on the same mesh and at the same tick. Instantaneous
/// inputs such as a new emission can still be applied between ticks.
///
/// Each weak field experiences the same local absorption, instantaneous
/// optical viscosity, Maxwell relaxation and load-bearing optical bonds
/// as a fresh transverse mode. Weak pulses cannot change the bond populations.
/// Its internal spring follows the material for every drag fraction.
///
/// [Self::advance] moves the sheet and the probes together by one tick.
/// Dropping the probes has no physical effect on the sheet.
///
/// ```
/// use aether_optics::{ElasticSheet, LightDrag, LightProbes, Material};
/// let mut sheet = ElasticSheet::<1>::uniform(9, 5, Material::REFERENCE, 0.08)?;
/// let mut probes = LightProbes::launch(&sheet, [LightDrag::NONE, LightDrag::FULL],
///     1e-5, |[x, _]| if x == 2 { 1. } else { 0. })?;
/// probes.advance(&mut sheet)?;
/// let reading = probes.at(&sheet, [3.,2.]).unwrap();
/// assert_eq!(reading.rate[0], reading.rate[1]);
/// assert_eq!(sheet.balance().energy(), 0.);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Debug)]
pub struct LightProbes<const M: usize> {
    pub(super) drag: [LightDrag; M],
    history: Weak<()>,
    tick: u64,
    order: Vec<usize>,
    state: Vec<Field<M>>,
    pub(super) trial: Vec<Field<M>>,
    // Empty unless the background has a relaxing optical stress.
    relaxed: Vec<[[f64; 2]; M]>,
    next_relaxed: Vec<[[f64; 2]; M]>,
}

impl<const M: usize> LightProbes<M> {
    /// Give each probe the same mass-normalized velocity profile on
    /// the material nodes, starting at zero transverse displacement.
    pub fn launch<const N: usize>(
        sheet: &ElasticSheet<N>,
        drag: [LightDrag; M],
        work: f64,
        mut profile: impl FnMut([usize; 2]) -> f64,
    ) -> Result<Self, &'static str> {
        Self::launch_profiles(sheet, drag, work, |node| [profile(node); M])
    }

    /// Launch distinct profiles at the same instant on exactly one
    /// background, e.g. exchanging two sources and receivers. Each
    /// profile must be nonzero and is independently normalized.
    pub fn launch_profiles<const N: usize>(
        sheet: &ElasticSheet<N>,
        drag: [LightDrag; M],
        work: f64,
        mut profiles: impl FnMut([usize; 2]) -> [f64; M],
    ) -> Result<Self, &'static str> {
        if M == 0 || !(work > 0. && work.is_finite()) {
            return Err("expected test light with finite positive normalization");
        }
        let branches = sheet
            .thermal
            .as_ref()
            .and_then(|t| t.memory.as_ref())
            .map_or(0, |b| b.state.len());
        let dimensions = sheet.dimensions();
        let dark = Field {
            q: [0.; M],
            r: [0.; M],
        };
        let mut state = filled(sheet.mass.len(), dark)?;
        let mut norm = [0.; M];
        for (i, (f, m)) in state.iter_mut().zip(&sheet.mass).enumerate() {
            f.r = profiles([i % sheet.width, i / sheet.width]);
            for (n, v) in norm.iter_mut().zip(f.r) {
                *n += m * v * v;
            }
        }
        let gain = norm.map(|n| work.sqrt() * std::f64::consts::SQRT_2 / n.sqrt());
        if !gain.iter().all(|g| *g > 0. && g.is_finite()) {
            return Err("invalid probe profile or normalization");
        }
        let mut actual = [0.; M];
        for (f, m) in state.iter_mut().zip(&sheet.mass) {
            for ((v, g), e) in f.r.iter_mut().zip(gain).zip(&mut actual) {
                *v *= g;
                *e += 0.5 * m * *v * *v;
            }
        }
        if !actual
            .iter()
            .all(|e| *e > 0. && (e / work - 1.).abs() < 1e-9)
        {
            return Err("unrepresentable probe work");
        }
        let order = if drag.iter().all(|d| *d == LightDrag::FULL) {
            Vec::new()
        } else {
            cell_order(dimensions, |_| true)?
        };
        Ok(Self {
            drag,
            history: Arc::downgrade(&sheet.history),
            tick: sheet.tick,
            order,
            trial: filled(sheet.mass.len(), dark)?,
            relaxed: filled(branches, [[0.; 2]; M])?,
            next_relaxed: filled(branches, [[0.; 2]; M])?,
            state,
        })
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    fn compatible<const N: usize>(&self, sheet: &ElasticSheet<N>) -> bool {
        self.history.ptr_eq(&Arc::downgrade(&sheet.history))
            && sheet.tick() == self.tick
            && self.relaxed.is_empty() == sheet.thermal.as_ref().is_none_or(|t| t.memory.is_none())
    }

    pub fn advance<const N: usize>(
        &mut self,
        sheet: &mut ElasticSheet<N>,
    ) -> Result<(), &'static str> {
        if !self.compatible(sheet) {
            return Err("probe and background out of sync or incompatible");
        }
        self.begin();
        sheet.step(Some(self))?;
        self.commit(sheet);
        Ok(())
    }

    pub(super) fn begin(&mut self) {
        self.trial.copy_from_slice(&self.state);
        self.next_relaxed.copy_from_slice(&self.relaxed);
    }

    pub(super) fn commit<const N: usize>(&mut self, sheet: &ElasticSheet<N>) {
        std::mem::swap(&mut self.relaxed, &mut self.next_relaxed);
        std::mem::swap(&mut self.state, &mut self.trial);
        self.history = Arc::downgrade(&sheet.history);
        self.tick = sheet.tick();
    }

    /// Rates on one material node, suitable for integrating a receiver
    /// profile without a point search on every node.
    pub fn node_rate<const N: usize>(
        &self,
        sheet: &ElasticSheet<N>,
        x: usize,
        y: usize,
    ) -> Option<[f64; M]> {
        if !self.compatible(sheet) || x >= sheet.width || y >= sheet.dimensions()[1] {
            return None;
        }
        Some(self.state[y * sheet.width + x].r)
    }

    // Read-only views of committed data for frozen energy transport.
    pub(super) fn field(&self, i: usize) -> (&[f64; M], &[f64; M]) {
        let f = &self.state[i];
        (&f.q, &f.r)
    }

    pub(super) fn relaxed(&self, k: usize, m: usize) -> [f64; 2] {
        self.relaxed.get(k).map_or([0.; 2], |z| z[m])
    }

    /// Local absorption that each reference would produce at its chosen
    /// normalization. As with [ElasticSheet::absorption_power], this
    /// excludes viscosity. The sheet receives no heat from these probes.
    pub fn absorption_power<const N: usize>(
        &self,
        sheet: &ElasticSheet<N>,
        x: usize,
        y: usize,
    ) -> Option<[f64; M]> {
        let th = sheet.thermal.as_ref()?;
        let rates = self.node_rate(sheet, x, y)?;
        let i = y * sheet.width + x;
        Some(th.power(i, sheet.mass[i], rates))
    }

    pub fn at<const N: usize>(
        &self,
        sheet: &ElasticSheet<N>,
        point: [f64; 2],
    ) -> Option<ProbeReading<M>> {
        if !self.compatible(sheet) {
            return None;
        }
        let (index, g, w) = sheet.locate(point)?;
        let tri = sheet.mesh[index];
        let mut q = [0.; M];
        let mut r = [0.; M];
        let [mut vx, mut vy] = [0., 0.];
        for (i, a) in tri.nodes.into_iter().zip(w) {
            vx += a * sheet.state[i].v.x;
            vy += a * sheet.state[i].v.y;
            for m in 0..M {
                q[m] += a * self.state[i].q[m];
                r[m] += a * self.state[i].r[m];
            }
        }
        let [a, b, c, d] = g.inv_t;
        let [x, y, z] = tri.nodes.map(|i| &self.state[i].q);
        let laboratory_rate = std::array::from_fn(|m| {
            let dx = y[m] - x[m];
            let dy = z[m] - x[m];
            r[m] - self.drag[m].0 * tri.sign * (vx * (a * dx + b * dy) + vy * (c * dx + d * dy))
        });
        Some(ProbeReading {
            velocity: [vx, vy],
            displacement: q,
            rate: r,
            laboratory_rate,
        })
    }

    pub(super) fn finite(&self) -> bool {
        self.trial
            .iter()
            .all(|f| f.q.iter().chain(&f.r).all(|x| x.is_finite()))
            && self
                .next_relaxed
                .iter()
                .flatten()
                .flatten()
                .all(|v| v.is_finite())
    }

    pub(super) fn absorb(&mut self, i: usize, loss: f64) {
        for r in &mut self.trial[i].r {
            *r -= *r * loss;
        }
    }

    pub(super) fn dissipate(
        &mut self,
        nodes: [usize; 3],
        inverse: [f64; 3],
        weights: [f64; 3],
        impulse: f64,
    ) {
        for m in 0..M {
            let [x, y, z] = nodes.map(|i| self.trial[i].r[m]);
            let rate = weights[1] * (y - x) + weights[2] * (z - x);
            for ((i, w), mi) in nodes.into_iter().zip(weights).zip(inverse) {
                self.trial[i].r[m] -= mi * w * impulse * rate;
            }
        }
    }

    // The trial stresses see the same temperature-dependent decay
    // fraction as the real fields. They never contribute to midpoint heat.
    pub(super) fn relax(&mut self, index: usize, tri: Triangle, fraction: f64) {
        let [i, j, k] = tri.nodes.map(|idx| &self.trial[idx].q);
        for (m, z) in self.next_relaxed[index].iter_mut().enumerate() {
            z[0] += fraction * (tri.sign * (j[m] - i[m]) - z[0]);
            z[1] += fraction * (tri.sign * (k[m] - i[m]) - z[1]);
        }
    }

    // K = ∫ G ∇φᵢ·∇φⱼ dA on this exact stage of the background.
    pub(super) fn kick<const N: usize>(
        &mut self,
        sheet: &ElasticSheet<N>,
        h: f64,
    ) -> Result<(), &'static str> {
        let branches = sheet.thermal.as_ref().and_then(|t| t.memory.as_ref());
        for (index, &tri) in sheet.mesh.iter().enumerate() {
            let g = tri
                .gradient(&sheet.scratch)
                .ok_or("invalid probe geometry")?;
            let mut mu = tri.material.shear_modulus();
            if let Some(th) = &sheet.thermal {
                if let Some(coupling) = &th.feedback {
                    mu *= coupling
                        .law
                        .stiffness(mean_rise(tri, &th.scratch, &th.capacity));
                }
            }
            let [a, b, c, d] = g.inv_t;
            let [i, j, k] = tri.nodes;
            let primary = branches.is_some_and(|m| m.flow_time.is_some());
            let factor = if primary { 0. } else { 0.5 * g.j * mu * h };
            for m in 0..M {
                let [x, y, z] = tri.nodes.map(|idx| self.trial[idx].q[m]);
                let force = |dx: f64, dy: f64, f: f64| {
                    let gx = a * dx + b * dy;
                    let gy = c * dx + d * dy;
                    [f * (a * gx + c * gy), f * (b * gx + d * gy)]
                };
                let (dx, dy) = (y - x, z - x);
                let [mut u, mut v] = force(dx, dy, factor);
                if let Some(memory) = branches {
                    let [zx, zy] = self.next_relaxed[index][m];
                    let stiff = if primary {
                        mu
                    } else {
                        memory.scratch[index].modulus
                    };
                    let [p, q] = force(
                        dx - tri.sign * zx,
                        dy - tri.sign * zy,
                        0.5 * g.j * stiff * h,
                    );
                    u += p;
                    v += q;
                }
                self.trial[i].r[m] += (u + v) / sheet.mass[i];
                self.trial[j].r[m] -= u / sheet.mass[j];
                self.trial[k].r[m] -= v / sheet.mass[k];
            }
        }
        if let Some(b) = sheet
            .thermal
            .as_ref()
            .and_then(|t| t.bonds.as_ref())
            .filter(|b| b.law.optical > 0.)
        {
            for (index, (pair, weights)) in sheet.mesh.chunks_exact(2).zip(&b.scratch).enumerate() {
                for ([i, j], fraction) in super::bonds::diagonals(pair).into_iter().zip(weights) {
                    let stiffness = h * b.law.optical * (fraction * b.weight(index));
                    for m in 0..M {
                        let impulse = stiffness * (self.trial[j].q[m] - self.trial[i].q[m]);
                        self.trial[i].r[m] += impulse / sheet.mass[i];
                        self.trial[j].r[m] -= impulse / sheet.mass[j];
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn drift(&mut self, h: f64) {
        for f in &mut self.trial {
            for m in 0..M {
                f.q[m] += h * f.r[m];
            }
        }
    }

    // Grid velocity is already v. The relative correction on the grid
    // is (1−α)v·∇q. Its negative mass-adjoint transports momentum.
    // Each triangle gives a rank-one operator. Exponentiate both maps
    // at frozen geometry, reversing the order on the return sweep.
    pub(super) fn transport<const N: usize, const REVERSE: bool>(
        &mut self,
        sheet: &ElasticSheet<N>,
        h: f64,
    ) -> Result<(), &'static str> {
        let count = 2 * self.order.len();
        for offset in 0..count {
            let i = if REVERSE { count - 1 - offset } else { offset };
            let tri = sheet.mesh[2 * self.order[i / 2] + i % 2];
            let g = tri
                .gradient(&sheet.scratch)
                .ok_or("invalid transport geometry")?;
            let [p, q, r] = tri.nodes.map(|j| &sheet.scratch[j].v);
            let (vx, vy) = ((p.x + q.x + r.x) / 3., (p.y + q.y + r.y) / 3.);
            if vx == 0. && vy == 0. {
                continue;
            }
            let [a, b, c, d] = g.inv_t;
            let x = tri.sign * (a * vx + c * vy);
            let y = tri.sign * (b * vx + d * vy);
            let w = [-x - y, x, y];
            let mass = tri.material.density() / 6.;
            let z = tri.nodes.map(|j| mass / sheet.mass[j]);
            let trace = z[0] * w[0] + z[1] * x + z[2] * y;
            for (m, drag) in self.drag.iter().enumerate() {
                if *drag == LightDrag::FULL {
                    continue;
                }
                let step = h * (1. - drag.0);
                if step * (x.abs() + y.abs()) > 0.25 {
                    return Err("reduce Δt to resolve relative optical transport");
                }
                let [u, v, s] = tri.nodes.map(|j| self.trial[j].q[m]);
                let [p, q, r] = tri.nodes.map(|j| self.trial[j].r[m]);
                let displacement = step * exprel(step * trace) * (x * (v - u) + y * (s - u));
                let rate = step * exprel(-step * trace) * (p + q + r);
                for ((j, weight), share) in tri.nodes.into_iter().zip(w).zip(z) {
                    self.trial[j].q[m] += share * displacement;
                    self.trial[j].r[m] -= share * weight * rate;
                }
            }
        }
        Ok(())
    }
}

fn exprel(x: f64) -> f64 {
    if x == 0. {
        1.
    } else {
        x.exp_m1() / x
    }
}
