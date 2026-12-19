//! A nonconserved structural phase of the diagonal junctions.
//!
//! The load, temperature and neighbours tilt a quartic potential. There is
//! no switching rule. At fixed deformation the heat paid by a reaction is
//! the negative change of internal energy, including all incident edges.

use super::{
    bonds::diagonals, dissipation::cell_order, filled, Balance, ElasticSheet, Heat, Triangle,
};

/// Phase field of an existing [super::BondExchange] network. For disorder
/// `p` in `[0, 1]`, only (1−p) of the oriented junctions transmit force.
/// The triangular elastic backbone remains in both phases.
///
/// At absolute temperature T the local free energy is
/// `A p²(1−p)² − B p(1−p)/2 + S (T*−T) p + (1−p) P`, with P the
/// oriented springs' work at full occupancy. Each pair of face neighbours
/// adds `K (p−q)²/2`. All energies are per reference cell or edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseTransition {
    /// Quartic coefficient A > 0. At B = 0 the untilted barrier is A/16.
    pub quartic: f64,
    /// Favourable mixing B ≥ 0. At B = A the two minima merge at zero tilt.
    pub mixing: f64,
    /// Excess entropy S > 0 per fully disordered cell.
    pub entropy: f64,
    /// Zero-tilt temperature T* at zero load. S(T*−1) ≥ B/2 keeps
    /// the ordered reference a minimum at the bath temperature.
    pub reference_temperature: f64,
    /// Interfacial stiffness K ≥ 0 in reference coordinates.
    pub interface: f64,
    /// Mobility in inverse energy × inverse time, strictly positive.
    pub mobility: f64,
}

/// Local phase and the orientations underneath it. The force-bearing
/// fractions, including loss of order, are in [super::BondCell::bound].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseCell {
    pub cell: [usize; 2],
    /// Nonconserved disorder p. Initially zero, one removes both diagonals.
    pub disorder: f64,
    /// Fractions that would carry load if the cell recovered full order.
    pub oriented: [f64; 2],
}

#[derive(Clone, Debug)]
pub(super) struct PhaseField {
    law: PhaseTransition,
    width: usize,
    step: f64,
    order: Vec<usize>,
    pub state: Vec<f64>,
    pub scratch: Vec<f64>,
}

impl<const N: usize> ElasticSheet<N> {
    /// Give the junctions a thermal phase. Attach once at tick zero after
    /// [Self::with_bond_exchange]. A zero bond rate locks orientation only.
    ///
    /// ```
    /// use aether_optics::{BondExchange, Dissipation, ElasticSheet, Material, PhaseTransition};
    /// let mut s = ElasticSheet::<1>::uniform(3, 3, Material::REFERENCE, 0.08)?
    ///     .with_dissipation(Dissipation::default())?
    ///     .with_bond_exchange(BondExchange {
    ///         mechanical: 0.1, optical: 0.8, cohesion: 0.0003, rate: 0., activation: 0.,
    ///     })?
    ///     .with_phase_transition(PhaseTransition {
    ///         quartic: 0.0003, mixing: 0., entropy: 0.0025,
    ///         reference_temperature: 1.08, interface: 0.00015, mobility: 400.,
    ///     })?;
    /// s.deposit_heat(|_, node| 0.15 * node.capacity)?;
    /// s.advance()?;
    /// assert!(s.phase_cells().all(|p| p.disorder > 0.));
    /// assert!(s.balance().phase_entropy > 0.);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_phase_transition(mut self, law: PhaseTransition) -> Result<Self, &'static str> {
        let size = self.dimensions();
        let b = self
            .thermal
            .as_mut()
            .and_then(|t| t.bonds.as_mut())
            .ok_or("configure diagonal bonds before adding a phase")?;
        if self.tick != 0 || b.phase.is_some() {
            return Err("configure the phase once at tick zero");
        }
        let step = 0.5 * self.dt * law.mobility;
        let stiffness = 2. * law.quartic + law.mixing + 4. * law.interface;
        let physical = [
            law.quartic,
            law.entropy,
            step,
            law.reference_temperature * law.entropy,
        ]
        .into_iter()
        .all(|x| x.is_finite() && x > 0.)
            && law.interface >= 0.
            && law.mixing >= 0.
            && stiffness.is_finite();
        if !physical {
            return Err("invalid phase coefficients");
        }
        if law.reference_temperature < 1.
            || law.entropy * (law.reference_temperature - 1.) < 0.5 * law.mixing
        {
            return Err("phase is unstable at the reference temperature");
        }
        if step * stiffness > 1. {
            return Err("reduce Δt to resolve the phase reaction");
        }
        b.phase = Some(PhaseField {
            law,
            width: size[0] - 1,
            step,
            order: cell_order(size, |_| true)?,
            state: filled(b.state.len(), 0.)?,
            scratch: filled(b.state.len(), 0.)?,
        });
        Ok(self)
    }

    /// One reading per reference square, empty without a phase law.
    pub fn phase_cells(&self) -> impl ExactSizeIterator<Item = PhaseCell> + '_ {
        let width = self.width - 1;
        let (values, links) = self
            .thermal
            .as_ref()
            .and_then(|t| t.bonds.as_ref())
            .and_then(|b| {
                b.phase
                    .as_ref()
                    .map(|p| (p.state.as_slice(), b.state.as_slice()))
            })
            .unwrap_or_default();
        values
            .iter()
            .zip(links)
            .enumerate()
            .map(move |(i, (&disorder, &oriented))| PhaseCell {
                cell: [i % width, i / width],
                disorder,
                oriented,
            })
    }
}

