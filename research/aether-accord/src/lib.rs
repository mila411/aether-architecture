#![forbid(unsafe_code)]
//! A moving optical section. No reference position, identifier or clock.
pub use aether_vigil::{optics::Guide, Pair, Ray, Witness, DARK, H, V, ZERO};
pub mod bench;
pub mod circuit;
pub mod register;
pub mod service;
pub use register::Accord;
pub mod eye;
pub mod junction;

pub const DIRECT: f64 = 1. / 256.;
pub const SIDE: f64 = 1. / 64.;
pub const RETAIN: f64 = 0.75;

/// Work is a rotation between the radial optical coordinate and momentum.
/// Eliminate the square root analytically. Darkness leaves p untouched.
fn push(x: Ray, p: &mut f64, coupling: f64) -> Ray {
    let e = x.energy();
    let t = coupling * coupling * e;
    let c = (1. - t) / (1. + t);
    let k = 2. * coupling / (1. + t);
    let outgoing = x * (c - k * *p);
    *p = c * *p + k * e;
    outgoing
}

pub fn phase(x: Ray, radians: f64) -> Ray {
    let (s, c) = radians.sin_cos();
    let rotate = |Pair(a, b): Pair| Pair(c * a - s * b, s * a + c * b);
    Ray(rotate(x.0), rotate(x.1))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Section {
    /// Free optical displacement. There is no spring to the origin.
    pub q: f64,
    pub p: f64,
    pub held: Ray,
}

#[derive(Clone, Copy, Debug)]
pub struct Passage {
    pub through: Ray,
    pub spent: Ray,
    pub heat: f64,
}
impl Passage {
    pub fn loss(self) -> f64 {
        self.spent.energy() + self.heat
    }
}

impl Section {
    pub fn energy(self) -> f64 {
        self.held.energy() + self.p * self.p
    }
    /// The same displacement alters both phase and the duration of the tail.
    pub fn coupling(self) -> f64 {
        0.25 + 0.125 * (self.q * 0.5).cos()
    }
    pub fn pass(&mut self, x: Ray, side: Ray) -> Passage {
        let spent = push(side, &mut self.p, SIDE);
        let signal = push(x, &mut self.p, DIRECT);
        let (now, held) = signal.mix(self.held, self.coupling());
        let through = phase(now, self.q);
        self.held = held;
        self.q += self.p;
        let heat = (1. - RETAIN * RETAIN) * self.p * self.p;
        self.p *= RETAIN;
        Passage {
            through,
            spent,
            heat,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn work_can_travel_either_way() {
        for speed in [-5., -0.25, 0., 0.25, 5.] {
            for light in [DARK, H, V.turn(1.), (H + V.turn(0.8)) * 20.] {
                let mut p = speed;
                let y = push(light, &mut p, SIDE);
                let e = light.energy() + speed * speed;
                assert!((e - y.energy() - p * p).abs() < 1e-14 * (1. + e));
                if light == DARK {
                    assert_eq!((y, p), (DARK, speed));
                } else if light == H {
                    assert_eq!(y.energy() > 1., speed < 0.);
                }
            }
        }
    }

    #[test]
    fn light_leaves_a_displacement_when_motion_has_died_away() {
        let mut s = Section::default();
        s.pass(H, DARK);
        for _ in 0..256 {
            s.pass(DARK, DARK);
        }
        assert!((s.q - 8. * DIRECT / (1. + DIRECT * DIRECT)).abs() < 1e-14);
        assert!(s.energy() < 1e-45);
        let t = s.q;
        s.pass(DARK, DARK);
        assert_eq!(s.q, t);
    }

    #[test]
    fn both_signed_components_cost_the_same() {
        let mut a = Section::default();
        let mut b = a;
        for i in 0..250 {
            let x = (V + H.turn(0.1 * i as f64)) * 0.4;
            let p = a.pass(x, V);
            let r = b.pass(-x, -V);
            assert_eq!((p.through, p.spent, p.heat), (-r.through, -r.spent, r.heat));
            assert_eq!((a.p, a.q, a.held), (b.p, b.q, -b.held));
        }
    }
}
