//! A time-independent transducer between a polarized input guide and
//! the existing optical sea. Incoming packets supply all the energy.
//! The source and counter are local. They do not exchange clock pulses.
use super::{Medium, Mode, Result};
use std::{
    collections::VecDeque,
    f64::consts::{FRAC_1_SQRT_2, TAU},
};

mod eye;
mod link;
pub use eye::{Clock, Eye, Status, Tape, BINS};
pub use link::{Lamp, Light};

/// Energy-normalized mechanical coordinates of a single incident packet.
/// Each polarization carries the two directional *energies* of Afterlight.
/// A packet has neither a frequency label nor an arrival time.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Packet([Mode; 2]);

impl Packet {
    pub fn new(axis: usize, streams: [f64; 2]) -> Result<Self> {
        if axis >= 2 || !streams.iter().all(|v| (0.0..=100.).contains(v)) {
            return Err("invalid incident polarization or energy");
        }
        let [a, b] = streams.map(f64::sqrt);
        let mut packet = Self::default();
        packet.0[axis] = Mode {
            displacement: (a + b) * FRAC_1_SQRT_2,
            velocity: (a - b) * FRAC_1_SQRT_2,
        };
        Ok(packet)
    }

    pub fn energy(self) -> f64 {
        self.0[0].energy() + self.0[1].energy()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Port {
    /// Only common velocity does work on the radiation channel.
    Common,
    /// Remove the cross term. Two separate projections carry power.
    Separate,
}

/// All frequencies in cycles per unit time. Energy uses local units.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub turns: [f64; 2],
    pub absorption: f64,
    pub loss: f64,
    pub radiation: f64,
    pub yield_energy: f64,
    /// Fractional smoothing width. Zero keeps the exact yield law.
    pub rounding: f64,
    pub port: Port,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            turns: [4., 4.],
            absorption: 12.,
            loss: 0.,
            radiation: 32.,
            yield_energy: 0.54,
            rounding: 0.,
            port: Port::Common,
        }
    }
}

/// One step of the local ledger. The two heat channels have different causes.
#[derive(Clone, Copy, Default, Debug)]
pub struct Flow {
    pub incident: f64,
    pub rejected: f64,
    pub dissipated: f64,
    pub projected: f64,
    pub radiated: f64,
}

/// Two modes fixed by the material, irrespective of how often it was hit.
/// The precomputed coefficients have no dependence on elapsed time.
#[derive(Clone, Debug)]
pub struct Body {
    modes: [Mode; 2],
    half: [(f64, f64); 2],
    damp: f64,
    heat: f64,
    leak: f64,
    material: Material,
}

impl Body {
    pub fn new(material: Material, dt: f64) -> Result<Self> {
        let Material {
            turns,
            absorption,
            loss,
            radiation,
            yield_energy,
            ..
        } = material;
        if !(1e-7..=1.).contains(&dt)
            || !(0.0..=1.).contains(&material.rounding)
            || !turns.iter().all(|&f| (0.0..=0.25).contains(&(f * dt)))
            || ![absorption, loss, radiation, yield_energy]
                .iter()
                .all(|v| (0.0..=1000.).contains(v))
        {
            return Err("invalid response or unresolved mode");
        }
        Ok(Self {
            modes: [Mode::default(); 2],
            half: turns.map(|f| (0.5 * TAU * f * dt).sin_cos()),
            damp: (-0.5 * loss * dt).exp(),
            heat: -(-loss * dt).exp_m1(),
            leak: -(-2. * radiation * dt).exp_m1(),
            material,
        })
    }

    pub fn modes(&self) -> [Mode; 2] {
        self.modes
    }
    pub fn energy(&self) -> f64 {
        self.modes[0].energy() + self.modes[1].energy()
    }

    /// Passive contact rotation. An empty packet is the identity even
    /// when there is motion in the material. Discard the orthogonal
    /// output into heat, including any motion erased by a new contact.
    fn absorb(&mut self, packet: Packet) -> f64 {
        let mut rejected = 0.;
        for (m, z) in self.modes.iter_mut().zip(packet.0) {
            let x = self.material.absorption * z.energy();
            if x == 0. {
                rejected += z.energy();
                continue;
            }
            let c = (-x).exp();
            let s = (-(-2. * x).exp_m1()).sqrt();
            let mut mix = |p: &mut f64, q: f64| {
                rejected += (c * q - s * *p).powi(2);
                *p = c * *p + s * q;
            };
            mix(&mut m.displacement, z.displacement);
            mix(&mut m.velocity, z.velocity);
        }
        rejected
    }

    fn advance_half(&mut self) -> f64 {
        let lost = self.heat * self.energy();
        for (m, rotation) in self.modes.iter_mut().zip(self.half) {
            m.rotate(rotation);
            m.attenuate(self.damp);
        }
        lost
    }

