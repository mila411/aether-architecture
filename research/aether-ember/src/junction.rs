//! Use both far faces once. The outputs are work-normalized amplitudes.
//! Darkness is a property of a relationship between incoming fields.
use crate::{
    duet::Duet,
    transport::{Contact, Guide, Network, UNIT},
    Emitter,
};
use std::f64::consts::FRAC_1_SQRT_2;

#[derive(Clone, Copy, Debug)]
pub struct Beams {
    pub bright: f64,
    pub dark: f64,
    pub escaped: f64,
}

/// A fixed passive plate. Positive flight is required on both paths.
pub struct Plate {
    path: [Guide; 2],
    flight: [u64; 2],
}
impl Plate {
    pub fn new(flight: [u64; 2]) -> Result<Self, &'static str> {
        if flight.iter().any(|&f| f == 0 || f > 1 << 42) {
            return Err("invalid plate delay");
        }
        Ok(Self {
            flight,
            path: std::array::from_fn(|_| Guide::default()),
        })
    }
    pub fn stored(&self) -> f64 {
        self.path.iter().map(Guide::stored).sum()
    }
    pub fn send(&mut self, c: Contact, free: f64) -> Result<(), &'static str> {
        let d = *self.flight.get(c.site).ok_or("unknown inlet")?;
        self.path[c.site].launch(c.end + d, c.next + d, free)
    }
    pub fn take(&mut self, start: u64, end: u64) -> Result<Beams, &'static str> {
        let a = self.path[0].take(start, end)?;
        let b = self.path[1].take(start, end)?;
        Ok(Beams {
            bright: (a.light - b.light) * FRAC_1_SQRT_2,
            dark: (a.light + b.light) * FRAC_1_SQRT_2,
            escaped: a.escaped + b.escaped,
        })
    }
}

pub struct Pair {
    sources: [Emitter; 2],
    paths: Network<2>,
    plate: Plate,
    transmission: f64,
    now: u64,
    pub spent: [Option<u64>; 2],
    pub exported: f64,
}

impl Pair {
    pub fn new(d: Duet, flight: [u64; 2]) -> Result<Self, &'static str> {
        let [a, b] = d.sources;
        if !(-1.0..=1.).contains(&d.transmission) {
            return Err("invalid path split");
        }
        Ok(Self {
            sources: [Emitter::new(a)?, Emitter::new(b)?],
            paths: Network::new(d.paces, d.flight, d.reverse_ties)?,
            plate: Plate::new(flight)?,
            transmission: d.transmission,
            now: 0,
            spent: [None; 2],
            exported: 0.,
        })
    }
    pub fn heat(&self) -> f64 {
        self.sources.iter().map(|m| m.stock().heat).sum()
    }
    /// Audit only. Optical recipients cannot inspect the stores.
    pub fn reserves(&self) -> [f64; 2] {
        self.sources.each_ref().map(Emitter::fuel)
    }
    pub fn fuel(&self) -> f64 {
        self.sources.iter().map(Emitter::fuel).sum()
    }
    pub fn mobile(&self) -> f64 {
        self.paths.stored()
            + self.plate.stored()
            + self.sources.iter().map(|s| s.stock().motion).sum::<f64>()
    }
    pub fn stored(&self) -> f64 {
        self.fuel() + self.heat() + self.mobile()
    }

    /// The shutter multiplies the outgoing exchange and tap fields.
    /// No energy reappears at the sender even when the path is closed.
    pub fn expose(
        &mut self,
        end: u64,
        shutter: impl FnMut(Contact) -> [f64; 2],
    ) -> Result<Beams, &'static str> {
        self.exposure(self.now, end, shutter)
    }
    /// Light that arrived before this receiver was born also has a cost.
    pub fn exposure(
        &mut self,
        start: u64,
        end: u64,
        mut shutter: impl FnMut(Contact) -> [f64; 2],
    ) -> Result<Beams, &'static str> {
        if start < self.now || end <= start {
            return Err("empty exposure");
        }
        while self.paths.next_end() <= end {
            self.paths.contact::<&'static str>(|c| {
                let [path, tap] = shutter(c);
                if ![path, tap].into_iter().all(|x| (-1.0..=1.).contains(&x)) {
                    return Err("invalid shutter");
                }
                let i = c.site;
                let o = self.sources[i].step(c.receipt.light)?;
                if self.sources[i].fuel() == 0. && self.spent[i].is_none() {
                    self.spent[i] = Some(c.end);
                }
                let t = self.transmission * path;
                self.exported += c.receipt.escaped
                    + o.cooled
                    + (1. - t * t) * o.exchange.powi(2)
                    + (1. - tap * tap) * o.free.powi(2);
                self.plate.send(c, tap * o.free)?;
                Ok(t * o.exchange)
            })?;
        }
        self.now = end;
        let b = self.plate.take(start, end)?;
        self.exported += b.escaped;
        Ok(b)
    }

    /// A single nominal receiver contact with no shutters in the light path.
    pub fn receive(&mut self) -> Result<Beams, &'static str> {
        self.expose(self.now + UNIT, |_| [1.; 2])
    }
}
