//! Two independent one-way rubbing contacts. The impulse is limited
//! by slip, total spin and contact pressure. A stop absorbs a return.
use crate::{Load, Motion, Transfer};
use aether_harp::Result;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hand {
    pub motion: Motion,
}

#[derive(Clone, Copy, Debug)]
pub struct Rub {
    pub hands: [Hand; 2],
    limit: f64,
}

const MASS: f64 = 1.;
const OMEGA: f64 = 2.;

impl Rub {
    pub fn new(limit: f64) -> Result<Self> {
        if !(0. ..=16.).contains(&limit) {
            return Err("invalid friction limit");
        }
        Ok(Self {
            hands: Default::default(),
            limit,
        })
    }
    pub fn quiet(&self) -> bool {
        self.hands
            .iter()
            .all(|hand| hand.motion == Motion::default())
    }
}

impl Load for Rub {
    fn energy(&self) -> f64 {
        self.hands
            .iter()
            .map(|y| y.motion.energy(MASS, MASS * OMEGA * OMEGA))
            .sum()
    }
    fn advance(&mut self, shafts: &mut [f64; 2], h: f64) -> Result<Transfer> {
        let mut t = Transfer::default();
        for (i, (hand, s)) in self.hands.iter_mut().zip(shafts).enumerate() {
            let y = &mut hand.motion;
            let slip = *s - y.v;
            let inv = 0.5 + 1. / MASS;
            let available = 2. * *s;
            let bound = (self.limit * h).min(slip.max(0.) / inv);
            let j = available.min(bound);
            if j > 0. {
                t.work[i] = j * (*s - j / 4.);
                t.heat += j * (slip - 0.5 * inv * j);
                // Use the actual active bound. No small-speed cut.
                if j == available {
                    t.stopped[i] = Some(bound - available)
                }
                *s -= 0.5 * j;
                y.v += j / MASS;
            }
            if *y == Motion::default() {
                continue;
            }
            // h omega <= 1/4. There can be at most one crossing.
            let end = y.arc(OMEGA, 0., h);
            if end.x <= 0. && end.v < 0. {
                t.heat += y.energy(MASS, MASS * OMEGA * OMEGA);
                t.seated[i] = true;
                *y = Motion::default();
            } else {
                *y = end;
            }
        }
        Ok(t)
    }
}
