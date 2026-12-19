//! A foreign mass bonded to a patch of the sheet. Its heat capacity is
//! separate. It follows all components of the local motion without slip.
//! There is no logic about receivers, service health or traffic here.

use super::{ElasticSheet, Heat, LightProbes, Node, ThermalNode};

/// Totals for a deformable inclusion, distributed over a material footprint.
/// A single, well-mixed thermal reservoir contacts each point of that patch.
/// The sheet underneath remains present. Zero mass is useful as a control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmbeddedBody {
    /// Additional inertia in both the plane and the transverse modes.
    pub mass: f64,
    /// Heat capacity of the body alone, strictly positive.
    pub capacity: f64,
    /// Transverse friction coefficient (mass / time), not a decay rate.
    pub absorption: f64,
    /// Thermal conductance to the sheet (energy / temperature / time).
    pub conductance: f64,
}

/// Snapshot of the attached material alone. Also a receipt for an extraction.
/// Cumulative counters are diagnostics. Only the kinetic and sensible
/// terms in [Self::energy] leave with the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyState<const N: usize> {
    pub body: EmbeddedBody,
    /// Laboratory position of the marked material point.
    pub position: [f64; 2],
    /// Mean lab position over the footprint, weighted by its mass profile.
    pub center: [f64; 2],
    pub momentum: [f64; 2],
    pub angular_momentum: f64,
    pub transverse_momentum: [f64; N],
    /// In-plane kinetic energy, including nonuniform motion.
    pub kinetic: f64,
    /// Transverse kinetic energy. No elastic springs belong to the body.
    pub optical: f64,
    pub thermal: ThermalNode,
    /// All modes, since attachment.
    pub absorbed: f64,
    /// Heat supplied explicitly by [ElasticSheet::heat_body].
    pub supplied: f64,
    /// Net heat conducted into the host, negative for net cooling of the host.
    pub released: f64,
    /// Work absorbed in each mode during the last completed tick.
    /// Read-only. Polling does not consume it.
    pub last_absorbed: [f64; N],
}

impl<const N: usize> BodyState<N> {
    pub fn energy(&self) -> f64 {
        self.kinetic + self.optical + self.thermal.energy
    }

    /// Thermal entropy relative to the bath at T₀ = 1.
    pub fn entropy_change(&self) -> f64 {
        self.body.capacity * self.thermal.temperature_rise().ln_1p()
    }
}

#[derive(Clone, Copy, Debug)]
struct Contact {
    index: usize,
    weight: f64,
    host_mass: f64,
    host_rate: f64,
    rate: f64,
    fraction: f64,
}

#[derive(Clone, Copy, Debug)]
struct Reservoir<const N: usize> {
    energy: f64,
    supplied: f64,
    released: f64,
    absorbed: f64,
    last: [f64; N],
}

impl<const N: usize> Reservoir<N> {
    const COLD: Self = Self {
        energy: 0.,
        supplied: 0.,
        released: 0.,
        absorbed: 0.,
        last: [0.; N],
    };

