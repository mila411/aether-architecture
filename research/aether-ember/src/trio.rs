//! Three finite light sources upstream of three ordinary passive lines.
//! Light can circulate among the sources, but no downstream reading
//! reaches a source. Flight and integration are paid for at both stages.
use crate::{
    transport::{Guide, Network, Pace, UNIT},
    Emitter, Source,
};

pub struct Trio {
    sources: [Emitter; 3],
    paths: Network<3>,
    transmitted: f64,
    lamps: [Guide; 3],
    now: u64,
    /// End of last work-bearing local exposure in laboratory units.
    pub spent: [Option<u64>; 3],
    pub exported: f64,
}

impl Trio {
    pub fn new(fuel: f64, equal: bool, transmitted: f64) -> Result<Self, &'static str> {
        if !(0.0..=1.).contains(&transmitted) || fuel <= 0. {
            return Err("invalid source path or fuel");
        }
        let paces = if equal {
            [Pace::fixed(UNIT, 0); 3]
        } else {
            [
                Pace::fixed(UNIT, 0),
                Pace::fixed(1031, 353),
                Pace::fixed(1013, 719),
            ]
        };
        let emitter = |factor| {
            let mut s = Source {
                fuel,
                ..Source::default()
            };
            if !equal {
                s.material.link *= factor;
            }
            Emitter::new(s)
        };
        Ok(Self {
            sources: [emitter(1.)?, emitter(1.02)?, emitter(0.98)?],
            paths: Network::new(paces, 12 * UNIT, false)?,
            transmitted,
            lamps: std::array::from_fn(|_| Guide::default()),
            now: 0,
            spent: [None; 3],
            exported: 0.,
        })
    }

    pub fn fuel(&self) -> f64 {
        self.sources.iter().map(Emitter::fuel).sum()
    }
    pub fn heat(&self) -> f64 {
        self.sources.iter().map(|m| m.stock().heat).sum()
    }
    pub fn mobile(&self) -> f64 {
        self.paths.stored()
            + self.lamps.iter().map(Guide::stored).sum::<f64>()
            + self.sources.iter().map(|m| m.stock().motion).sum::<f64>()
    }
    pub fn stored(&self) -> f64 {
        self.fuel() + self.heat() + self.mobile()
    }

    /// Project the three free fields onto the next downstream exposure.
    /// A packet launched during this interval is too late for this reading.
    pub fn receive(&mut self) -> Result<[f64; 3], &'static str> {
        let start = self.now;
        self.now += UNIT;
        let t = self.transmitted;
        while self.paths.next_end() <= self.now {
            self.paths.contact::<&'static str>(|c| {
                let i = c.site;
                let o = self.sources[i].step(c.receipt.light)?;
                if self.sources[i].fuel() == 0. && self.spent[i].is_none() {
                    self.spent[i] = Some(c.end);
                }
                self.exported += o.cooled + c.receipt.escaped + (1. - t * t) * o.exchange.powi(2);
                self.lamps[i].launch(c.end + UNIT, c.next + UNIT, o.free)?;
                Ok(t * o.exchange)
            })?;
        }
        let mut x = [0.; 3];
        for (q, g) in x.iter_mut().zip(&mut self.lamps) {
            let y = g.take(start, self.now)?;
            self.exported += y.escaped;
            *q = y.light;
        }
        Ok(x)
    }
}
