//! Only the surplus in the difference exit reaches a third moving section.
//! The same incident light drives, perturbs, and writes the apparatus.
use crate::{circuit::*, *};

#[derive(Clone, Debug)]
pub struct Accord {
    pub pair: Circuit,
    pub mark: Section,
    floor: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Transfer {
    pub ports: Reading,
    pub admitted: Ray,
    pub escaped: Ray,
    pub spent: f64,
}
impl Transfer {
    /// The difference field is internal. The sum and third exit leave.
    pub fn exported(self) -> f64 {
        self.ports.plus.energy() + self.escaped.energy() + self.spent
    }
}

impl Default for Accord {
    fn default() -> Self {
        Self::new(Wiring::Cross, 2, 0.25)
    }
}
impl Accord {
    pub fn new(wire: Wiring, flight: usize, floor: f64) -> Self {
        assert!(floor.is_finite() && floor >= 0.);
        Self {
            pair: Circuit::new(wire, flight),
            mark: Section::default(),
            floor,
        }
    }
    pub fn energy(&self) -> f64 {
        self.pair.energy() + self.mark.energy()
    }
    pub fn contact(&mut self, x: Light) -> Transfer {
        let ports = self.pair.contact(x);
        let e = ports.minus.energy();
        let absorbed = self.floor.min(e);
        let admitted = if e > absorbed {
            ports.minus * ((e - absorbed) / e).sqrt()
        } else {
            DARK
        };
        let passage = self.mark.pass(admitted, DARK);
        let spent = ports.heat + ports.dump + absorbed + passage.loss();
        Transfer {
            ports,
            admitted,
            escaped: passage.through,
            spent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_common_change_has_no_cost_at_the_writer_in_a_symmetric_start() {
        let mut a = Accord::default();
        for i in 0..512 {
            a.contact([phase(H + V, i as f64); 2]);
        }
        assert_eq!(a.mark, Section::default());
        assert!(a.pair.paths[0].q > 1.);
    }
    #[test]
    fn an_absorber_cannot_change_the_upstream_motion() {
        let mut a = Accord::new(Wiring::Cross, 2, 0.);
        let mut b = Accord::new(Wiring::Cross, 2, 1000.);
        for i in 0..200 {
            let x = [H, phase(V + H, 0.3 * i as f64)];
            let e = a.energy() + power(x);
            let t = a.contact(x);
            b.contact(x);
            assert!((e - a.energy() - t.exported()).abs() < 1e-12);
            assert_eq!(a.pair, b.pair);
        }
        assert!(a.mark.q > 0.);
        assert_eq!(b.mark, Section::default());
    }
}
