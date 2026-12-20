//! Ember. A cold body lives on one side of a passive optical junction,
//! a circulating field on the other. Both spend light exactly once.
use crate::{duet::Duet, junction::Beams, Emitter, Source};
use aether_undertone::{
    apparatus::{reflect, specimen, Ring, EXPOSURE, FIELD},
    Chain,
};

/// From the separate supply scan and dormant-material trial.
pub const LINK_SCALE: f64 = 1.056;
pub const SPLIT: f64 = 0.8201444611715;
pub const LIT: f64 = 0.01;

pub fn matched(fuel: f64) -> Duet {
    let mut d = Duet::default();
    for s in &mut d.sources {
        s.material.link *= LINK_SCALE;
        s.fuel = fuel;
    }
    d
}
pub fn sleeper() -> Source {
    let mut s = Source {
        kick: 0.,
        fuel: 16.,
        barrier: 0.001,
        ..Source::default()
    };
    s.material.link *= LINK_SCALE;
    s
}

/// Prepare one passive line before the apparatus exists. A zero gap
/// denotes no preparation. The work and exports of both flashes are
/// balanced separately. Only the residual stock enters the new device.
pub fn history(gap: usize) -> Result<Chain, &'static str> {
    if gap >= EXPOSURE {
        return Err("flash outside preparation");
    }
    let mut m = Chain::cold(specimen())?;
    if gap != 0 {
        let mut net = 0.;
        for k in 0..EXPOSURE {
            let x = if k == 0 || k == gap {
                FIELD * std::f64::consts::FRAC_1_SQRT_2
            } else {
                0.
            };
            let out = reflect(&mut m, x)?;
            net += x * x - out.light.left.powi(2) - out.cooled;
        }
        if (net - m.stock().total()).abs() > 1e-12 {
            return Err("unbalanced preparation");
        }
    }
    Ok(m)
}

/// A receiver with an absorbing load. No clock or gate can tell it to start.
pub struct Witness {
    body: Emitter,
    load: f64,
}
#[derive(Debug, Clone, Copy)]
pub struct Glow {
    pub field: f64,
    pub work: f64,
    pub load: f64,
    /// Bath, backward reflection and dissipation in the load.
    pub exported: f64,
}
impl Witness {
    pub fn new(s: Source) -> Result<Self, &'static str> {
        Ok(Self {
            body: Emitter::new(s)?,
            load: 0.,
        })
    }
    pub fn fuel(&self) -> f64 {
        self.body.fuel()
    }
    pub fn stored(&self) -> f64 {
        self.body.stored() + self.load
    }
    pub fn step(&mut self, dark: f64) -> Result<Glow, &'static str> {
        let y = self.body.step(dark)?;
        let leak = self.load / 256.;
        self.load += y.free * y.free - leak;
        Ok(Glow {
            field: y.free,
            work: y.work,
            load: self.load,
            exported: y.cooled + y.exchange * y.exchange + leak,
        })
    }
}

pub struct Ember {
    pub witness: Witness,
    ring: Ring,
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub glow: Glow,
    pub ports: [f64; 3],
    /// All exports including the three observed ports and the unused
    /// splitter output. Projection losses belong to the upstream plate.
    pub exported: f64,
}

impl Ember {
    /// The entire apparatus starts with one moving endpoint, no history
    /// of scheduled flashes and no charge in the receiving load.
    pub fn disturbed(speed: f64, body: Source) -> Result<Self, &'static str> {
        let ring = disturbed_ring(speed)?;
        Ok(Self {
            ring,
            witness: Witness::new(body)?,
        })
    }
    pub fn new([a, b, c]: [usize; 3], body: Source) -> Result<Self, &'static str> {
        let ring = Ring::close(vec![history(a)?, history(b)?, history(c)?], 12, 0.25)?;
        Ok(Self {
            ring,
            witness: Witness::new(body)?,
        })
    }
    pub fn stored(&self) -> f64 {
        self.ring.stored() + self.witness.stored()
    }
    pub fn mobile_ring(&self) -> f64 {
        self.ring.mobile()
    }
    pub fn step(&mut self, beams: Beams) -> Result<Reading, &'static str> {
        if ![beams.dark, beams.bright]
            .into_iter()
            .all(|x| x.abs() <= 1000.)
        {
            return Err("invalid junction field");
        }
        let mut ports = [0.; 3];
        let x = beams.bright * SPLIT / 3_f64.sqrt();
        let cooled = self.ring.step(&[x; 3], &mut ports)?;
        let glow = self.witness.step(beams.dark)?;
        let exported = cooled
            + glow.exported
            + (1. - SPLIT * SPLIT) * beams.bright.powi(2)
            + ports.iter().map(|x| x * x).sum::<f64>();
        Ok(Reading {
            glow,
            ports,
            exported,
        })
    }
}

/// Passive part of the circuit when the optical witness lives in a
/// separate process. The energy assigned to preparation is speed².
pub fn disturbed_ring(speed: f64) -> Result<Ring, &'static str> {
    if !(-1.0..=1.).contains(&speed) {
        return Err("invalid initial motion");
    }
    let law = specimen();
    let blank = Chain::cold(law)?;
    let mut v = blank.velocity().to_vec();
    v[0] = speed;
    let line = Chain::prepare(law, &v, blank.strain(), blank.heat())?;
    Ring::close(vec![line, blank.clone(), blank], 12, 0.25)
}
