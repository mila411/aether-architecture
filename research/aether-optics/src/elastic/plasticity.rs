//! In-plane shear flow, compaction and optional recovery.
//! Only the stress-free shape changes. Mass and optical material
//! coefficients are never edited. See docs/notes/PLASTICITY.md.

use super::{
    annealing::{fraction, Annealing},
    feedback::{mean_rise, release, Coupling},
    filled, ElasticSheet, Gradient, Heat, Node, Triangle,
};

/// Short-time elastic response, long-time shear flow in each material
/// triangle. Times are in sheet units. Both thresholds are strains.
/// Flow times are fixed unless [Annealing] is enabled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viscoplasticity {
    /// Relaxation time of excess shear distortion at fixed deformation.
    pub shear_time: f64,
    /// Yield value of the difference of elastic principal stretches,
    /// divided by their geometric mean. Zero allows arbitrarily slow flow.
    pub yield_strain: f64,
    /// A separate, optional change of stress-free area under compression.
    pub compaction: Option<Compaction>,
}

impl Viscoplasticity {
    /// Area-preserving flow with a Maxwell small-strain shear response.
    /// [ElasticSheet::with_viscoplasticity] validates the time.
    pub const fn maxwell(shear_time: f64) -> Self {
        Self {
            shear_time,
            yield_strain: 0.,
            compaction: None,
        }
    }
}

/// Compression beyond a yield strain can permanently reduce the relaxed
/// area. This is a hypothesis independent of reversible density
/// changes due to ordinary elastic compression and thermal expansion.
/// [Annealing::area_memory] can enable recovery of the rest area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compaction {
    pub time: f64,
    /// Positive magnitude of the elastic logarithmic area compression
    /// at onset. Tension never produces compaction.
    pub yield_compression: f64,
    /// Maximum permanent logarithmic area reduction. At saturation the
    /// stress-free area is exp(−limit) times the original area.
    pub limit: f64,
}

/// History and present deformation of one triangle. Dimensions refer to
/// the initial sheet. Rigid translation and rotation change neither shear
/// nor area. A set of local relaxed shapes need not fit together globally.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeformationElement {
    pub cell: [usize; 2],
    /// Current map from material to laboratory coordinates, row major.
    pub gradient: [[f64; 2]; 2],
    pub area_ratio: f64,
    /// Squared lengths and dot product of the two reference axes in
    /// the current stress-free configuration (right Cauchy–Green tensor).
    pub rest_metric: [[f64; 2]; 2],
    pub rest_area_ratio: f64,
    /// Normalized difference of the current principal stretches.
    pub shear: f64,
    /// Same invariant of the stress-free map, independent of compaction.
    pub rest_shear: f64,
    /// Same invariant of the elastic map. With shape memory, yield
    /// uses distortion relative to the combined energy minimum.
    pub elastic_shear: f64,
}

// B is the inverse isochoric plastic metric. Store its two deviatoric
// components. B = [[q+x,y],[y,q-x]], q = sqrt(1+x²+y²), hence det B=1.
// No spin variable or incremental normalization of det is needed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RestShape {
    x: f64,
    y: f64,
    p: f64, // −log(J_p)
}

impl RestShape {
    pub const VIRGIN: Self = Self {
        x: 0.,
        y: 0.,
        p: 0.,
    };

    fn q(self) -> f64 {
        (1. + self.x * self.x + self.y * self.y).sqrt()
    }

    // Squared singular-value difference of F sqrt(B). Evaluate it as
    // a sum of squares to resolve strains even near full relaxation.
    fn distortion2(self, [a, b, c, d]: [f64; 4]) -> f64 {
        let q = self.q() + 1.;
        let u = (a - d) * q + (a + d) * self.x + (b - c) * self.y;
        let v = (c + b) * q + (c - b) * self.x + (a + d) * self.y;
        (u * u + v * v) / (2. * q)
    }