    fn validate(self, capacity: f64) -> Result<(), &'static str> {
        let rise = self.energy / capacity;
        if rise > -1.
            && [
                rise,
                self.energy,
                self.supplied,
                self.released,
                self.absorbed,
            ]
            .into_iter()
            .all(f64::is_finite)
        {
            Ok(())
        } else {
            Err("invalid body energy or temperature")
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Attachment<const N: usize> {
    anchor: [usize; 2],
    law: EmbeddedBody,
    contacts: Vec<Contact>,
    state: Reservoir<N>,
    trial: Reservoir<N>,
}

impl<const N: usize> ElasticSheet<N> {
    /// Bond a mass and absorber to an initially stationary sheet, after
    /// [Self::with_dissipation]. The anchor identifies it on this sheet.
    /// Weights must be finite, nonnegative, nonzero at the anchor and
    /// disjoint from other bodies. They are normalized once, at attachment.
    ///
    /// ```
    /// use aether_optics::{Dissipation, ElasticSheet, EmbeddedBody, Material};
    /// let body = EmbeddedBody { mass: 2., capacity: 0.2, absorption: 1., conductance: 0.1 };
    /// let mut sheet = ElasticSheet::<1>::uniform(5, 5, Material::REFERENCE, 0.08)?
    ///     .with_dissipation(Dissipation::default())?
    ///     .with_body([2, 2], body, |p| if p == [2, 2] { 1. } else { 0. })?;
    /// sheet.impulse([2., 2.], [0., 0.], [0.2])?;
    /// sheet.advance()?;
    /// let before = sheet.balance().energy();
    /// let removed = sheet.remove_body([2, 2])?;
    /// assert!(removed.absorbed > 0.);
    /// assert!((sheet.balance().energy() + removed.energy() - before).abs() < 1e-12);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_body(
        mut self,
        anchor: [usize; 2],
        body: EmbeddedBody,
        mut profile: impl FnMut([usize; 2]) -> f64,
    ) -> Result<Self, &'static str> {
        if self.tick != 0
            || !(body.capacity > 0. && body.capacity.recip().is_finite())
            || ![body.mass, body.absorption, body.capacity, body.conductance]
                .into_iter()
                .all(|x| x >= 0. && x.is_finite())
        {
            return Err(
                "expected finite body coefficients and positive heat capacity at tick zero",
            );
        }
        let th = self
            .thermal
            .as_mut()
            .ok_or("configure thermal properties before attaching a body")?;
        let mut contacts = Vec::new();
        let mut sum = 0.;
        let mut marked = false;
        for (i, &m) in self.mass.iter().enumerate() {
            let p = [i % self.width, i / self.width];
            let w = profile(p);
            if w == 0. {
                continue;
            }
            if !(w > 0. && w.is_finite()) || th.bodies.iter().any(|b| b.contact(i).is_some()) {
                return Err("invalid or overlapping body footprint");
            }
            let v = self.state[i].v;
            if v.x != 0. || v.y != 0. || v.u.iter().any(|&r| r != 0.) {
                return Err("attach before setting the initial velocities");
            }
            sum += w;
            marked |= p == anchor;
            contacts
                .try_reserve(1)
                .map_err(|_| "body allocation failed")?;
            contacts.push(Contact {
                index: i,
                weight: w,
                host_mass: m,
                host_rate: th.absorption[i],
                rate: 0.,
                fraction: 0.,
            });
        }
        if !marked || !sum.is_finite() {
            return Err("expected the anchor inside a finite body footprint");
        }
        for c in &mut contacts {
            c.weight /= sum;
            let total = c.host_mass + c.weight * body.mass;
            let friction = c.weight * body.absorption;
            let both = c.host_mass * c.host_rate + friction;
            c.rate = both / total;
            if !(c.weight > 0. && total.is_finite() && c.rate.is_finite())
                || (body.mass > 0. && total == c.host_mass)
                || (body.absorption > 0. && friction == 0.)
                || (both > 0. && c.rate == 0.)
            {
                return Err("unrepresentable body loading");
            }
            c.fraction = if both == 0. { 0. } else { friction / both };
            self.mass[c.index] = total;
            // Combined loss is split exactly by the two frictions in
            // Attachment::absorb. Exclude this point from the other loop.
            th.absorption[c.index] = 0.;
        }
        th.bodies
            .try_reserve(1)
            .map_err(|_| "body allocation failed")?;
        th.bodies.push(Attachment {
            anchor,
            law: body,
            contacts,
            state: Reservoir::COLD,
            trial: Reservoir::COLD,
        });
        Ok(self)
    }

    /// Current state by material anchor. This is independent of observers.
    pub fn body(&self, anchor: [usize; 2]) -> Option<BodyState<N>> {
        let b = self
            .thermal
            .as_ref()?
            .bodies
            .iter()
            .find(|b| b.anchor == anchor)?;
        let mut state = BodyState {
            body: b.law,
            position: self.node_position(anchor[0], anchor[1])?,
            center: [0.; 2],
            momentum: [0.; 2],
            angular_momentum: 0.,
            transverse_momentum: [0.; N],
            kinetic: 0.,
            optical: 0.,
            thermal: b.thermal(),
            absorbed: b.state.absorbed,
            supplied: b.state.supplied,
            released: b.state.released,
            last_absorbed: b.state.last,
        };
        for c in &b.contacts {
            let m = b.law.mass * c.weight;
            let v = self.state[c.index].v;
            let [x, y] = self.position(c.index);
            state.center[0] += c.weight * x;
            state.center[1] += c.weight * y;
            state.momentum[0] += m * v.x;
            state.momentum[1] += m * v.y;
            state.angular_momentum += m * (x * v.y - y * v.x);
            state.kinetic += 0.5 * m * (v.x * v.x + v.y * v.y);
            for (p, r) in state.transverse_momentum.iter_mut().zip(v.u) {
                *p += m * r;
                state.optical += 0.5 * m * r * r;
            }
        }
        Some(state)
    }

