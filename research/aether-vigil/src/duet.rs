//! Two identical, continuously coupled bodies. This type has no schedule,
//! alphabet, end-of-input operation or memory of who has moved before.
use crate::{circulation::ROUTE, optics::*, returning::CROSS, *};
#[derive(Clone, Debug)]
struct Station {
    ear: Vigil,
    home: Guide,
    inbound: Cavity,
    crossing: Guide,
}
impl Station {
    fn new() -> Self {
        Self {
            ear: Vigil::new(ROUTE),
            home: Guide::new(ROUTE),
            inbound: Cavity::default(),
            crossing: Guide::new(CROSS),
        }
    }
    fn energy(&self) -> f64 {
        self.ear.energy() + self.home.energy() + self.inbound.0.energy() + self.crossing.energy()
    }
}
#[derive(Clone, Debug)]
pub struct Duet {
    stations: [Station; 2],
    /// Fixed absorption on the outgoing link. One is a black termination.
    loss: [f64; 2],
}
impl Default for Duet {
    fn default() -> Self {
        Self::new([0.; 2])
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub arrived: Ray,
    pub mouth: Ray,
    pub reaction: Reaction,
    pub spent: f64,
}
impl Duet {
    pub fn new(loss: [f64; 2]) -> Self {
        Self {
            stations: [Station::new(), Station::new()],
            loss,
        }
    }
    pub fn energy(&self) -> f64 {
        self.stations[0].energy() + self.stations[1].energy()
    }
    pub fn contact(&mut self, side: usize, free: Ray) -> Crossing {
        let a = &mut self.stations[side];
        let arrived = a.crossing.advance(a.inbound.drain());
        let (external, lost) = free.mix(arrived, 0.5);
        let (mouth, spill) = a.home.exit().mix(external, 0.5);
        let o = a.ear.contact(mouth);
        a.home.advance(o.sent);
        let (onward, blocked) = o.routed.mix(DARK, self.loss[side]);
        let overflow = self.stations[1 - side].inbound.enter(onward);
        // Reroute the normally absorbed arm to the other body exactly once.
        let spent = lost.energy() + spill.energy() + o.absorbed() - o.routed.energy()
            + blocked.energy()
            + overflow.energy();
        Crossing {
            arrived,
            mouth,
            reaction: o,
            spent,
        }
    }
}
