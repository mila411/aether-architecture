//! The topology belongs to the bench. Each body sees three incident fields.
//! A diagonal entry faces the exterior. A pair of off-diagonal entries
//! names the two ends of the same undirected lead.
use crate::*;

const EDGES: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];

#[derive(Clone, Debug, PartialEq)]
pub struct Links([[Guide; 2]; 3]);

impl Links {
    pub fn new(lengths: [usize; 3]) -> Self {
        Self(lengths.map(|n| std::array::from_fn(|_| Guide::new(n))))
    }
    pub fn energy(&self) -> f64 {
        sum(std::array::from_fn(|i| {
            self.0[i][0].energy() + self.0[i][1].energy()
        }))
    }
    pub fn arrivals(&self, exterior: Front) -> [Front; 3] {
        let mut x = [QUIET; 3];
        for i in 0..3 {
            x[i][i] = exterior[i];
        }
        for ((a, b), [ab, ba]) in EDGES.into_iter().zip(&self.0) {
            x[a][b] = ba.exit();
            x[b][a] = ab.exit();
        }
        x
    }
    pub fn advance(&mut self, out: [Front; 3]) -> Front {
        for ((a, b), [ab, ba]) in EDGES.into_iter().zip(&mut self.0) {
            ab.advance(out[a][b]);
            ba.advance(out[b][a]);
        }
        std::array::from_fn(|i| out[i][i])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Triangle {
    pub bodies: [Vane; 3],
    pub links: Links,
}

impl Triangle {
    /// Lengths in the order AB, AC, BC. All three are bidirectional.
    pub fn new(gain: f64, lengths: [usize; 3]) -> Self {
        Self {
            bodies: [Vane::new(gain); 3],
            links: Links::new(lengths),
        }
    }
    pub fn energy(&self) -> f64 {
        self.links.energy() + sum(self.bodies.map(|b| b.energy()))
    }
    pub fn eye(&self) -> Section {
        self.bodies[0].mouths[0]
    }

    pub fn contact(&mut self, exterior: Front) -> Passage {
        let x = self.links.arrivals(exterior);
        let y: [_; 3] = std::array::from_fn(|i| self.bodies[i].contact(x[i]));
        Passage {
            light: self.links.advance(y.map(|p| p.light)),
            heat: sum(y.map(|p| p.heat)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_return_is_a_round_trip() {
        let mut t = Triangle::new(1., [4, 5, 6]);
        t.contact([H, DARK, DARK]);
        // The first exit can have a local tail. Only incoming fields
        // isolate remote returns.
        for _ in 1..8 {
            assert_eq!(t.links.arrivals(QUIET)[0], QUIET);
            t.contact(QUIET);
        }
        let [_, b, c] = t.links.arrivals(QUIET)[0];
        assert!(b.energy() > 0.);
        assert_eq!(c, DARK);
    }

    #[test]
    fn equal_worlds_tie_and_swapped_worlds_have_the_same_eye() {
        for bulbs in [QUIET, [H, H, DARK], [H, H, H]] {
            let mut a = Triangle::new(1., [2; 3]);
            let mut b = a.clone();
            for n in 0..2048 {
                let x = if n == 0 { bulbs } else { [H, DARK, DARK] };
                let old = a.energy() + energy(x);
                let ax = a.contact(x);
                let bx = b.contact([x[0], x[2], x[1]]);
                assert_eq!(a.eye(), b.eye());
                assert_eq!(ax.light, [bx.light[0], bx.light[2], bx.light[1]]);
                assert_eq!(ax.heat, bx.heat);
                assert_eq!(a.energy(), b.energy());
                assert!((old - ax.exported() - a.energy()).abs() < 1e-13 * (1. + old));
                if bulbs[1] == bulbs[2] {
                    assert_eq!(a.bodies[0].mouths[1], a.bodies[0].mouths[2]);
                }
            }
        }
    }
}