    /// No clock, forcing phase, signal identity or threshold-crossing
    /// flag is an input. Use symmetric splitting about the radiation loss.
    pub fn step(&mut self, packet: Packet) -> Flow {
        let rejected = self.absorb(packet);
        let heat = self.advance_half();
        let [a, b] = &mut self.modes;
        let sum = (a.velocity + b.velocity) * FRAC_1_SQRT_2;
        let projected = match self.material.port {
            Port::Common => sum * sum,
            Port::Separate => 0.5 * (a.velocity * a.velocity + b.velocity * b.velocity),
        };
        let y = self.material.yield_energy;
        let width = self.material.rounding;
        let d = projected - y;
        let excess = if width == 0. {
            d.max(0.)
        } else {
            // Rationalize the negative branch to keep arbitrarily weak light.
            let w = 4. * width * width * projected * y;
            let root = (d * d + w).sqrt();
            if d < 0. {
                0.5 * w / (root - d)
            } else {
                0.5 * (d + root)
            }
        };
        let radiated = excess.min(projected) * self.leak;
        if radiated > 0. {
            match self.material.port {
                Port::Common => {
                    let next = (projected - radiated).sqrt().copysign(sum);
                    let change = (next - sum) * FRAC_1_SQRT_2;
                    a.velocity += change;
                    b.velocity += change;
                }
                Port::Separate => {
                    let factor = (1. - 0.5 * radiated / projected).sqrt();
                    a.velocity *= factor;
                    b.velocity *= factor;
                }
            }
        }
        Flow {
            incident: packet.energy(),
            rejected,
            dissipated: heat + self.advance_half(),
            projected,
            radiated,
        }
    }
}

/// Apertures and the conversion between the guide and whole-circle energy.
#[derive(Clone, Copy, Debug)]
pub struct Mount {
    pub source: usize,
    pub eye: usize,
    pub unit: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub source: Flow,
    pub link: Option<Light>,
    pub paid: f64,
    pub strain: super::super::Exchange,
}

/// A half-line initially full of incident packets, a two-mode body
/// and the old finite-speed sea. Cells of the guide are stored nearest
/// first. Translation by one cell is a pop, with vacuum behind the train.
/// The laboratory can examine a trajectory without controlling its timing.
#[derive(Clone)]
pub struct Bench {
    sea: Medium,
    mount: Mount,
    input: VecDeque<Packet>,
    body: Body,
    eye: Eye,
    link: Option<link::Link>,
}

impl Bench {
    pub fn new(
        sea: Medium,
        mount: Mount,
        material: Material,
        clock: Clock,
        input: Vec<Packet>,
    ) -> Result<Self> {
        let law = sea.law();
        if mount.source >= law.cells
            || mount.eye >= law.cells
            || mount.eye == mount.source
            || !(1e-8..=1.).contains(&mount.unit)
        {
            return Err("invalid or overlapping optical ports");
        }
        let body = Body::new(material, law.dt())?;
        let eye = Eye::new(clock, law.dt(), law.speed * law.dt() / law.dx())?;
        Ok(Self {
            sea,
            mount,
            input: input.into(),
            body,
            eye,
            link: None,
        })
    }
    /// Attach an autonomous source to a vacant polarization. The
    /// initial path is dark. Both bodies use the same material step.
    pub fn with_lamp(mut self, lamp: Lamp) -> Result<Self> {
        if self.link.is_some() || self.input.iter().any(|p| p.0[1].energy() > 0.) {
            return Err("second polarization is occupied");
        }
        self.link = Some(link::Link::new(lamp, self.sea.law.dt())?);
        Ok(self)
    }
    pub fn upstream(&self) -> Option<&Body> {
        self.link.as_ref().map(link::Link::body)
    }
    pub fn eye(&self) -> &Eye {
        &self.eye
    }
    pub fn body(&self) -> &Body {
        &self.body
    }
    pub fn sea(&self) -> &Medium {
        &self.sea
    }
    pub fn in_flight(&self) -> f64 {
        let guide = self.input.iter().map(|p| p.energy()).sum::<f64>();
        let other = self.link.as_ref().map_or(0., link::Link::in_flight);
        (guide + other) * self.mount.unit
    }

    /// A complete local update. No call to start or stop the light or
    /// the clock is available. The light that winds the clock is spent.
    pub fn step(&mut self) -> Result<Step> {
        let mut packet = self.input.pop_front().unwrap_or_default();
        let link = self
            .link
            .as_mut()
            .map(|s| s.step(&mut packet))
            .transpose()?;
        let source = self.body.step(packet);
        let scale = self.sea.law.cells as f64;
        for v in &mut self.sea.cells[self.mount.source].light {
            *v += 0.5 * source.radiated * self.mount.unit * scale;
        }
        let strain = self.sea.step(&[])?;
        let at = &mut self.sea.cells[self.mount.eye];
        let density = at.density();
        let fraction = self.eye.fraction(density);
        let paid = at.intensity() * fraction / scale;
        for v in &mut at.light {
            *v *= 1. - fraction;
        }
        self.eye.pay(paid, density);
        Ok(Step {
            link,
            source,
            paid,
            strain,
        })
    }
}
