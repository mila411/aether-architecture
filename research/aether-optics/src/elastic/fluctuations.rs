//! Finite local heat stores coupled to resolved in-plane velocities.
//! Each scalar stress row uses a Gaussian proposal and a Metropolis
//! correction at fixed geometry and total energy. See the derivation,
//! scope and diagnostics in docs/notes/THERMAL_FLUCTUATIONS.md.

use super::{Dissipation, ElasticSheet, Heat, Node, Thermal, ThermalFeedback, Triangle};

/// Random in-plane stresses for a mesoscopic sheet. The default is off.
/// The seed selects a reproducible simulation stream, never key material.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThermalFluctuations {
    /// Effective energy per absolute temperature in simulation units.
    /// For a large heat store a mass-normalized mode has variance k T.
    pub boltzmann: f64,
    pub seed: u64,
}

/// Cumulative statistics for the finite-reservoir stress exchanges.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FluctuationExchange {
    /// Gross heat returned to mechanical motion. Already included in
    /// kinetic and thermal energies. Never add this to stored energy.
    pub to_motion: f64,
    /// One proposal per active in-plane viscosity row per half-step.
    pub proposals: u64,
    /// All rejected proposals, including `exhausted`.
    pub rejected: u64,
    /// Proposals that would leave a vertex without positive temperature.
    pub exhausted: u64,
}

impl<const N: usize> ElasticSheet<N> {
    /// Couple in-plane shear and bulk viscosity to local heat. Heat
    /// conduction, optical damping and the external bath remain passive.
    /// A dark optical field stays dark. Zero strength preserves the
    /// deterministic integrator. Configure after [Self::with_dissipation].
    ///
    /// ```
    /// use aether_optics::{Dissipation, ElasticSheet, Material, ThermalFluctuations};
    /// let mut s = ElasticSheet::<1>::uniform(5, 5, Material::REFERENCE, 0.04)?
    ///     .with_dissipation(Dissipation::viscous(0.16))?
    ///     .with_thermal_fluctuations(ThermalFluctuations { boltzmann: 1e-5, seed: 42 })?;
    /// s.advance()?;
    /// let b = s.balance();
    /// assert!(b.kinetic > 0. && b.thermal < 0.);
    /// assert_eq!(b.optical, 0.);
    /// assert!(b.fluctuations.to_motion > 0.);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_thermal_fluctuations(
        mut self,
        config: ThermalFluctuations,
    ) -> Result<Self, &'static str> {
        let dimensions = self.dimensions();
        let k = config.boltzmann;
        if !k.is_finite() || k < 0. {
            return Err("expected finite nonnegative fluctuation strength");
        }
        let th = self
            .thermal
            .as_mut()
            .ok_or("assign heat capacity and dissipation first")?;
        if th.fluctuations.is_some() {
            return Err("fluctuating stresses already assigned");
        }
        if k == 0.
            || !th
                .cells
                .iter()
                .any(|p| p.shear_viscosity > 0. || p.bulk_viscosity > 0.)
        {
            return Ok(self);
        }
        if th
            .capacity
            .iter()
            .any(|c| !(c / k).is_finite() || c / k == 0.)
        {
            return Err("unrepresentable heat capacity in fluctuation units");
        }
        // Reserve a fixed position in the stream for every row on
        // this mesh. Switching off distant viscosity must not change
        // the next local draw before any physical influence arrives.
        if th.order.len() != th.cells.len() {
            th.order = super::dissipation::cell_order(dimensions, |_| true)?;
        }
        let stream = Stream {
            state: config.seed,
            stats: FluctuationExchange::default(),
        };
        th.fluctuations = Some(Fluctuations {
            k,
            current: stream,
            trial: stream,
        });
        Ok(self)
    }
}

// Work on a copy for both sweeps. An aborted Verlet step consumes
// neither random numbers nor counters, including after a late failure.
#[derive(Clone, Debug)]
pub(super) struct Fluctuations {
    k: f64,
    current: Stream,
    trial: Stream,
}

