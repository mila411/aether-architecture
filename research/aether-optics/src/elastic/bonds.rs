//! A second network of material springs, superposed on the continuous
//! triangular backbone. Each cell has one conserved population of links.
//! Links can occupy either diagonal, or neither while unbound.

use super::phase::PhaseField;
use super::{annealing::fraction, filled, Balance, ElasticSheet, Heat, Node, Triangle};
use std::f64::consts::SQRT_2;

/// Energy and kinetics of a cell's reversible junctions. The two spring
/// constants are per unit bound population, independent of temperature.
/// Links are massless and do not exchange matter between cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondExchange {
    /// In-plane central spring, rest length √2 in material units.
    pub mechanical: f64,
    /// Spring acting on differences of transverse displacement.
    pub optical: f64,
    /// Positive energy scale opposing departure from equal, intact links.
    pub cohesion: f64,
    /// Inverse recovery time at T₀ = 1. Zero locks the orientations.
    /// An optional phase can still change the load-bearing fraction.
    pub rate: f64,
    /// Dimensionless activation energy as in [super::Annealing].
    pub activation: f64,
}

/// Two load-bearing populations in one square. The positive-slope
/// diagonal runs from (x,y) to (x+1,y+1), the other from (x,y+1) to
/// (x+1,y). A zero population removes the spring on that diagonal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondCell {
    pub cell: [usize; 2],
    /// Fractions in order of positive and negative slope.
    pub bound: [f64; 2],
    /// Extra optical stiffness in reference coordinates. For affine
    /// displacement with gradient g the diagonal energy is gᵀ K g / 2.
    /// The triangular background is separate.
    pub optical_tensor: [[f64; 2]; 2],
}

impl BondCell {
    /// Fraction carrying no load, including any disordered phase.
    pub fn unbound(self) -> f64 {
        1. - (self.bound[0] + self.bound[1])
    }
}

#[derive(Clone, Debug)]
pub(super) struct Bonds {
    pub law: BondExchange,
    pub phase: Option<PhaseField>,
    step: f64,
    loss: Vec<f64>,
    pub state: Vec<[f64; 2]>,
    pub scratch: Vec<[f64; 2]>,
}

pub(super) fn diagonals(pair: &[Triangle]) -> [[usize; 2]; 2] {
    let [i, j, k] = pair[0].nodes;
    [[i, pair[1].nodes[0]], [k, j]]
}

impl<const N: usize> ElasticSheet<N> {
    /// Add reversible diagonal links at tick zero on an unstrained sheet.
    /// Initially both orientations carry half the links. The original
    /// triangles, masses and heat capacities are preserved.
    ///
    /// ```
    /// use aether_optics::{BondExchange, Dissipation, ElasticSheet, Material};
    /// let mut s = ElasticSheet::<1>::uniform(7, 5, Material::REFERENCE, 0.08)?
    ///     .with_dissipation(Dissipation::viscous(0.12))?
    ///     .with_bond_exchange(BondExchange {
    ///         mechanical: 0.1, optical: 0.5, cohesion: 0.001, rate: 0.02, activation: 5.,
    ///     })?;
    /// s.pluck([3., 2.], [0.2])?;
    /// s.advance()?;
    /// assert!(s.bond_cells().any(|b| b.unbound() > 0.));
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_bond_exchange(mut self, law: BondExchange) -> Result<Self, &'static str> {
        let th = self
            .thermal
            .as_mut()
            .ok_or("assign heat capacity before adding bonds")?;
        if th.bonds.is_some()
            || self.tick != 0
            || self.potential.strain != 0.
            || self.potential.optical != 0.
        {
            return Err("configure bonds once at tick zero on an unstrained sheet");
        }
        let step = (0.5 * self.dt) * law.rate;
        if ![law.mechanical, law.optical, law.activation, law.rate, step]
            .iter()
            .all(|&x| x.is_finite() && x >= 0.)
            || law.mechanical.max(law.optical) == 0.
            || !(law.cohesion > 0. && law.cohesion.is_finite() && law.cohesion.recip().is_finite())
            || (law.rate > 0. && step == 0.)
        {
            return Err("invalid spring, cohesion or exchange rate");
        }
        // Check the combined reference stiffness, including the most
        // concentrated allowed population along a diagonal of length √2.
        for (i, &tri) in self.mesh.iter().enumerate() {
            let p = th.cells[i / 2];
            let extra = law.moduli();
            if let Some(c) = &th.feedback {
                let rise = super::feedback::mean_rise(tri, &th.energy, &th.capacity);
                c.response(tri, p, self.lambda_ratio, rise, extra)?;
            } else {
                let mu = tri.material.shear_modulus();
                let axial = mu * (2. + self.lambda_ratio) + extra[0];
                let light = mu + p.relaxation_modulus() + extra[1];
                if self.dt * (axial.max(light) / tri.material.density()).sqrt() > 0.25 {
                    return Err("reduce Δt to resolve the diagonal springs");
                }
            }
        }
        let n = self.mesh.len() / 2;
        th.bonds = Some(Bonds {
            law,
            phase: None,
            step,
            loss: filled(if step > 0. { n } else { 0 }, 0.)?,
            state: filled(n, [0.5; 2])?,
            scratch: filled(n, [0.5; 2])?,
        });
        Ok(self)
    }

    /// One reading per square in material order, empty without links.
    pub fn bond_cells(&self) -> impl ExactSizeIterator<Item = BondCell> + '_ {
        let w = self.width - 1;
        let b = self.thermal.as_ref().and_then(|t| t.bonds.as_ref());
        let (states, k) = b.map_or((&[][..], 0.), |b| (b.state.as_slice(), b.law.optical));
        let phase = b.and_then(|b| b.phase.as_ref());
        states.iter().enumerate().map(move |(i, &oriented)| {
            let bound = phase.map_or(oriented, |p| oriented.map(|m| m * (1. - p.state[i])));
            let sum = k * (bound[0] + bound[1]);
            let off = k * (bound[0] - bound[1]);
            BondCell {
                cell: [i % w, i / w],
                bound,
                optical_tensor: [[sum, off], [off, sum]],
            }
        })
    }
}