    pub fn energy(self, g: Gradient, mu: f64, lambda: f64) -> f64 {
        if self == Self::VIRGIN {
            return g.strain_energy(mu, lambda);
        }
        let z = g.j.ln() + self.p;
        0.25 * (mu * (self.distortion2(g.f) + 2. * (z.exp_m1() - z)) + lambda * z * z)
    }

    // The extra Piola stress relative to the original sheet is
    // μ F(B−I) + [μ J (exp(p)−1) + λ p] F⁻ᵀ.
    pub fn stress(self, g: Gradient, mu: f64, lambda: f64) -> ([f64; 4], f64) {
        if self == Self::VIRGIN {
            return (g.f, 0.);
        }
        let [a, b, c, d] = g.f;
        let q = self.q();
        let (u, v, w) = (q + self.x, self.y, q - self.x);
        (
            [a * u + b * v, a * v + b * w, c * u + d * v, c * v + d * w],
            mu * g.j * self.p.exp_m1() + lambda * self.p,
        )
    }

    fn observe(self, cell: [usize; 2], g: Gradient) -> DeformationElement {
        let [a, b, c, d] = g.f;
        let j = (-self.p).exp();
        let q = self.q();
        DeformationElement {
            cell,
            gradient: [[a, b], [c, d]],
            area_ratio: g.j,
            rest_metric: [
                [j * (q - self.x), -j * self.y],
                [-j * self.y, j * (q + self.x)],
            ],
            rest_area_ratio: j,
            shear: ((a - d).powi(2) + (b + c).powi(2)).sqrt() / g.j.sqrt(),
            rest_shear: (2. * (self.x * self.x + self.y * self.y) / (q + 1.)).sqrt(),
            elastic_shear: (self.distortion2(g.f) / g.j).sqrt(),
        }
    }

    // Return the loss of cold strain energy per triangle at fixed F.
    // Follow the determinant-one geodesic from B towards J (FᵀF)⁻¹.
    // The hyperbolic distance l satisfies 2 sinh(l/2) = shear. Reducing
    // excess shear exponentially fixes the interpolation coefficients.
    fn shear_step(&mut self, g: Gradient, mu: f64, onset: f64, fraction: f64) -> f64 {
        let s = (self.distortion2(g.f) / g.j).sqrt();
        self.move_shear(g.f, g.j, mu, s, onset, fraction)
    }

    // With hardening, minimize tr[(FᵀF + κ I) B] at det B = 1.
    // The deviatoric numerators of B* are unchanged. Only the
    // normalization and the distance to the new minimum differ.
    fn recover_shear(&mut self, g: Gradient, mu: f64, onset: f64, step: f64, k: f64) -> f64 {
        let tr = g.f.iter().map(|a| a * a).sum::<f64>();
        let j = (g.j * g.j + k * (tr + k)).sqrt();
        let (x, y) = Self::target(g.f, j);
        let q = self.q() * (1. + x * x + y * y).sqrt();
        let dot = 1. + x * self.x + y * self.y;
        // 2(q q* − 1 − x x* − y y*), rationalized near equilibrium.
        let s2 = if dot > 0. {
            2. * ((self.x - x).powi(2) + (self.y - y).powi(2) + (self.x * y - self.y * x).powi(2))
                / (q + dot)
        } else {
            2. * (q - dot)
        };
        self.move_shear(g.f, j, mu, s2.sqrt(), onset, step)
    }

    fn target([a, b, c, d]: [f64; 4], j: f64) -> (f64, f64) {
        (
            ((d - a) * (d + a) + (b - c) * (b + c)) / (2. * j),
            -(a * b + c * d) / j,
        )
    }