impl Fluctuations {
    pub(super) fn begin(&mut self) {
        self.trial = self.current;
    }
    pub(super) fn commit(&mut self) {
        self.current = self.trial;
    }
    pub(super) fn exchange(&self) -> FluctuationExchange {
        self.current.stats
    }
}

#[derive(Clone, Copy, Debug)]
struct Stream {
    state: u64,
    stats: FluctuationExchange,
}

impl Stream {
    const STEP: u64 = 0x9e3779b97f4a7c15;

    fn skip_rows(&mut self, count: u64) {
        self.state = self.state.wrapping_add(Self::STEP.wrapping_mul(3 * count));
    }

    // SplitMix64, mapped to the midpoints of 2^52 bins in (0,1).
    fn uniform(&mut self) -> f64 {
        self.state = self.state.wrapping_add(Self::STEP);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        ((z >> 12) as f64 + 0.5) * f64::EPSILON
    }

    fn normal(&mut self) -> f64 {
        (-2. * self.uniform().ln()).sqrt() * (std::f64::consts::TAU * self.uniform()).cos()
    }
}

// Frozen-coefficient Ornstein–Uhlenbeck proposal in the coordinate
// z = bᵀv / sqrt(bᵀ M⁻¹ b). Its share of the kinetic energy is z²/2.
#[derive(Debug, Clone, Copy)]
struct Proposal {
    loss: f64,
    sigma: f64,
}

#[derive(Debug, Clone, Copy)]
struct Contact {
    capacity: [f64; 3],
    k: f64,
    // Half-step times area, cold viscosity and bᵀ M⁻¹ b.
    damping: f64,
    law: Option<ThermalFeedback>,
}

impl Contact {
    fn proposal(self, q: [f64; 3]) -> Result<Proposal, &'static str> {
        let rise: [f64; 3] = std::array::from_fn(|i| q[i] / self.capacity[i]);
        // Equal shares of work give dS/dQ = mean(1/T). The viscosity
        // law itself is evaluated at the element's arithmetic mean.
        let inverse = rise.map(|x| (1. + x).recip());
        let t = 3. / (inverse[0] + inverse[1] + inverse[2]);
        let factor = match self.law {
            Some(law) => law.viscosity_factor((rise[0] + rise[1] + rise[2]) / 3.)?,
            None => 1.,
        };
        let loss = -(-self.damping * factor).exp_m1();
        let sigma = (self.k * t * loss * (2. - loss)).sqrt();
        if !(sigma > 0. && sigma.is_finite()) {
            return Err("unrepresentable fluctuating stress variance");
        }
        Ok(Proposal { loss, sigma })
    }

    // Return (Δz, ΔK) and update the three local heat stores only
    // on acceptance. Draw three uniforms even on energy rejection.
    fn exchange(
        self,
        z: f64,
        q: &mut [f64; 3],
        stream: &mut Stream,
    ) -> Result<(f64, f64), &'static str> {
        let forward = self.proposal(*q)?;
        let xi = stream.normal();
        let draw = stream.uniform();
        let stats = &mut stream.stats;
        stats.proposals = stats
            .proposals
            .checked_add(1)
            .ok_or("stress counter exhausted")?;
        let dz = forward.sigma * xi - forward.loss * z;
        let next = z + dz;
        let work = 0.5 * dz * (z + next);
        if !work.is_finite() {
            return Err("unrepresentable fluctuating stress work");
        }
        let share = -work / 3.;
        let candidate = q.map(|x| x + share);
        if (0..3).any(|i| candidate[i] / self.capacity[i] <= -1.) {
            stats.exhausted += 1;
            stats.rejected += 1;
            return Ok((0., 0.));
        }
        // The reverse proposal must use the post-transfer viscosity
        // AND temperature. A symmetric proposal ratio would bias the law.
        let reverse = self.proposal(candidate)?;
        let back = (reverse.loss * next - dz) / reverse.sigma;
        let mut log_ratio = (forward.sigma / reverse.sigma).ln() + 0.5 * (xi * xi - back * back);
        for (i, c) in self.capacity.into_iter().enumerate() {
            log_ratio += (c / self.k) * (share / (c + q[i])).ln_1p();
        }
        if log_ratio.is_nan() {
            return Err("indeterminate stress acceptance ratio");
        }
        if log_ratio < 0. && draw.ln() >= log_ratio {
            stats.rejected += 1;
            return Ok((0., 0.));
        }
        if work > 0. {
            stats.to_motion += work;
            if !stats.to_motion.is_finite() {
                return Err("unrepresentable work returned to motion");
            }
        }
        *q = candidate;
        Ok((dz, work))
    }
}