// Energy per unit population on one diagonal. The spring exerts only
// central in-plane forces, plus the transverse force on each mode.
struct Link {
    axis: [f64; 2],
    tension_over_length: f64,
    mechanical: f64,
    optical: f64,
}

impl BondExchange {
    pub(super) fn moduli(self) -> [f64; 2] {
        [2. * self.mechanical, 2. * self.optical]
    }

    fn link<const N: usize>(
        self,
        nodes: &[Node<N>],
        [i, j]: [usize; 2],
        d: usize,
    ) -> Result<Link, &'static str> {
        let (p, q) = (&nodes[i].q, &nodes[j].q);
        let x = 1. + (q.x - p.x);
        let y = (if d == 0 { 1. } else { -1. }) + (q.y - p.y);
        let mut tension_over_length = 0.;
        let mut mechanical = 0.;
        if self.mechanical > 0. {
            let length2 = x * x + y * y;
            let length = length2.sqrt();
            let stretch = (length2 - 2.) / (length + SQRT_2);
            tension_over_length = self.mechanical * stretch / length;
            mechanical = 0.5 * self.mechanical * stretch * stretch;
        }
        let mut optical = 0.;
        if self.optical > 0. {
            for m in 0..N {
                optical += 0.5 * self.optical * (q.u[m] - p.u[m]).powi(2);
            }
        }
        if !tension_over_length.is_finite() || !(mechanical + optical).is_finite() {
            return Err("collapsed or non-finite diagonal spring");
        }
        Ok(Link {
            axis: [x, y],
            tension_over_length,
            mechanical,
            optical,
        })
    }

    fn storage(self, [a, b]: [f64; 2]) -> f64 {
        0.5 * self.cohesion * ((a - 0.5).powi(2) + (b - 0.5).powi(2) + (1. - (a + b)).powi(2))
    }

    // Minimize the spring plus population energy, with a quadratic
    // penalty for moving away from the previous state. All three
    // populations share the same metric, including the free fraction.
    // In the interior this is the exact fixed-load exponential. On an
    // active face, solve for the remaining population analytically.
    fn transfer(self, old: [f64; 2], e: [f64; 2], f: f64) -> Result<([f64; 2], f64), &'static str> {
        let [a, b] = old;
        let [u, v] = e.map(|x| f * x / self.cohesion);
        if !(u + v).is_finite() {
            return Err("unrepresentable bond driving force");
        }
        let x = a + f * (0.5 - a) + (v - 2. * u) / 3.;
        let y = b + f * (0.5 - b) + (u - 2. * v) / 3.;
        let next = if x <= 0. {
            [0., ((1. - f) * (b + 0.5 * a) + 0.75 * f - 0.5 * v).max(0.)]
        } else if y <= 0. {
            [((1. - f) * (a + 0.5 * b) + 0.75 * f - 0.5 * u).max(0.), 0.]
        } else {
            [x, y]
        };
        let next = valid_population(next)?;
        let [da, db] = [next[0] - a, next[1] - b];
        let free = 1. - (a + b);
        let loss = -(da * e[0] + db * e[1])
            + self.cohesion
                * (da * (0.5 - a - 0.5 * da)
                    + db * (0.5 - b - 0.5 * db)
                    + (da + db) * (free - 0.5 * (da + db)));
        let roundoff = 32. * f64::EPSILON * (self.cohesion + e[0] + e[1]);
        if !loss.is_finite() || loss < -roundoff {
            return Err("bond exchange would create energy");
        }
        Ok((next, loss.max(0.)))
    }
}