    fn move_shear(
        &mut self,
        f: [f64; 4],
        j: f64,
        mu: f64,
        s: f64,
        onset: f64,
        fraction: f64,
    ) -> f64 {
        if s <= onset || fraction == 0. {
            return 0.;
        }
        let drop = (s - onset) * fraction;
        let next = s - drop;
        let keep = (next / s) * ((4. + next * next) / (4. + s * s)).sqrt();
        // sinh(l−l')/sinh(l), factored to avoid subtracting near equals.
        let move_to = (drop / s) * (1. + next / s) * (1. + 0.25 * (s * s + next * next))
            / ((1. + 0.25 * s * s) * (1. + 0.5 * next * next + keep * (1. + 0.5 * s * s)));
        let (x, y) = Self::target(f, j);
        self.x = keep * self.x + move_to * x;
        self.y = keep * self.y + move_to * y;
        0.25 * mu * j * drop * (s + next)
    }

    // H = μ/4 [κs (tr B − 2) + (1 + λ/μ) κp p²] per triangle.
    fn hardening(self, mu: f64, ratio: f64, law: Annealing) -> f64 {
        let shear2 = 2. * (self.x * self.x + self.y * self.y) / (1. + self.q());
        0.25 * mu * (law.shear_memory * shear2 + (1. + ratio) * law.area_memory * self.p * self.p)
    }

    // A projected descent of the combined volume energy at fixed J.
    // Use the compression threshold only on loading. The chosen curvature
    // bounds the second derivative throughout the move, including release.
    fn recover_area(
        &mut self,
        j: f64,
        mu: f64,
        ratio: f64,
        law: Compaction,
        fraction: f64,
        memory: f64,
    ) -> f64 {
        let z = j.ln() + self.p;
        let k = memory * (1. + ratio);
        let slope = z.exp_m1() + ratio * z + k * self.p;
        let resistance = -(-law.yield_compression).exp_m1() + ratio * law.yield_compression;
        let drive = if slope > 0. {
            -slope
        } else {
            (-slope - resistance).max(0.)
        };
        let curvature = z.exp().max(1.) + ratio + k;
        let next = (self.p + fraction * (drive / curvature)).clamp(0., law.limit);
        let dp = next - self.p;
        if dp == 0. {
            return 0.;
        }
        self.p = next;
        // expm1(dp) − dp loses accuracy for small dp.
        let remainder = if dp.abs() < 1e-4 {
            dp * dp * (0.5 + dp * (1. / 6. + dp * (1. / 24. + dp / 120.)))
        } else {
            dp.exp_m1() - dp
        };
        0.5 * mu * (-slope * dp - z.exp() * remainder - 0.5 * (ratio + k) * dp * dp)
    }

    fn compact(&mut self, j: f64, mu: f64, ratio: f64, law: Compaction, fraction: f64) -> f64 {
        let log = j.ln();
        let target = (-log - law.yield_compression).min(law.limit);
        if target <= self.p {
            return 0.;
        }
        let old = self.p;
        self.p = (old + (target - old) * fraction).min(target);
        let dp = self.p - old;
        let z = log + self.p;
        let volume = z.exp() * ((-dp).exp_m1() + dp) - z.exp_m1() * dp;
        0.25 * mu * (2. * volume + ratio * dp * (dp - 2. * z))
    }
}

#[derive(Clone, Debug)]
pub(super) struct Plasticity {
    law: Viscoplasticity,
    ratio: f64,
    recovery: Option<Recovery>,
    shear_fraction: f64,
    area_fraction: f64,
    pub state: Vec<RestShape>,
    pub scratch: Vec<RestShape>,
}

