//! A second instance of the same two-mode material. A one-way guide
//! carries a fraction of its radiation, one cell per local update.
use super::{Body, Flow, Material, Packet, Result, VecDeque};

pub struct Lamp {
    pub material: Material,
    pub initial: Vec<Packet>,
    pub length: usize,
    pub transmission: f64,
}

#[derive(Clone, Debug)]
pub(super) struct Link {
    initial: VecDeque<Packet>,
    body: Body,
    path: VecDeque<f64>,
    transmission: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub upstream: Flow,
    pub escaped: f64,
    pub arrived: f64,
}

impl Link {
    pub fn new(lamp: Lamp, dt: f64) -> Result<Self> {
        if !(1..=1_000_000).contains(&lamp.length) || !(0.0..=1.).contains(&lamp.transmission) {
            return Err("invalid optical link");
        }
        Ok(Self {
            body: Body::new(lamp.material, dt)?,
            initial: lamp.initial.into(),
            path: vec![0.; lamp.length].into(),
            transmission: lamp.transmission,
        })
    }
    pub fn body(&self) -> &Body {
        &self.body
    }
    pub fn in_flight(&self) -> f64 {
        self.initial.iter().map(|p| p.energy()).sum::<f64>() + self.path.iter().sum::<f64>()
    }
    pub fn step(&mut self, p: &mut Packet) -> Result<Light> {
        let upstream = self.body.step(self.initial.pop_front().unwrap_or_default());
        let sent = upstream.radiated * self.transmission;
        let arrived = self.path.pop_front().ok_or("collapsed guide")?;
        self.path.push_back(sent);
        // The second polarization is exclusively wired to the guide.
        p.0[1] = Packet::new(1, [0.5 * arrived; 2])?.0[1];
        Ok(Light {
            upstream,
            escaped: upstream.radiated - sent,
            arrived,
        })
    }
}