// Neumann boundary. The same differences enter the stored work once
// per unordered edge and the derivative at both of its ends.
impl PhaseField {
    pub fn store(&self, b: &mut Balance) {
        let law = self.law;
        for (i, &p) in self.scratch.iter().enumerate() {
            let mut edge = 0.;
            if !i.is_multiple_of(self.width) {
                edge += (p - self.scratch[i - 1]).powi(2);
            }
            if i >= self.width {
                edge += (p - self.scratch[i - self.width]).powi(2);
            }
            let mixed = p * (1. - p);
            let w = law.quartic * mixed * mixed - 0.5 * law.mixing * mixed
                + law.entropy * (law.reference_temperature - 1.) * p
                + 0.5 * law.interface * edge;
            b.strain += w;
            b.phase_storage += w;
            b.phase_entropy += law.entropy * p;
        }
    }

    fn neighbours(&self, i: usize) -> (f64, f64) {
        let w = self.width;
        let mut sum = 0.;
        let mut degree = 0.;
        let mut add = |j: usize| {
            sum += self.scratch[i] - self.scratch[j];
            degree += 1.;
        };
        if !i.is_multiple_of(w) {
            add(i - 1);
        }
        if i % w + 1 < w {
            add(i + 1);
        }
        if i >= w {
            add(i - w);
        }
        if i + w < self.scratch.len() {
            add(i + w);
        }
        (self.law.interface * sum, self.law.interface * degree)
    }

    pub fn relax<const REVERSE: bool>(
        &mut self,
        mesh: &[Triangle],
        energy: &mut [f64],
        capacity: &[f64],
        heat: &mut Heat,
        load: impl Fn(usize, [[usize; 2]; 2]) -> Result<f64, &'static str>,
    ) -> Result<(), &'static str> {
        // Four colours. In one group no two cells share an edge or a
        // temperature. Reverse the order on the other side of the drift.
        for k in 0..self.order.len() {
            let i = self.order[if REVERSE { self.order.len() - 1 - k } else { k }];
            let edges = diagonals(&mesh[2 * i..2 * i + 2]);
            let [[a, b], [c, d]] = edges;
            let vertices = [a, b, c, d];
            let temperatures = vertices.map(|v| 1. + energy[v] / capacity[v]);
            let (gradient, curvature) = self.neighbours(i);
            let site = Site {
                law: self.law,
                old: self.scratch[i],
                load: load(i, edges)?,
                gradient,
                curvature,
                temperatures,
                capacity: vertices.map(|v| capacity[v]),
            };
            let (next, q, lost) = site.move_phase(self.step)?;
            self.scratch[i] = next;
            for v in vertices {
                energy[v] += 0.25 * q;
            }
            heat.phase += lost;
            heat.latent += lost - q;
        }
        Ok(())
    }
}