impl<const N: usize> ElasticSheet<N> {
    /// Allow the relaxed shape to evolve. Configure once at tick zero,
    /// after assigning heat capacities. This relaxes the in-plane elastic
    /// shear. Parallel viscous stresses still act on the instantaneous
    /// strain rate, and the transverse optical stiffness is unchanged.
    /// The mesh keeps its connectivity, so large distortion remains
    /// limited by the time step and positive area of every triangle.
    /// Without this option the original
    /// elastic law is unchanged and no shape history is allocated.
    ///
    /// ```
    /// use aether_optics::{Dissipation, ElasticSheet, Material, Viscoplasticity};
    /// let mut s = ElasticSheet::<1>::uniform(7, 5, Material::REFERENCE, 0.08)?
    ///     .with_dissipation(Dissipation::viscous(0.2))?
    ///     .with_viscoplasticity(Viscoplasticity::maxwell(2.))?;
    /// s.pluck([3.,2.], [0.3])?;
    /// for _ in 0..60 { s.advance()?; }
    /// assert!(s.deformation_elements().any(|e| e.rest_shear > 0.));
    /// assert!(s.balance().generated.plastic_shear > 0.);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_viscoplasticity(mut self, law: Viscoplasticity) -> Result<Self, &'static str> {
        let th = self
            .thermal
            .as_mut()
            .ok_or("assign heat capacity before enabling plastic flow")?;
        if self.tick != 0 || th.plasticity.is_some() {
            return Err("configure plasticity once at tick zero");
        }
        let half_step = |time: f64| {
            let value = -(-0.5 * self.dt / time).exp_m1();
            if time > 0. && time.is_finite() && value > 0. {
                Ok(value)
            } else {
                Err("expected a finite, positive, resolvable flow time")
            }
        };
        let shear_fraction = half_step(law.shear_time)?;
        if !(law.yield_strain >= 0. && law.yield_strain.is_finite()) {
            return Err("expected finite nonnegative shear yield strain");
        }
        let mut area_fraction = 0.;
        if let Some(c) = law.compaction {
            if !(c.yield_compression >= 0.
                && c.yield_compression.is_finite()
                && c.limit > 0.
                && c.limit.exp().is_finite())
            {
                return Err(
                    "expected a nonnegative yield compression and positive bounded compaction",
                );
            }
            area_fraction = half_step(c.time)?;
        }
        th.plasticity = Some(Plasticity {
            law,
            ratio: self.lambda_ratio,
            recovery: None,
            shear_fraction,
            area_fraction,
            state: filled(self.mesh.len(), RestShape::VIRGIN)?,
            scratch: filled(self.mesh.len(), RestShape::VIRGIN)?,
        });
        Ok(self)
    }

    /// Same material triangles and order as [Self::flow_elements].
    /// The ordinary elastic sheet always has the identity rest metric.
    pub fn deformation_elements(&self) -> impl ExactSizeIterator<Item = DeformationElement> + '_ {
        let shapes = self.thermal.as_ref().and_then(|t| t.plasticity.as_ref());
        self.mesh.iter().enumerate().map(move |(i, &tri)| {
            let w = self.width - 1;
            let shape = shapes.map_or(RestShape::VIRGIN, |p| p.state[i]);
            shape.observe(
                [i / 2 % w, i / 2 / w],
                tri.gradient(&self.state).expect("validated triangle"),
            )
        })
    }
}

#[derive(Clone, Debug)]
struct Recovery {
    law: Annealing,
    // Freeze the starting temperature for every triangle. Heat released
    // at a shared node cannot change a later triangle's rate in this pass.
    rise: Vec<f64>,
    shear_step: f64,
    area_step: f64,
}

