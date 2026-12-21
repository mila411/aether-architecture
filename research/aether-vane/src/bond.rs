//! Two deforming junctions with a single undirected connection.
//! There is no fixed mirror, tap, or selected return inside the bond.
use crate::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Bond {
    pub ends: [Vane; 2],
    flights: [Guide; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub outside: [[Ray; 2]; 2],
    pub entered: [Ray; 2],
    pub heat: f64,
}

impl Crossing {
    pub fn exported(self) -> f64 {
        self.heat
            + self
                .outside
                .into_iter()
                .flatten()
                .map(Ray::energy)
                .sum::<f64>()
    }
}

impl Bond {
    pub fn new(gains: [f64; 2], distance: usize) -> Self {
        Self {
            ends: gains.map(Vane::new),
            flights: std::array::from_fn(|_| Guide::new(distance)),
        }
    }
    pub fn energy(&self) -> f64 {
        self.ends.iter().map(Vane::energy).sum::<f64>()
            + self.flights.iter().map(Guide::energy).sum::<f64>()
    }
    pub fn contact(&mut self, x: [[Ray; 2]; 2]) -> Crossing {
        let entered = [self.flights[1].exit(), self.flights[0].exit()];
        let y: [_; 2] =
            std::array::from_fn(|i| self.ends[i].contact([entered[i], x[i][0], x[i][1]]));
        for (flight, p) in self.flights.iter_mut().zip(y) {
            flight.advance(p.light[0]);
        }
        Crossing {
            outside: y.map(|p| [p.light[1], p.light[2]]),
            entered,
            heat: y[0].heat + y[1].heat,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_far_end_has_no_access_to_the_sense_of_the_near_order() {
        let mut a = Bond::new([-1.; 2], 3);
        let mut b = a.clone();
        for n in 0..2700 {
            let input = match n {
                0 | 1040 => [H * 8., DARK],
                8 | 1032 => [DARK, H * 8.],
                _ => [DARK; 2],
            };
            let old = a.energy() + input[0].energy() + input[1].energy();
            let c = a.contact([input, [DARK; 2]]);
            let d = b.contact([[input[1], input[0]], [DARK; 2]]);
            assert_eq!(a.ends[1], b.ends[1]);
            assert_eq!(c.entered, d.entered);
            if n < 3 {
                assert_eq!(c.entered[1], DARK);
            }
            if n < 6 {
                assert_eq!(c.entered[0], DARK);
            }
            assert!((old - a.energy() - c.exported()).abs() < 2e-13);
        }
    }
}
