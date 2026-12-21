//! A deliberately poor allocation service. One whole unit of escaping
//! light at the free mouth can pay for one irreversible effect.
//! All free light is captured, including surplus and sub-unit exposures.
use crate::*;

pub const PRICE: f64 = 1.;

pub fn effect(exit: Ray) -> bool {
    exit.energy() >= PRICE
}

/// The harness numbers mouths by the vertex at the other end. Present the
/// exterior first to each local service. This permutation is its own inverse.
pub fn local(mut x: Front, here: usize) -> Front {
    x.swap(0, here);
    x
}

/// An explicitly external experiment. No address or time reaches a junction.
#[derive(Clone, Copy, Debug)]
pub struct Supply {
    pub amplitude: f64,
    pub lag: usize,
    pub offer: f64,
}
pub const WINDOW: usize = 64;
impl Supply {
    pub fn start(self) -> usize {
        self.lag + 129
    }
    pub fn preparation(self, n: usize) -> Front {
        let mut x = QUIET;
        if n == 0 {
            x[1] = H * self.amplitude;
        }
        if n == self.lag {
            x[2] = H * self.amplitude;
        }
        x
    }
    pub fn request(self) -> Front {
        [H * self.offer, DARK, DARK]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_symmetric_preparation_cannot_allocate_a_single_effect() {
        let s = Supply {
            amplitude: 0.,
            lag: 0,
            offer: 4.,
        };
        let mut t = Triangle::new(-1., [2; 3]);
        let mut paid = 0;
        for n in 0..WINDOW {
            let [_, a, b] = t.contact(if n == 0 { s.request() } else { QUIET }).light;
            assert_eq!(a, b);
            paid += usize::from(effect(a)) + usize::from(effect(b));
        }
        assert!(paid >= 2);
    }
}