impl<const N: usize> Thermal<N> {
    pub(super) fn stress<const REVERSE: bool>(
        &mut self,
        tri: Triangle,
        nodes: &mut [Node<N>],
        mass: &[f64],
        p: Dissipation,
        dt: f64,
        heat: &mut Heat,
    ) -> Result<(), &'static str> {
        let random = self
            .fluctuations
            .as_mut()
            .ok_or("missing stochastic stress")?;
        if p.shear_viscosity == 0. && p.bulk_viscosity == 0. {
            random.trial.skip_rows(3);
            return Ok(());
        }
        let g = tri
            .gradient(nodes)
            .ok_or("invalid geometry during stress exchange")?;
        let inverse = tri.nodes.map(|i| mass[i].recip());
        let capacity = tri.nodes.map(|i| self.capacity[i]);
        let mut q = tri.nodes.map(|i| self.scratch[i]);
        let law = self
            .feedback
            .as_ref()
            .map(|c| c.law)
            .filter(|law| law.viscosity_slope != 0.);
        for i in 0..3 {
            let k = if REVERSE { 2 - i } else { i };
            let eta = if k < 2 {
                p.shear_viscosity
            } else {
                p.bulk_viscosity
            };
            if eta == 0. {
                random.trial.skip_rows(1);
                continue;
            }
            let row = g.stress_row(k, tri.nodes, inverse);
            let contact = Contact {
                capacity,
                k: random.k,
                damping: 0.5 * g.j * dt * eta * row.norm,
                law,
            };
            let scale = row.norm.sqrt().recip();
            let (dz, work) =
                contact.exchange(row.rate(nodes) * scale, &mut q, &mut random.trial)?;
            row.apply(nodes, scale, dz);
            if work < 0. {
                if k < 2 {
                    heat.shear -= work;
                } else {
                    heat.bulk -= work;
                }
            }
        }
        for (i, value) in tri.nodes.into_iter().zip(q) {
            self.scratch[i] = value;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Material;

    fn stream() -> Stream {
        Stream {
            state: 42,
            stats: FluctuationExchange::default(),
        }
    }

    #[test]
    fn frozen_stress_matches_the_harmonic_temperature_and_the_local_viscosity() {
        let contact = Contact {
            capacity: [1., 2., 3.],
            k: 0.008,
            damping: 0.31,
            law: Some(ThermalFeedback {
                viscosity_slope: 0.9,
                ..Default::default()
            }),
        };
        let p = contact.proposal([-0.5, 0., 3.]).unwrap();
        let a = (-0.31 * (0.9_f64 / 6.).exp()).exp();
        let expected = contact.k * (3. / 3.5) * (1. - a * a);
        assert!((1. - p.loss - a).abs() < 1e-15);
        assert!((p.sigma.powi(2) - expected).abs() < 1e-17);
    }

    // With equal stores the scalar conditional density is proportional
    // to (1 - z²/(2U))^(3C/k). This finite-capacity limit exercises
    // rejections and the reverse variance, well away from a Gaussian.
    #[test]
    fn a_single_stress_samples_the_finite_store_distribution() {
        let mut rng = stream();
        let c = 0.25;
        let k = 0.2;
        let contact = Contact {
            capacity: [c; 3],
            k,
            damping: 1.35,
            law: Some(ThermalFeedback {
                viscosity_slope: -1.2,
                ..Default::default()
            }),
        };
        let (mut z, mut heat) = (0., [0.; 3]);
        let (mut mean, mut second, mut fourth) = (0., 0., 0.);
        let count = 40_000;
        for i in 0..count + 256 {
            let (dz, _) = contact.exchange(z, &mut heat, &mut rng).unwrap();
            z += dz;
            assert!((0.5 * z * z + heat.iter().sum::<f64>()).abs() < 1e-12);
            assert!(heat[0] > -c);
            if i >= 256 {
                mean += z;
                second += z * z;
                fourth += z.powi(4);
            }
        }
        let n = count as f64;
        let width2 = 6. * c;
        let d = 6. * c / k + 3.;
        let variance = width2 / d;
        let m4 = 3. * width2 * width2 / (d * (d + 2.));
        eprintln!("single stress: mean={:.6}, second={:.6} vs {:.6}, fourth={:.6} vs {:.6}, rejected={}, exhausted={}",
            mean/n,second/n,variance,fourth/n,m4,rng.stats.rejected,rng.stats.exhausted);
        assert!((mean / n).abs() < 0.012);
        assert!((second / n / variance - 1.).abs() < 0.04);
        assert!((fourth / n / m4 - 1.).abs() < 0.07);
        assert!(rng.stats.rejected > rng.stats.exhausted && rng.stats.exhausted > 0);
    }

    // In the large-reservoir limit, the lag-one regression of an
    // equilibrium fluctuation equals the deterministic decay factor.
    // Temperature affects both the variance and the relaxation time.
    #[test]
    fn large_reservoirs_recover_the_temperature_dependent_decay_of_correlations() {
        let c = 1000.;
        let k = 0.01;
        let damping = 0.36;
        let law = ThermalFeedback {
            viscosity_slope: 1.,
            ..Default::default()
        };
        let contact = Contact {
            capacity: [c; 3],
            k,
            damping,
            law: Some(law),
        };
        for t in [0.75_f64, 1.5] {
            let mut q = [c * (t - 1.); 3];
            let mut rng = stream();
            let mut z = 0.;
            let (mut square, mut lag) = (0., 0.);
            let count = 32768;
            for i in 0..count + 256 {
                let old = z;
                z += contact.exchange(z, &mut q, &mut rng).unwrap().0;
                if i >= 256 {
                    square += old * old;
                    lag += old * z;
                }
            }
            let variance = square / count as f64;
            let correlation = lag / square;
            let expected = (-damping * (t - 1.).exp()).exp();
            eprintln!(
                "T={t} variance={variance:.7} vs {:.7}, lag={correlation:.6} vs {expected:.6}",
                k * t
            );
            assert!((variance / (k * t) - 1.).abs() < 0.05);
            assert!((correlation - expected).abs() < 0.02);
        }
    }

    #[test]
    fn a_late_step_failure_does_not_consume_random_draws_or_work() {
        let mut s = ElasticSheet::<1>::uniform(3, 3, Material::REFERENCE, 0.05)
            .unwrap()
            .with_dissipation(Dissipation::viscous(0.3))
            .unwrap()
            .with_thermal_fluctuations(ThermalFluctuations {
                seed: 88,
                boltzmann: 0.001,
            })
            .unwrap();
        s.advance().unwrap();
        let mut control = s.clone();
        let count = s.balance().fluctuations.proposals;
        let set_count = |s: &mut ElasticSheet<1>, n| {
            s.thermal
                .as_mut()
                .unwrap()
                .fluctuations
                .as_mut()
                .unwrap()
                .current
                .stats
                .proposals = n;
        };
        set_count(&mut s, u64::MAX - count + 1);
        let before = s.balance();
        assert_eq!(s.advance(), Err("stress counter exhausted"));
        assert_eq!(s.tick(), 1);
        assert_eq!(s.balance(), before);
        set_count(&mut s, count);
        s.advance().unwrap();
        control.advance().unwrap();
        assert_eq!(s.balance(), control.balance());
        assert_eq!(s.at([1., 1.]), control.at([1., 1.]));
    }
}
