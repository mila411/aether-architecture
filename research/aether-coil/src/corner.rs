//! A pair of reversible optical ports on one inertial body.
//! No external support in the finite-mass cases. The shape of the turn
//! is specified in the material coordinate of the guide.
use crate::{pipe::Plane, Result, Vector, C};
use std::f64::consts::FRAC_PI_2;

#[derive(Clone, Debug)]
pub(crate) struct Passage {
    pub depth: Vec<Plane>,
    pub directions: Vec<Vector>,
}

impl Passage {
    fn new(incoming: Vector, outgoing: Vector, m: usize) -> Self {
        let mut directions = Vec::with_capacity(m + 1);
        directions.push(incoming);
        for j in 1..m {
            let (s, c) = (FRAC_PI_2 * (j as f64 / m as f64)).sin_cos();
            directions.push(incoming * c + outgoing * s);
        }
        directions.push(outgoing);
        Self {
            depth: vec![Plane::default(); m],
            directions,
        }
    }
    fn pop(&mut self) -> Plane {
        self.depth.rotate_right(1);
        std::mem::take(&mut self.depth[0])
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Corner {
    pub passages: [Passage; 2],
    pub momentum: Vector,
    pub inverse_mass: f64,
}
#[derive(Clone, Copy)]
struct Term {
    energy: f64,
    from: Vector,
    to: Vector,
}
impl Term {
    fn ratio(self, speed: Vector) -> f64 {
        (C - self.from.dot(speed)) / (C - self.to.dot(speed))
    }
    fn impulse(self, speed: Vector) -> Vector {
        (self.from - self.to * self.ratio(speed)) * (self.energy / C)
    }
}
impl Corner {
    pub fn new(m: usize, index: usize, inverse_mass: f64) -> Self {
        // Direction 0 travels A -> B, 1 travels B -> A.
        let (p, q) = if index == 0 {
            (-Vector::Z, Vector::X)
        } else {
            (Vector::X, -Vector::Z)
        };
        Self {
            passages: [Passage::new(p, q, m), Passage::new(-q, -p, m)],
            momentum: Vector::default(),
            inverse_mass,
        }
    }
    pub fn energy(&self) -> f64 {
        0.5 * self.momentum.squared() * self.inverse_mass
    }
    pub fn turn(&mut self) -> Result<([Plane; 2], Vector)> {
        let p0 = self.momentum;
        let mut v = p0 * self.inverse_mass;
        // One total energy at each angle suffices for the iteration.
        // Every constituent cell at that angle gets the same Doppler factor.
        let mut terms = Vec::new();
        for lane in &self.passages {
            for (cell, uv) in lane.depth.iter().zip(lane.directions.windows(2)) {
                if !cell.dark() {
                    terms.push(Term {
                        energy: cell.energy(),
                        from: uv[0],
                        to: uv[1],
                    })
                }
            }
        }
        if terms.is_empty() {
            return Ok((Default::default(), v));
        }
        let energy: f64 = terms.iter().map(|t| t.energy).sum();
        // For |v|<=c/2 the energy ratio is <=3. The midpoint map is
        // Lipschitz with constant at most 4 * energy / (M c^2).
        let cost = energy * self.inverse_mass;
        if !(cost <= C * C / 16. && v.squared().sqrt() + 2. * cost / C < C * 0.5) {
            return Err("guide outside resolved recoil sector");
        }
        for _ in 0..32 {
            let mut impulse = Vector::default();
            for t in &terms {
                impulse += t.impulse(v)
            }
            let mid = (p0 + impulse * 0.5) * self.inverse_mass;
            if (mid - v).peak() <= 4. * f64::EPSILON * (1. + mid.peak()) {
                let mut iter = terms.iter();
                for lane in &mut self.passages {
                    for cell in lane.depth.iter_mut().filter(|cell| !cell.dark()) {
                        let r = iter.next().unwrap().ratio(mid);
                        for e in &mut cell.0 {
                            *e *= r
                        }
                    }
                }
                self.momentum += impulse;
                return Ok((self.passages.each_mut().map(Passage::pop), mid));
            }
            v = mid;
        }
        Err("guide contact did not settle")
    }
}
