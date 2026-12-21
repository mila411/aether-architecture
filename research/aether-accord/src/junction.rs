//! Three independently advancing sites. A parked path does not get a
//! darkness update. Collisions in a waiting cavity cost light.
use crate::{circuit::*, *};
use aether_vigil::optics::Cavity;
use std::f64::consts::FRAC_1_SQRT_2 as S;

#[derive(Clone, Debug)]
pub struct Junction {
    pub paths: [Section; 2],
    pub wiring: Wiring,
    outgoing: [Cavity; 2],
    returning: [Cavity; 2],
    flight: [Guide; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Ports {
    pub arms: Light,
    pub plus: Ray,
    pub minus: Ray,
    pub spill: f64,
}
impl Ports {
    pub fn exported(self) -> f64 {
        self.plus.energy() + self.minus.energy() + self.spill
    }
}
impl Junction {
    pub fn new(wiring: Wiring, cells: usize) -> Self {
        Self {
            paths: [Section::default(); 2],
            wiring,
            outgoing: [Cavity::default(); 2],
            returning: [Cavity::default(); 2],
            flight: std::array::from_fn(|_| Guide::new(cells)),
        }
    }
    pub fn energy(&self) -> f64 {
        self.paths.iter().map(|t| t.energy()).sum::<f64>()
            + self
                .outgoing
                .iter()
                .chain(&self.returning)
                .map(|c| c.0.energy())
                .sum::<f64>()
            + self.flight.iter().map(Guide::energy).sum::<f64>()
    }
    /// The local site receives one ray, exports heat and discarded power.
    pub fn path(&mut self, arm: usize, x: Ray) -> f64 {
        let side = self.flight[arm].advance(self.returning[arm].drain());
        let pass = self.paths[arm].pass(x, side);
        pass.loss() + self.outgoing[arm].enter(pass.through).energy()
    }
    pub fn meet(&mut self) -> Ports {
        let arms = self.outgoing.each_mut().map(|c| c.drain() * S);
        let (plus, minus) = arms[0].mix(arms[1], 0.5);
        let (sent, mut spill) = self.wiring.route(arms);
        for (inlet, ray) in self.returning.iter_mut().zip(sent) {
            spill += inlet.enter(ray).energy();
        }
        Ports {
            arms,
            plus,
            minus,
            spill,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parked_path_does_not_move_until_local_contact() {
        let mut z = Junction::new(Wiring::Cross, 1);
        let mut expense = 0.;
        for _ in 0..48 {
            expense += z.path(0, H);
            expense += z.meet().exported();
        }
        assert_eq!(z.paths[1], Section::default());
        assert!((expense + z.energy() - 48.).abs() < 1e-11);
        z.path(1, DARK);
        assert_eq!(z.paths[1].q, 0.);
        z.path(1, DARK);
        assert!(z.paths[1].q > 0.);
    }
}