impl Plasticity {
    pub(super) fn anneal(
        &mut self,
        law: Annealing,
        half: f64,
        mesh: &[Triangle],
    ) -> Result<(), &'static str> {
        if self.recovery.is_some() {
            return Err("configure annealing only once");
        }
        if law.area_memory > 0. && self.law.compaction.is_none() {
            return Err("area memory requires compaction");
        }
        let shear_step = half / self.law.shear_time;
        let area_step = self.law.compaction.map_or(0., |c| half / c.time);
        let stiffness = law.shear_memory.max(law.area_memory * (1. + self.ratio));
        if ![
            law.shear_memory,
            law.area_memory,
            law.activation,
            shear_step,
            area_step,
        ]
        .iter()
        .all(|&x| x.is_finite() && x >= 0.)
            || !(stiffness * stiffness).is_finite()
            || mesh
                .iter()
                .any(|t| !(t.material.shear_modulus() * stiffness).is_finite())
        {
            return Err("expected finite nonnegative annealing parameters");
        }
        self.recovery = Some(Recovery {
            rise: filled(if law.activation > 0. { mesh.len() } else { 0 }, 0.)?,
            law,
            shear_step,
            area_step,
        });
        Ok(())
    }

    pub fn hardening(&self, i: usize, mu: f64) -> f64 {
        self.recovery
            .as_ref()
            .map_or(0., |r| self.scratch[i].hardening(mu, self.ratio, r.law))
    }

    pub fn begin(&mut self) {
        self.scratch.copy_from_slice(&self.state);
    }

    pub fn flow<const REVERSE: bool, const N: usize>(
        &mut self,
        mesh: &[Triangle],
        nodes: &[Node<N>],
        energy: &mut [f64],
        capacity: &[f64],
        mut feedback: Option<&mut Coupling>,
        heat: &mut Heat,
    ) -> Result<(), &'static str> {
        if let Some(r) = &mut self.recovery {
            for (rise, &tri) in r.rise.iter_mut().zip(mesh) {
                *rise = mean_rise(tri, energy, capacity);
            }
        }
        for k in 0..mesh.len() {
            let i = if REVERSE { mesh.len() - 1 - k } else { k };
            let tri = mesh[i];
            let g = tri
                .gradient(nodes)
                .ok_or("invalid geometry during plastic flow")?;
            let mu = tri.material.shear_modulus();
            let rest = &mut self.scratch[i];
            let mut fs = self.shear_fraction;
            let mut fp = self.area_fraction;
            let mut memory = Annealing::default();
            if let Some(r) = &self.recovery {
                memory = r.law;
                if memory.activation > 0. {
                    let rise = r.rise[i];
                    fs = fraction(r.shear_step, memory.activation, rise)?;
                    fp = fraction(r.area_step, memory.activation, rise)?;
                }
            }
            let shear = if memory.shear_memory > 0. {
                rest.recover_shear(g, mu, self.law.yield_strain, fs, memory.shear_memory)
            } else {
                rest.shear_step(g, mu, self.law.yield_strain, fs)
            };
            let p_before = rest.p;
            let bulk = self.law.compaction.map_or(0., |law| {
                if memory.area_memory > 0. {
                    rest.recover_area(g.j, mu, self.ratio, law, fp, memory.area_memory)
                } else {
                    rest.compact(g.j, mu, self.ratio, law, fp)
                }
            });
            let loss = shear + bulk;
            if loss == 0. {
                continue;
            }
            if !(loss.is_finite() && shear >= 0. && bulk >= 0. && rest.q().is_finite()) {
                return Err("unrepresentable plastic work");
            }
            let scale = release::<REVERSE>(tri, loss, energy, capacity, feedback.as_deref_mut())?;
            heat.plastic_shear += scale * shear;
            if rest.p < p_before {
                heat.decompaction += scale * bulk;
            } else {
                heat.compaction += scale * bulk;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Material;
    use std::f64::consts::TAU;

    fn gradient([a, b, c, d]: [f64; 4]) -> Gradient {
        Triangle {
            nodes: [0, 1, 2],
            sign: 1.,
            material: Material::REFERENCE,
        }
        .geometry([[0., 0.], [a - 1., c], [b, d - 1.]])
        .unwrap()
    }

    fn close(lhs: f64, rhs: f64, tol: f64) {
        assert!((lhs - rhs).abs() <= tol, "{lhs} vs {rhs} (tol {tol})");
    }

    #[test]
    fn hardening_and_elastic_energy_pay_for_recovery_at_fixed_geometry() {
        let law = Annealing {
            shear_memory: 0.17,
            area_memory: 0.04,
            activation: 6.,
        };
        let c = Compaction {
            time: 1.,
            yield_compression: 0.0001,
            limit: 0.22,
        };
        let mut rest = RestShape::VIRGIN;
        let (mu, ratio) = (1.2, 0.65);
        for n in 0..180 {
            let phi = n as f64;
            let (sn, cs) = (1.31 * phi).sin_cos();
            let (a, b, c1, d) = (1. + 0.21 * phi.sin(), 0.4 * phi.cos(), -0.13, 0.87);
            let g = gradient([a, b, c1, d]);
            let rotated = gradient([
                cs * a - sn * c1,
                cs * b - sn * d,
                sn * a + cs * c1,
                sn * b + cs * d,
            ]);
            let energy = |r: RestShape| r.energy(g, mu, mu * ratio) + r.hardening(mu, ratio, law);
            let before = energy(rest);
            let mut twin = rest;
            let f = [0.01, 0.3, 1.][n % 3];
            let shear = rest.recover_shear(g, mu, 0.001, f, law.shear_memory);
            let area = rest.recover_area(g.j, mu, ratio, c, f, law.area_memory);
            let heat = twin.recover_shear(rotated, mu, 0.001, f, law.shear_memory)
                + twin.recover_area(rotated.j, mu, ratio, c, f, law.area_memory);
            assert!(shear >= 0. && area >= 0. && (0.0..=c.limit).contains(&rest.p));
            close(energy(rest) + shear + area, before, 2e-15);
            close(heat, shear + area, 2e-15);
            close(rest.x, twin.x, 2e-15);
            close(rest.y, twin.y, 2e-15);
            close(rest.p, twin.p, 2e-15);
        }
    }

    #[test]
    fn memory_pulls_a_compatible_stress_free_shape_back_but_yield_can_arrest_it() {
        let gamma = 0.25;
        let mut r = RestShape {
            x: 0.5 * gamma * gamma,
            y: -gamma,
            p: 0.,
        };
        let initial = r;
        let g = gradient([1., gamma, 0., 1.]);
        assert_eq!(r.energy(g, 1., 1.), 0.);
        // Without hardening the old compatible reference is an equilibrium.
        assert_eq!(r.shear_step(g, 1., 0., 1.), 0.);
        assert_eq!(r.recover_shear(g, 1., 0.1, 1., 0.05), 0.);
        assert_eq!(r, initial);
        assert!(r.recover_shear(g, 1., 0., 1., 0.05) > 0.);
        assert!(r.energy(g, 1., 1.) > 0.);
        let j = (1. + 0.05 * (2. + gamma * gamma + 0.05)).sqrt();
        close(r.y, -gamma / j, 2e-16);
        let c = Compaction {
            time: 1.,
            yield_compression: 0.01,
            limit: 0.1,
        };
        let mut p = RestShape {
            p: 0.08,
            ..RestShape::VIRGIN
        };
        let j = (-p.p).exp();
        assert!(p.recover_area(j, 1., 1., c, 1., 0.1) > 0.);
        close(p.p, 0.08 / 1.1, 2e-16);
        assert!(p.recover_area(1.2, 1., 1., c, 1., 0.1) > 0.);
        assert_eq!(p.p, 0.);
        assert_eq!(p.recover_area(0.995, 1., 1., c, 1., 0.1), 0.);
        assert_eq!(p.p, 0.);
    }

    #[test]
    fn held_shear_relaxes_only_the_excess_even_after_noncoaxial_loading() {
        let mut rest = RestShape::VIRGIN;
        for f in [
            [1., 0.37, 0., 1.],
            [0.83, 0.02, -0.26, 0.91],
            [1.23, 0.4, 0.27, 1.15],
            [1., 0., 0., 1.],
        ] {
            let g = gradient(f);
            let initial = rest.observe([0, 0], g).elastic_shear;
            let onset = 0.025;
            let mut heat = 0.;
            let start = rest.energy(g, 1.2, 0.75);
            for step in 1..=50 {
                heat += rest.shear_step(g, 1.2, onset, -(-0.1_f64).exp_m1());
                let read = rest.observe([0, 0], g);
                let expected =
                    initial - (initial - onset).max(0.) * (1. - (-0.1 * step as f64).exp());
                close(read.elastic_shear, expected, 2e-14);
                close(rest.energy(g, 1.2, 0.75) + heat, start, 2e-14);
                let [[a, b], [c, d]] = read.rest_metric;
                close(a * d - b * c, 1., 2e-15);
            }
        }
    }

    #[test]
    fn compatible_shapes_can_be_distinguished_at_exactly_zero_stored_energy(
    ) -> Result<(), &'static str> {
        use crate::{Dissipation, LightDrag, LightProbes};

        // Manufactured equilibrium, independent of the optical writing experiment.
        // Shift one row by 1/4. The two adjacent strips have opposite simple
        // shears, both with J = 1. B = (FᵀF)⁻¹ makes P = 0 on each triangle.
        // The binary fractions make the force cancellation exact in f64.
        let mut flat = ElasticSheet::<1>::uniform(6, 5, Material::REFERENCE, 0.08)?
            .with_dissipation(Dissipation::viscous(0.1))?
            .with_viscoplasticity(Viscoplasticity::maxwell(1.))?
            .with_two_stage_integrator()?;
        let mut bent = flat.clone();
        for node in &mut bent.state[12..18] {
            node.q.x = 0.25;
        }
        let mut unrelaxed = bent.clone();
        let history = bent.thermal.as_mut().unwrap().plasticity.as_mut().unwrap();
        for (shape, tri) in history.state.iter_mut().zip(bent.mesh.iter()) {
            let shear = tri.gradient(&bent.state).unwrap().f[1];
            shape.x = 0.5 * shear * shear;
            shape.y = -shear;
        }
        unrelaxed.advance()?;
        assert!(unrelaxed.balance().kinetic > 0.);
        // Neither the emitter nor the receiver was moved.
        let probe = |s: &ElasticSheet<1>| {
            LightProbes::launch(
                s,
                [LightDrag::FULL],
                0.5,
                |p| if p == [1, 1] { 1. } else { 0. },
            )
        };
        let mut left = probe(&flat)?;
        let mut right = probe(&bent)?;
        let mut difference = 0_f64;
        for _ in 0..100 {
            left.advance(&mut flat)?;
            right.advance(&mut bent)?;
            let a = left.at(&flat, [4., 3.]).unwrap().rate[0];
            let b = right.at(&bent, [4., 3.]).unwrap().rate[0];
            difference = difference.max((a - b).abs());
            for sheet in [&flat, &bent] {
                assert_eq!(sheet.balance().energy(), 0.);
                assert_eq!(sheet.signal_speed_bound(), 0.);
                assert_eq!(sheet.balance().generated, Heat::default());
            }
        }
        assert_eq!(bent.node_position(1, 2), Some([1.25, 2.]));
        assert!(bent
            .deformation_elements()
            .all(|e| e.area_ratio == 1. && e.elastic_shear == 0.));
        assert_eq!(
            bent.deformation_elements()
                .filter(|e| e.rest_shear == 0.25)
                .count(),
            20
        );
        println!("stationary sheet, maximum receiver difference {difference}");
        assert!(difference > 1e-3);
        Ok(())
    }

    #[test]
    fn a_held_stress_produces_creep_only_above_yield() {
        // Homogeneous simple shear. Restore the prescribed Piola stress
        // after each relaxation step by solving (F B)_xy = target.
        let target = 1e-5;
        let n = 8000;
        let fraction = -(-8_f64 / n as f64).exp_m1();
        for threshold in [0., 0.5, 2.] {
            let mut rest = RestShape::VIRGIN;
            let mut strain = target;
            for _ in 0..n {
                let g = gradient([1., strain, 0., 1.]);
                let (fb, _) = rest.stress(g, 1., 1.);
                close(fb[1], target, 1e-14);
                rest.shear_step(g, 1., target * threshold, fraction);
                strain = (target - rest.y) / (rest.q() - rest.x);
            }
            let expected = 1. + 8. * (1. - threshold).max(0.);
            println!("yield/stress={threshold} total/initial={}", strain / target);
            close(strain / target, expected, 0.0041);
            if threshold > 1. {
                assert_eq!(rest, RestShape::VIRGIN);
            }
        }
    }

    #[test]
    fn fast_and_slow_oscillations_recover_the_maxwell_moduli() {
        // γ(t)=ε sin(ωt), τ=G=1. Impose strain on a single triangle,
        // sample shear stress after one symmetric step, discard transients.
        for w in [0.1, 1., 10.] {
            let mut rest = RestShape::VIRGIN;
            let n = 4096;
            let dt = TAU / (w * n as f64);
            let half = -(-0.5 * dt).exp_m1();
            let mut last = gradient([1., 0., 0., 1.]);
            let (mut storage, mut loss) = (0., 0.);
            let eps = 1e-5;
            let cycles = 2 + (30. * w / TAU).ceil() as usize;
            for k in 1..=cycles * n {
                let (s, c) = (w * dt * k as f64).sin_cos();
                let now = gradient([1., eps * s, 0., 1.]);
                rest.shear_step(last, 1., 0., half);
                rest.shear_step(now, 1., 0., half);
                if k > (cycles - 1) * n {
                    let (fb, extra) = rest.stress(now, 1., 1.);
                    let stress = fb[1] + (-1. + extra) * now.inv_t[1];
                    storage += 2. * s * stress / (eps * n as f64);
                    loss += 2. * c * stress / (eps * n as f64);
                }
                last = now;
            }
            close(storage, w * w / (1. + w * w), 3e-6);
            close(loss, w / (1. + w * w), 3e-6);
            println!("ωτ={w}, G'={storage}, G''={loss}");
        }
    }

    #[test]
    fn rotations_leave_relaxation_and_heat_unchanged() {
        let mut rest = RestShape::VIRGIN;
        let mut turned = rest;
        for m in 0..40 {
            let t = m as f64;
            let (a, b, c, d) = (1. + 0.17 * t.sin(), 0.42 * t.cos(), -0.11, 1.4);
            let (s, r) = (1.37 * t).sin_cos();
            let f = gradient([a, b, c, d]);
            let h = gradient([r * a - s * c, r * b - s * d, s * a + r * c, s * b + r * d]);
            close(
                rest.shear_step(f, 0.8, 0.05, 0.4),
                turned.shear_step(h, 0.8, 0.05, 0.4),
                1e-14,
            );
            close(rest.x, turned.x, 1e-14);
            close(rest.y, turned.y, 1e-14);
            close(rest.energy(f, 0.8, 1.), turned.energy(h, 0.8, 1.), 1e-14);
        }
        let mut virgin = RestShape::VIRGIN;
        for f in [[0., -1., 1., 0.], [0., 2., -2., 0.], [0.8, 0., 0., 0.8]] {
            assert_eq!(virgin.shear_step(gradient(f), 1., 0., 0.9), 0.);
        }
        assert_eq!(virgin, RestShape::VIRGIN);
    }

    #[test]
    fn compaction_releases_only_available_energy_and_stops_at_the_cap() {
        let law = Compaction {
            time: 1.,
            yield_compression: 0.01,
            limit: 0.12,
        };
        let mut rest = RestShape::VIRGIN;
        for (z, expected) in [
            (0.2, 0.),
            (-0.009, 0.),
            (-0.05, 0.04),
            (-0.5, 0.12),
            (0.3, 0.12),
        ] {
            let g = gradient([(z * 0.5_f64).exp(), 0., 0., (z * 0.5).exp()]);
            let start = rest.energy(g, 1.2, 0.6);
            let heat = rest.compact(g.j, 1.2, 0.5, law, 1.);
            assert!(heat >= 0.);
            close(rest.p, expected, 5e-16);
            close(heat + rest.energy(g, 1.2, 0.6), start, 2e-15);
            assert_eq!(rest.shear_step(g, 1.2, 0., 1.), 0.);
        }
    }
}
