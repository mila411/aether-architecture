//! One initial velocity inside the ring. Keep the optical return open
//! from birth. No caller must know when an emitter will first shine.
use crate::{
    bench::Sample,
    device::{matched, sleeper, Ember},
    duet::{Detection, Duet, Record},
    junction::Plate,
    transport::{Contact, Guide, Network, UNIT},
    Emitter,
};

#[derive(Clone, Copy, Debug)]
pub struct Circuit {
    pub sources: Duet,
    pub speed: f64,
    /// Field fraction of the old first output added at inlet A.
    pub fraction: f64,
    /// Whole plate exposures in the return guide.
    pub path: u64,
    pub receiver_work: f64,
}
impl Default for Circuit {
    fn default() -> Self {
        let mut sources = matched(64.);
        for s in &mut sources.sources {
            s.kick = 0.;
        }
        Self {
            sources,
            speed: 0.25,
            fraction: 1. / 32.,
            path: 12,
            receiver_work: 16.,
        }
    }
}

pub struct Apparatus {
    sources: [Emitter; 2],
    net: Network<2>,
    plate: Plate,
    ring: Ember,
    path: Guide,
    flight: u64,
    split: f64,
    exchange: f64,
    now: u64,
    pub spent: [u64; 2],
    pub initial: f64,
    pub exports: f64,
    pub diverted: f64,
}
impl Circuit {
    pub fn build(self) -> Result<Apparatus, &'static str> {
        if !(1..=4096).contains(&self.path)
            || !(-1.0..=1.).contains(&self.fraction)
            || !(-1.0..=1.).contains(&self.sources.transmission)
            || self.sources.sources.iter().any(|m| m.kick != 0.)
        {
            return Err("invalid return or nonzero source kick");
        }
        let [a, b] = self.sources.sources;
        let sources = [Emitter::new(a)?, Emitter::new(b)?];
        let net = Network::new(
            self.sources.paces,
            self.sources.flight,
            self.sources.reverse_ties,
        )?;
        let mut body = sleeper();
        body.fuel = self.receiver_work;
        let ring = Ember::disturbed(self.speed, body)?;
        let mut rig = Apparatus {
            sources,
            net,
            plate: Plate::new([UNIT; 2])?,
            ring,
            path: Guide::default(),
            flight: self.path * UNIT,
            split: self.fraction,
            exchange: self.sources.transmission,
            now: 0,
            spent: [0; 2],
            initial: 0.,
            exports: 0.,
            diverted: 0.,
        };
        rig.initial = rig.stored();
        Ok(rig)
    }
}

impl Apparatus {
    pub fn stored(&self) -> f64 {
        self.sources.iter().map(Emitter::stored).sum::<f64>()
            + self.net.stored()
            + self.plate.stored()
            + self.ring.stored()
            + self.path.stored()
    }
    pub fn error(&self) -> f64 {
        (self.initial - self.exports - self.stored()).abs()
    }

    /// One receiver exposure. 'path' can only attenuate the exchange.
    /// The observer sees emitted light, and has no path back to a body.
    pub fn step(
        &mut self,
        mut path: impl FnMut(Contact) -> f64,
        mut watch: impl FnMut(usize, Detection, f64),
    ) -> Result<Sample, &'static str> {
        let start = self.now;
        self.now += UNIT;
        let h = self.split;
        let r = (1. - h * h).sqrt();
        while self.net.next_end() <= self.now {
            self.net.contact::<&'static str>(|c| {
                let i = c.site;
                let factor = path(c);
                if !(0.0..=1.).contains(&factor) {
                    return Err("invalid shutter");
                }
                let t = self.exchange * factor;
                let mut x = c.receipt.light;
                self.exports += c.receipt.escaped;
                if i == 0 {
                    let y = self.path.take(c.start, c.end)?;
                    self.exports += (h * x - r * y.light).powi(2) + y.escaped;
                    x = r * x + h * y.light;
                }
                let y = self.sources[i].step(x)?;
                if self.spent[i] == 0 && self.sources[i].fuel() == 0. && y.work > 0. {
                    self.spent[i] = c.end;
                }
                self.exports += y.cooled + (1. - t * t) * y.exchange.powi(2);
                self.plate.send(c, y.free)?;
                watch(
                    i,
                    Detection {
                        at: c.end,
                        field: y.free,
                    },
                    x,
                );
                Ok(t * y.exchange)
            })?;
        }
        let beams = self.plate.take(start, self.now)?;
        let reading = self.ring.step(beams)?;
        let returning = reading.ports[0];
        self.path.launch(
            self.now + self.flight,
            self.now + UNIT + self.flight,
            returning,
        )?;
        self.diverted += returning * returning;
        self.exports += beams.escaped + reading.exported - returning * returning;
        Ok(Sample {
            at: self.now,
            beams,
            reading,
            active: self.sources[0].fuel() + self.sources[1].fuel(),
            reserve: self.ring.witness.fuel(),
        })
    }
    pub fn advance(&mut self) -> Result<Sample, &'static str> {
        self.step(|_| 1., |_, _, _| {})
    }
}

/// A bounded record of the early free beams only. This collection is
/// entirely downstream of the work law and optional in the live device.
#[derive(Default)]
pub struct Inspection {
    pub ports: Record,
    pub first: [u64; 2],
}
impl Inspection {
    pub fn observe(&mut self, i: usize, x: Detection) {
        if self.first[i] == 0 && x.field * x.field > 1e-7 {
            self.first[i] = x.at;
        }
        if x.at <= 32768 * UNIT {
            self.ports.free[i].push(x);
        }
    }
}
