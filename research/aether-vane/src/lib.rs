#![forbid(unsafe_code)]
//! There is no argument for the mouth to which light should return.
pub use aether_accord::{phase, Guide, Ray, Section, DARK, H, V};
pub mod bond;
pub mod service;
pub mod triangle;
pub use triangle::{Links, Triangle};

pub type Front = [Ray; 3];
pub const QUIET: Front = [DARK; 3];

/// Order even the floating point reduction independently of port names.
/// If the largest opposite pair ties, adding the small term to one of
/// them first can lose different bits on opposite sides of a power of two.
fn sum(mut x: [f64; 3]) -> f64 {
    for (i, j) in [(0, 1), (1, 2), (0, 1)] {
        if x[i].abs() > x[j].abs() {
            x.swap(i, j);
        }
    }
    if x[1] == -x[2] {
        x[0]
    } else {
        (x[0] + x[1]) + x[2]
    }
}

pub fn energy(x: Front) -> f64 {
    sum(x.map(Ray::energy))
}

/// Normalized waves. The projection and its complement have opposite
/// eigenvalues. Reflection and transmission share the same equation.
fn scatter(x: Front, w: [f64; 3]) -> Front {
    let d = sum(w.map(|v| v * v));
    let a: [_; 3] = std::array::from_fn(|i| (x[i] * w[i]).components());
    let center = Ray::from_components(std::array::from_fn(|k| sum(a.map(|v| v[k])) * (2. / d)));
    std::array::from_fn(|i| center * w[i] + -x[i])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vane {
    pub mouths: [Section; 3],
    gain: f64,
    width: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Passage {
    pub light: Front,
    pub heat: f64,
}

impl Passage {
    pub fn exported(self) -> f64 {
        energy(self.light) + self.heat
    }
}

impl Vane {
    pub fn new(gain: f64) -> Self {
        assert!(gain.is_finite());
        Self {
            mouths: [Section::default(); 3],
            gain,
            width: None,
        }
    }

    /// Control material with the same initial slope and bounded log weights.
    pub fn saturating(gain: f64, width: f64) -> Self {
        assert!(width.is_finite() && width > 0.);
        Self {
            width: Some(width),
            ..Self::new(gain)
        }
    }

    pub fn energy(&self) -> f64 {
        sum(self.mouths.map(Section::energy))
    }

    /// Subtracting the largest log weight keeps one weight exactly one.
    /// A common rescaling cancels. Zero gain still allows phase and tail drift.
    pub fn weights(&self) -> [f64; 3] {
        let log = self.mouths.map(|m| {
            let v = m.q * self.gain;
            match self.width {
                None => v,
                Some(width) => width * (v / width).tanh(),
            }
        });
        let top = log.into_iter().fold(f64::NEG_INFINITY, f64::max);
        log.map(|v| (v - top).exp())
    }

    /// First scatter at the old geometry, then pay for the displacement
    /// of each exit. No measurement of a difference or test for brightness.
    pub fn contact(&mut self, input: Front) -> Passage {
        let outgoing = scatter(input, self.weights());
        let mut losses = [0.; 3];
        let light = std::array::from_fn(|i| {
            let tap = self.mouths[i].pass(outgoing[i], DARK);
            losses[i] = tap.loss();
            tap.through
        });
        Passage {
            light,
            heat: sum(losses),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exchange_preserves_even_the_reduction_order_of_a_long_history() {
        for order in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let flip = |a: Front| order.map(|i| -a[i]);
            let mut a = Vane::new(1.);
            let mut b = a;
            for n in 1..=1024 {
                let x = [
                    phase(H + V, n as f64),
                    (H + V.turn(0.08)) * 0.75,
                    H.turn(0.03125) * (1. / n as f64),
                ];
                let old = a.energy() + energy(x);
                let u = a.contact(x);
                let v = b.contact(flip(x));
                assert_eq!(flip(u.light), v.light);
                assert_eq!(u.heat, v.heat);
                assert_eq!(a.energy(), b.energy());
                assert_eq!(order.map(|i| a.mouths[i].q), b.mouths.map(|m| m.q));
                assert!((old - a.energy() - u.exported()).abs() < 5e-14 * (1. + old));
            }
        }
    }

    #[test]
    fn a_power_of_two_cannot_lend_a_mouth_a_direction() {
        let epsilon = f64::EPSILON / 2.;
        for sign in [-1., 1.] {
            let tiny = sign * epsilon;
            for x in [
                [tiny, 1., -1.],
                [tiny, -1., 1.],
                [1., tiny, -1.],
                [-1., tiny, 1.],
                [1., -1., tiny],
                [-1., 1., tiny],
            ] {
                assert_eq!(sum(x), tiny);
            }
            let mut a = Vane::new(1.);
            let mut b = a;
            for n in 0..4096 {
                let [u, v, w] = if n == 0 {
                    [H * tiny, H, -H]
                } else {
                    [H, DARK, DARK]
                };
                let [x, y, z] = a.contact([u, v, w]).light;
                assert_eq!(b.contact([u, w, v]).light, [x, z, y]);
                let [x, y, z] = a.mouths;
                assert_eq!(b.mouths, [x, z, y]);
            }
        }
    }

    #[test]
    fn frozen_scatter_is_an_involution_with_a_symmetric_matrix() {
        for w in [[1.; 3], [0., 0.33, 1.], [1., 0.02, 0.7]] {
            let x = [H, V * 2., phase(H + V, 1.9)];
            let y = scatter(x, w);
            let back = scatter(y, w);
            let columns = [0, 1, 2].map(|i| {
                let mut u = QUIET;
                u[i] = H;
                scatter(u, w)
            });
            assert!((energy(x) - energy(y)).abs() < 1e-14);
            for i in 0..3 {
                assert!((back[i] + -x[i]).energy() < 1e-29);
                for j in 0..3 {
                    assert!((columns[i][j] + -columns[j][i]).energy() < 1e-30);
                }
            }
        }
    }
}
