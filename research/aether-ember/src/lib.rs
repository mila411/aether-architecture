#![forbid(unsafe_code)]
//! Finite active strain and optical paths. An emitter only sees one
//! local exposure. Contact order and observation live outside its law.
use aether_undertone::{Chain, Light, Material, Stock};

pub mod bench;
pub mod circuit;
pub mod device;
pub mod duet;
pub mod junction;
pub mod transport;
pub mod trio;

#[derive(Debug, Clone, Copy)]
pub struct Source {
    pub material: Material,
    /// Available work present at birth on the first link.
    pub fuel: f64,
    pub gain: f64,
    pub saturation: f64,
    /// Scale for suppression of the gain at small strain. Zero switches it off.
    pub barrier: f64,
    /// Launch one endpoint once. No subsequent forcing term.
    pub kick: f64,
}

impl Default for Source {
    fn default() -> Self {
        Self {
            material: Material {
                sites: 2,
                link: 0.078125,
                left: 0.04,
                right: 0.04,
                loss: 0.01,
                cooling: 1. / 64.,
                ..Material::default()
            },
            fuel: 64.,
            gain: 0.1,
            saturation: 0.02,
            barrier: 0.,
            kick: 0.01,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Emitter {
    line: Chain,
    fuel: f64,
    gain: f64,
    saturation: f64,
    barrier: f64,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Emission {
    /// Field at the face open to an optical partner, including reflection.
    pub exchange: f64,
    /// Far face. No incident beam or immediate reflection is allowed here.
    pub free: f64,
    pub cooled: f64,
    pub work: f64,
}

impl Emitter {
    pub fn new(s: Source) -> Result<Self, &'static str> {
        if !(0.0..=1e6).contains(&s.fuel)
            || !(0.0..=1.).contains(&s.gain)
            || !(1e-12..=1e3).contains(&s.saturation)
            || !(0.0..=1e3).contains(&s.barrier)
            || s.kick.abs() > 100.
            || !s.kick.is_finite()
        {
            return Err("invalid source work or initial motion");
        }
        let line = Chain::cold(s.material)?;
        let mut v = line.velocity().to_vec();
        v[0] = s.kick;
        let line = Chain::prepare(s.material, &v, line.strain(), line.heat())?;
        Ok(Self {
            line,
            fuel: s.fuel,
            gain: s.gain,
            saturation: s.saturation,
            barrier: s.barrier,
        })
    }
    pub fn stock(&self) -> Stock {
        self.line.stock()
    }
    pub fn fuel(&self) -> f64 {
        self.fuel
    }
    pub fn stored(&self) -> f64 {
        self.fuel + self.stock().total()
    }

    /// Neither a time nor a phase enters the local work law.
    pub fn step(&mut self, incident: f64) -> Result<Emission, &'static str> {
        if !(-1000.0..=1000.).contains(&incident) {
            return Err("invalid incident field");
        }
        let e2 = self.line.strain()[0].powi(2);
        let raw = self.gain * e2 / (1. + e2 / self.saturation);
        let available = self.fuel.min(if self.barrier == 0. {
            raw
        } else {
            raw * (e2 / (e2 + self.barrier))
        });
        let work = self.line.strengthen(0, available)?;
        self.fuel -= work;
        let out = self.line.step(Light {
            left: incident,
            right: 0.,
        })?;
        Ok(Emission {
            exchange: out.light.left,
            free: out.light.right,
            cooled: out.cooled,
            work,
        })
    }
}