pub(super) fn valid_population([a, b]: [f64; 2]) -> Result<[f64; 2], &'static str> {
    if !(a >= 0. && b >= 0. && a + b <= 1. + 4. * f64::EPSILON) {
        return Err("invalid bond populations");
    }
    if a + b > 1. {
        Ok(if a > b { [1. - b, b] } else { [a, 1. - a] })
    } else {
        Ok([a, b])
    }
}

impl Bonds {
    pub fn begin(&mut self) {
        self.scratch.copy_from_slice(&self.state);
        if let Some(p) = &mut self.phase {
            p.scratch.copy_from_slice(&p.state);
        }
    }

    pub fn commit(&mut self) {
        std::mem::swap(&mut self.state, &mut self.scratch);
        if let Some(p) = &mut self.phase {
            std::mem::swap(&mut p.state, &mut p.scratch);
        }
    }

    pub fn weight(&self, i: usize) -> f64 {
        self.phase.as_ref().map_or(1., |p| 1. - p.scratch[i])
    }

    pub fn react<const REVERSE: bool, const N: usize>(
        &mut self,
        mesh: &[Triangle],
        nodes: &[Node<N>],
        energy: &mut [f64],
        capacity: &[f64],
        heat: &mut Heat,
    ) -> Result<(), &'static str> {
        if !REVERSE {
            self.exchange(mesh, nodes, energy, capacity, heat)?;
        }
        if let Some(p) = &mut self.phase {
            let law = self.law;
            let oriented = &self.scratch;
            p.relax::<REVERSE>(mesh, energy, capacity, heat, |i, edges| {
                let mut load = 0.;
                for (d, edge) in edges.into_iter().enumerate() {
                    let link = law.link(nodes, edge, d)?;
                    load += oriented[i][d] * (link.mechanical + link.optical);
                }
                Ok(load)
            })?;
        }
        if REVERSE {
            self.exchange(mesh, nodes, energy, capacity, heat)?;
        }
        Ok(())
    }

    pub fn forces<const N: usize>(
        &self,
        mesh: &[Triangle],
        nodes: &mut [Node<N>],
        balance: &mut Balance,
    ) -> Result<(), &'static str> {
        if let Some(p) = &self.phase {
            p.store(balance);
        }
        for (idx, (pair, &oriented)) in mesh.chunks_exact(2).zip(&self.scratch).enumerate() {
            let chemical = self.law.storage(oriented);
            let m = oriented.map(|a| a * self.weight(idx));
            balance.bond_storage += chemical;
            balance.strain += chemical;
            for (d, [i, j]) in diagonals(pair).into_iter().enumerate() {
                let link = self.law.link(nodes, [i, j], d)?;
                let [fx, fy] = link.axis.map(|x| x * m[d] * link.tension_over_length);
                nodes[i].f.x += fx;
                nodes[j].f.x -= fx;
                nodes[i].f.y += fy;
                nodes[j].f.y -= fy;
                if self.law.optical > 0. {
                    for n in 0..N {
                        let force = self.law.optical * m[d] * (nodes[j].q.u[n] - nodes[i].q.u[n]);
                        nodes[i].f.u[n] += force;
                        nodes[j].f.u[n] -= force;
                    }
                }
                balance.strain += m[d] * link.mechanical;
                balance.optical += m[d] * link.optical;
            }
        }
        Ok(())
    }

    pub fn exchange<const N: usize>(
        &mut self,
        mesh: &[Triangle],
        nodes: &[Node<N>],
        energy: &mut [f64],
        capacity: &[f64],
        heat: &mut Heat,
    ) -> Result<(), &'static str> {
        if self.step == 0. {
            return Ok(());
        }
        let n = self.scratch.len();
        for i in 0..n {
            let edges = diagonals(&mesh[2 * i..2 * i + 2]);
            let mut e = [0.; 2];
            let mut rise = 0.;
            for (d, edge) in edges.into_iter().enumerate() {
                let spring = self.law.link(nodes, edge, d)?;
                e[d] = self.weight(i) * (spring.optical + spring.mechanical);
                for v in edge {
                    rise += 0.25 * (energy[v] / capacity[v]);
                }
            }
            let f = fraction(self.step, self.law.activation, rise)?;
            let (next, loss) = self.law.transfer(self.scratch[i], e, f)?;
            self.scratch[i] = next;
            self.loss[i] = loss;
        }
        // Finish all local reactions before depositing their heat. Reading
        // a neighbor's freshly released heat here would introduce a spurious
        // dependence on traversal order. Stiffness is independent of T.
        for (pair, &loss) in mesh.chunks_exact(2).zip(&self.loss) {
            for v in diagonals(pair).into_iter().flatten() {
                energy[v] += 0.25 * loss;
            }
            heat.rearrangement += loss;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAW: BondExchange = BondExchange {
        mechanical: 0.1,
        optical: 0.5,
        cohesion: 1.,
        rate: 0.2,
        activation: 4.,
    };

    fn potential(m: [f64; 2], e: [f64; 2]) -> f64 {
        LAW.storage(m) + m[0] * e[0] + m[1] * e[1]
    }

    #[test]
    fn exchange_conserves_the_population_and_pays_for_every_move() {
        for a in 0..=8 {
            for b in 0..=8 - a {
                let old = [a as f64 / 8., b as f64 / 8.];
                for e in [
                    [0., 0.],
                    [0.04, 0.16],
                    [1., 0.7],
                    [1.2, 1.8],
                    [9., 0.],
                    [3., 4.],
                    [1., 14.],
                ] {
                    for step in [0., 0.01, 0.4, 1.] {
                        let (m, loss) = LAW.transfer(old, e, step).unwrap();
                        assert!(m[0] >= 0. && m[1] >= 0. && m[0] + m[1] <= 1.);
                        assert!(loss >= 0.);
                        assert!((potential(old, e) - potential(m, e) - loss).abs() < 5e-15);
                        // Independently check the constrained minimizer: the
                        // directional derivative towards each vertex is ≥ 0.
                        let df = |i: usize| m[i] - old[i];
                        let free = 1. - m[0] - m[1];
                        let d = [0, 1].map(|i| {
                            step * (e[i] + m[i] - 0.5 - free)
                                + (1. - step) * (df(i) + df(0) + df(1))
                        });
                        for corner in [[0., 0.], [0., 1.], [1., 0.]] {
                            assert!(
                                d[0] * (corner[0] - m[0]) + d[1] * (corner[1] - m[1]) >= -1e-14
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_shared_hot_node_cannot_change_rates_in_the_same_pass() -> Result<(), &'static str> {
        let s = ElasticSheet::<1>::uniform(6, 4, crate::Material::REFERENCE, 0.08)?
            .with_dissipation(super::super::Dissipation::default())?
            .with_bond_exchange(LAW)?;
        let mut nodes = s.state.clone();
        for (i, node) in nodes.iter_mut().enumerate() {
            node.q.u[0] = 0.8 * (i as f64).cos();
        }
        let th = s.thermal.as_ref().unwrap();
        let mut left = th.bonds.clone().unwrap();
        let mut right = left.clone();
        let mut a = th.energy.clone();
        let mut b = a.clone();
        let reversed = s
            .mesh
            .chunks_exact(2)
            .rev()
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        left.exchange(&s.mesh, &nodes, &mut a, &th.capacity, &mut Heat::default())?;
        right.exchange(
            &reversed,
            &nodes,
            &mut b,
            &th.capacity,
            &mut Heat::default(),
        )?;
        assert!(a.iter().all(|v| *v > 0.));
        assert!(left.scratch.iter().eq(right.scratch.iter().rev()));
        assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-15));
        Ok(())
    }

    #[test]
    fn a_missing_diagonal_can_reappear_and_then_change_orientation() {
        let (first, _) = LAW.transfer([0.5; 2], [5., 0.], 0.5).unwrap();
        assert_eq!(first, [0., 0.75]);
        let (reversed, _) = LAW.transfer(first, [0., 5.], 1.).unwrap();
        assert_eq!(reversed, [0.75, 0.]);
        let (free, _) = LAW.transfer(reversed, [2., 2.], 1.).unwrap();
        assert_eq!(free, [0., 0.]);
        for rise in [-0.4, 0., 0.2, 0.6] {
            let mut m = free;
            let mut total = 0.;
            let f = fraction(0.005 * LAW.rate, LAW.activation, rise).unwrap();
            for _ in 0..200 {
                let (next, loss) = LAW.transfer(m, [0.; 2], f).unwrap();
                m = next;
                total += loss;
            }
            let ratio = (LAW.activation * (1. - 1. / (1. + rise))).exp();
            let exact = (-LAW.rate * ratio).exp();
            assert!((1. - m[0] - m[1] - exact).abs() < 2e-15);
            assert!((total + LAW.storage(m) - LAW.storage(free)).abs() < 2e-15);
        }
    }
}