struct Site {
    law: PhaseTransition,
    old: f64,
    load: f64,
    gradient: f64,
    curvature: f64,
    temperatures: [f64; 4],
    capacity: [f64; 4],
}

impl Site {
    // Exact secant of the quartic in x=p−1/2, regular even at d=0.
    // P and the four neighbouring phases are fixed in this subflow.
    fn internal_slope(&self, d: f64) -> f64 {
        let x = self.old - 0.5;
        let y = x + d;
        let law = self.law;
        (x + y) * (law.quartic * (x * x + y * y) + 0.5 * (law.mixing - law.quartic))
            + self.gradient
            + 0.5 * self.curvature * d
            + law.entropy * law.reference_temperature
            - self.load
    }

    // Each node receives a quarter of q. The derivative of their
    // combined entropy with respect to q is the mean inverse temperature.
    fn temperature(&self, q: f64) -> Option<f64> {
        let mut inv = 0.;
        for i in 0..4 {
            let t = self.temperatures[i] + 0.25 * q / self.capacity[i];
            if !(t > 0. && t.is_finite()) {
                return None;
            }
            inv += 0.25 / t;
        }
        (inv.is_finite() && inv > 0.).then(|| 1. / inv)
    }

    fn drive(&self, d: f64, temperature: f64) -> f64 {
        let x = self.old + d - 0.5;
        self.load + self.law.entropy * (temperature - self.law.reference_temperature)
            - x * (4. * self.law.quartic * x * x + self.law.mixing - self.law.quartic)
            - self.gradient
            - self.curvature * d
    }

    // Projected midpoint step. Backtrack if a very small heat capacity
    // cannot supply the latent heat or if the full entropy would drop.
    fn move_phase(&self, mut step: f64) -> Result<(f64, f64, f64), &'static str> {
        let t = self
            .temperature(0.)
            .ok_or("invalid temperature during phase change")?;
        let drive = self.drive(0., t);
        if !drive.is_finite() {
            return Err("non-finite phase driving force");
        }
        let stationary = (self.old, 0., 0.);
        if (drive <= 0. && self.old == 0.) || (drive >= 0. && self.old == 1.) || drive == 0. {
            return Ok(stationary);
        }
        for _ in 0..64 {
            let half = (self.old + 0.5 * step * drive).clamp(0., 1.) - self.old;
            let mid_heat = -half * self.internal_slope(half);
            let Some(mid_t) = self.temperature(mid_heat) else {
                step *= 0.5;
                continue;
            };
            let mid_drive = self.drive(half, mid_t);
            let next = (self.old + step * mid_drive).clamp(0., 1.);
            let d = next - self.old;
            if d == 0. && self.old + step * drive == self.old {
                return Ok(stationary);
            }
            let q = -d * self.internal_slope(d);
            if d.signum() == drive.signum()
                && d != 0.
                && q.is_finite()
                && self.temperature(q).is_some()
            {
                let mut ds = 0.;
                for i in 0..4 {
                    ds += self.capacity[i]
                        * (0.25 * q / self.capacity[i] / self.temperatures[i]).ln_1p();
                }
                // Dissipative work at the finite-step entropy temperature.
                // Reversible uptake can be larger than the dissipation.
                let effective_t = if ds == 0. { t } else { q / ds };
                let loss = effective_t * (ds + self.law.entropy * d);
                if loss >= 0. && loss.is_finite() && effective_t > 0. {
                    return Ok((next, q, loss));
                }
            }
            step *= 0.5;
        }
        Err("unresolved latent heat, reduce the phase step")
    }
}
