//! Exchange with an infinite reservoir at the initial temperature T₀ = 1.
//! The area and the perimeter are measured in the reference configuration.

use super::{filled, ElasticSheet};

/// Optional contact with a heat bath. Set all coefficients to zero
/// (the default) for an insulated sheet. Independent of internal conduction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeatBath {
    /// Linear heat conductance per unit reference area, both faces combined.
    pub surface: f64,
    /// Linear heat conductance per unit reference length of the outer rim.
    pub edge: f64,
    /// Net radiative power per reference area is radiation × (T⁴ − 1).
    pub radiation: f64,
}

/// Cumulative exchange with the environment, separate from dissipative work.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeatExchange {
    /// Heat released by material hotter than the bath.
    pub to_bath: f64,
    /// Heat received by material colder than the bath.
    pub from_bath: f64,
}

impl HeatExchange {
    /// Signed energy delivered to the bath.
    pub fn net(self) -> f64 {
        self.to_bath - self.from_bath
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Contact {
    // Half-step exponents, including inverse heat capacity.
    linear: f64,
    radiation: f64,
}

impl Contact {
    // Factor T⁴−1 as (T−1)(T+1)(T²+1). This retains precision near
    // equilibrium and remains nonnegative as a multiplier of T−1.
    fn exponent(self, t: f64) -> f64 {
        self.linear + self.radiation * (t + 1.) * (t * t + 1.)
    }

    fn exchange(self, energy: f64, capacity: f64) -> f64 {
        // Exact for linear cooling. With radiation use a positive
        // exponential midpoint step, including the incident bath flux.
        let exponent = if self.radiation == 0. {
            self.linear
        } else {
            let rise = energy / capacity;
            let mid = rise * (-0.5 * self.exponent(1. + rise)).exp();
            self.exponent(1. + mid)
        };
        energy * -(-exponent).exp_m1()
    }
}

#[derive(Clone, Debug)]
pub(super) struct Reservoir {
    contacts: Vec<Contact>,
    pub exchange: HeatExchange,
    trial: HeatExchange,
}

impl<const N: usize> ElasticSheet<N> {
    /// Instantaneous heat flow from a material node to the bath, in energy
    /// per unit time. Negative means heat enters the sheet. This excludes
    /// conduction between nodes and dissipation within the sheet.
    ///
    /// A thermally configured but insulated node returns zero. Returns
    /// `None` outside the sheet, without a thermal model or on overflow.
    /// Use [super::Balance::exchange] for the actual integrated transfer.
    pub fn bath_power(&self, x: usize, y: usize) -> Option<f64> {
        let th = self.thermal.as_ref()?;
        let [width, height] = self.dimensions();
        if x >= width || y >= height {
            return None;
        }
        let Some(bath) = &th.bath else {
            return Some(0.);
        };
        let i = y * width + x;
        let node = th.node(i);
        let contact = bath.contacts[i];
        // The stored exponent is the instantaneous rate times a half-step.
        let exponent = if contact.radiation == 0. {
            contact.linear
        } else {
            contact.exponent(1. + node.temperature_rise())
        };
        let power = node.energy * exponent / (0.5 * self.dt);
        power.is_finite().then_some(power)
    }

    /// Couple material nodes to a bath held at the reference temperature.
    /// Each node keeps its own temperature. The edge term removes heat
    /// only from boundary nodes. Attach after [Self::with_dissipation].
    ///
    /// ```
    /// use aether_optics::{Dissipation, ElasticSheet, HeatBath, Material};
    /// let mut sheet = ElasticSheet::<1>::uniform(4, 4, Material::REFERENCE, 0.05)?
    ///     .with_dissipation(Dissipation { absorption_rate: 1., ..Default::default() })?
    ///     .with_heat_bath(HeatBath { surface: 0.25, ..Default::default() })?;
    /// sheet.kick_profile(|_| [0.4])?;
    /// let initial = sheet.balance().energy();
    /// for _ in 0..80 { sheet.advance()?; }
    /// let b = sheet.balance();
    /// assert!(b.thermal > 0. && b.exchange.to_bath > 0.);
    /// assert!((b.accounted_energy() - initial).abs() < 1e-12);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn with_heat_bath(mut self, bath: HeatBath) -> Result<Self, &'static str> {
        if ![bath.surface, bath.edge, bath.radiation]
            .into_iter()
            .all(|x| x.is_finite() && x >= 0.)
        {
            return Err("expected finite nonnegative heat transfer coefficients");
        }
        let [width, height] = self.dimensions();
        let th = self
            .thermal
            .as_mut()
            .ok_or("assign heat capacity before attaching a bath")?;
        if th.bath.is_some() {
            return Err("heat bath already attached");
        }
        if bath == HeatBath::default() {
            return Ok(self);
        }
        // Each unit square consists of two half-area triangles. Apportion
        // each triangle among its three nodes, independently of density.
        let mut contacts = filled(th.capacity.len(), Contact::default())?;
        for tri in self.mesh.iter() {
            for i in tri.nodes {
                contacts[i].linear += 1. / 6.;
            }
        }
        for (i, contact) in contacts.iter_mut().enumerate() {
            let (x, y) = (i % width, i / width);
            // Two unit boundary segments meet at every rim node,
            // including a corner. Each contributes half its length.
            let rim = x == 0 || y == 0 || x + 1 == width || y + 1 == height;
            let area = contact.linear;
            let factor = 0.5 * self.dt / th.capacity[i];
            let edge = if rim { bath.edge } else { 0. };
            contact.linear = (bath.surface * area + edge) * factor;
            contact.radiation = bath.radiation * area * factor;
            if !contact.linear.is_finite() || !contact.radiation.is_finite() {
                return Err("unrepresentable heat bath coupling");
            }
        }
        th.bath = Some(Reservoir {
            contacts,
            exchange: HeatExchange::default(),
            trial: HeatExchange::default(),
        });
        Ok(self)
    }
}

impl Reservoir {
    // Bracket a full thermo-mechanical step. Discard tentative transfers
    // on retry, even if a later stress or geometry check failed.
    pub fn half_step<const REVERSE: bool>(
        &mut self,
        energy: &mut [f64],
        capacity: &[f64],
    ) -> Result<(), &'static str> {
        if !REVERSE {
            self.trial = HeatExchange::default();
        }
        for ((q, &c), &contact) in energy.iter_mut().zip(capacity).zip(&self.contacts) {
            let transfer = contact.exchange(*q, c);
            *q -= transfer;
            if transfer >= 0. {
                self.trial.to_bath += transfer;
            } else {
                self.trial.from_bath -= transfer;
            }
        }
        if REVERSE {
            self.trial.to_bath += self.exchange.to_bath;
            self.trial.from_bath += self.exchange.from_bath;
            if !self.trial.to_bath.is_finite() || !self.trial.from_bath.is_finite() {
                return Err("unrepresentable heat exchange");
            }
        }
        Ok(())
    }

    pub fn commit(&mut self) {
        self.exchange = self.trial;
    }
}