    /// Supply external heat to the body without heating the host directly,
    /// advancing time, or creating light. Independent of optical absorption.
    pub fn heat_body(&mut self, anchor: [usize; 2], work: f64) -> Result<(), &'static str> {
        if !(work >= 0. && work.is_finite()) {
            return Err("expected finite nonnegative heat input");
        }
        let b = self
            .thermal
            .as_mut()
            .and_then(|th| th.bodies.iter_mut().find(|b| b.anchor == anchor))
            .ok_or("no body at this anchor")?;
        let mut next = b.state;
        next.energy += work;
        next.supplied += work;
        next.validate(b.law.capacity)?;
        b.state = next;
        Ok(())
    }

    /// Extract just this body, keeping every sheet position, rate, stress
    /// and temperature continuous. No impulse or flash is applied. Include
    /// the returned energy in open-system budgets alongside
    /// [super::Balance::accounted_energy]. The clock does not advance.
    pub fn remove_body(&mut self, anchor: [usize; 2]) -> Result<BodyState<N>, &'static str> {
        let receipt = self.body(anchor).ok_or("no body at this anchor")?;
        let th = self.thermal.as_mut().expect("attached body");
        let index = th
            .bodies
            .iter()
            .position(|b| b.anchor == anchor)
            .expect("attached body");
        for c in th.bodies.remove(index).contacts {
            // Restore stored values, even for masses many orders apart.
            self.mass[c.index] = c.host_mass;
            th.absorption[c.index] = c.host_rate;
        }
        Ok(receipt)
    }
}

impl<const N: usize> Attachment<N> {
    fn contact(&self, index: usize) -> Option<&Contact> {
        let j = self
            .contacts
            .binary_search_by_key(&index, |c| c.index)
            .ok()?;
        Some(&self.contacts[j])
    }

    pub(super) fn rate(&self, index: usize) -> Option<f64> {
        self.contact(index).map(|c| c.rate)
    }

    pub(super) fn thermal(&self) -> ThermalNode {
        ThermalNode {
            energy: self.state.energy,
            capacity: self.law.capacity,
        }
    }

    pub(super) fn mass(&self) -> f64 {
        self.law.mass
    }

    // Copy inertia and optical loss onto a cold specimen. Recompute
    // loading against *its* host density, never copy a hot reservoir.
    pub(super) fn freeze(&self, grid: ElasticSheet<1>) -> Result<ElasticSheet<1>, &'static str> {
        let width = grid.width;
        grid.with_body(self.anchor, self.law, |[x, y]| {
            self.contact(y * width + x).map_or(0., |c| c.weight)
        })
    }

    pub(super) fn exchange<const REVERSE: bool>(
        &mut self,
        energy: &mut [f64],
        capacity: &[f64],
        dt: f64,
    ) -> Result<(), &'static str> {
        if !REVERSE {
            self.trial = self.state;
            self.trial.last = [0.; N];
        }
        if self.law.conductance > 0. {
            for k in 0..self.contacts.len() {
                let c = self.contacts[if REVERSE {
                    self.contacts.len() - 1 - k
                } else {
                    k
                }];
                let i = c.index;
                let transfer = super::dissipation::heat_flux(
                    self.trial.energy,
                    self.law.capacity,
                    energy[i],
                    capacity[i],
                    c.weight * self.law.conductance * dt,
                );
                self.trial.energy -= transfer;
                self.trial.released += transfer;
                energy[i] += transfer;
            }
        }
        self.trial.validate(self.law.capacity)
    }

    // With total mass m and friction d, velocity decays at d/m.
    // Integrate the kinetic loss per mode, splitting it between the two
    // heat reservoirs in the *simultaneous* ratio of their frictions.
    pub(super) fn absorb<const M: usize>(
        &mut self,
        nodes: &mut [Node<N>],
        mass: &[f64],
        energy: &mut [f64],
        dt: f64,
        heat: &mut Heat,
        mut probes: Option<&mut LightProbes<M>>,
    ) -> Result<(), &'static str> {
        for c in &self.contacts {
            if c.rate == 0. {
                continue;
            }
            let i = c.index;
            let f = -(-c.rate * dt).exp_m1();
            if let Some(light) = probes.as_deref_mut() {
                light.absorb(i, f);
            }
            for (r, last) in nodes[i].v.u.iter_mut().zip(&mut self.trial.last) {
                let loss = 0.5 * mass[i] * *r * *r * f * (2. - f);
                *r -= *r * f;
                let absorbed = c.fraction * loss;
                let host = loss - absorbed;
                *last += absorbed;
                self.trial.absorbed += absorbed;
                self.trial.energy += absorbed;
                heat.body_absorption += absorbed;
                heat.absorption += host;
                energy[i] += host;
            }
        }
        self.trial.validate(self.law.capacity)
    }

    pub(super) fn commit(&mut self) {
        self.state = self.trial;
    }
}
