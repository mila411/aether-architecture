#![forbid(unsafe_code)]
//! Only motion survives a contact. The sheet never stores an aperture.
pub use aether_vane::{phase, Ray, DARK, H, V};
pub mod bench;
pub mod light;
pub mod sheet;
pub use sheet::{Boundary, Ledger, Sheet};

/// Two travelling amplitudes. In these units energy is v² + strain²,
/// with v = right + left and strain = right - left.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub right: f64,
    pub left: f64,
}
impl Motion {
    pub fn speed(self) -> f64 {
        self.right + self.left
    }
    pub fn energy(self) -> f64 {
        2. * (self.right * self.right + self.left * self.left)
    }
    pub fn reversed(self) -> Self {
        Self {
            right: -self.right,
            left: -self.left,
        }
    }
    pub fn reflected(self) -> Self {
        Self {
            right: self.left,
            left: self.right,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Medium {
    pub yield_speed: f64,
    /// Minimum transmitted power fraction. Zero gives an exact shutter.
    pub leak: f64,
    pub pressure: f64,
    pub spread: f64,
    pub drift: bool,
}
impl Default for Medium {
    fn default() -> Self {
        Self {
            yield_speed: 0.5,
            leak: 0.,
            pressure: 0.125,
            spread: 0.125,
            drift: true,
        }
    }
}

/// Incidence is from one face per contact. Face and carrier sign are distinct.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beam {
    pub ray: Ray,
    pub back: bool,
}
impl Beam {
    pub const OFF: Self = Self {
        ray: DARK,
        back: false,
    };
    pub fn new(ray: Ray, back: bool) -> Self {
        Self { ray, back }
    }
    pub fn reverse(self) -> Self {
        Self {
            back: !self.back,
            ..self
        }
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    pub through: Ray,
    pub reflected: Ray,
}
impl Exit {
    pub fn energy(self) -> f64 {
        self.through.energy() + self.reflected.energy()
    }
}

impl Medium {
    pub fn validate(self) {
        assert!(self.yield_speed > 0. && self.yield_speed.is_finite());
        assert!((0.0..=1.).contains(&self.leak));
        assert!(self.pressure >= 0. && self.pressure.is_finite());
        assert!((0.0..=0.5).contains(&self.spread));
    }
    /// Amplitude that encounters the material. The unopposed part crosses.
    fn obstructed(self, v: f64) -> f64 {
        let opaque = (1. - self.leak).sqrt();
        if v.abs() <= self.yield_speed {
            opaque
        } else {
            opaque * (self.yield_speed / v.abs())
        }
    }
    /// Instantaneous transmission of energy. This is a diagnostic, never a latch.
    pub fn transmission(self, m: Motion) -> f64 {
        let a = self.obstructed(m.speed());
        1. - a * a
    }
    pub fn expose(self, m: &mut Motion, x: Beam) -> Exit {
        let v = m.speed();
        let r = self.obstructed(v);
        let incident = x.ray * r;
        let e = incident.energy();
        let a = if x.back {
            -self.pressure
        } else {
            self.pressure
        };
        let t = a * a * e;
        let c = (1. - t) / (1. + t);
        let k = 2. * a / (1. + t);
        // The blocked amplitude pays the velocity kick. Strain is unchanged.
        let half = 0.5 * k * e * (1. - a * v);
        m.right += half;
        m.left += half;
        Exit {
            through: x.ray * (1. - r * r).sqrt(),
            reflected: incident * (c - k * v),
        }
    }
    /// Symmetric spatial averaging of one characteristic after transport.
    pub fn smooth(self, a: Motion, b: Motion, c: Motion) -> Motion {
        let g = |x: f64, y: f64, z: f64| (1. - 2. * self.spread) * y + self.spread * (x + z);
        Motion {
            right: g(a.right, b.right, c.right),
            left: g(a.left, b.left, c.left),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_can_pay_light_back_and_is_the_only_store() {
        assert_eq!(
            std::mem::size_of::<Motion>(),
            2 * std::mem::size_of::<f64>()
        );
        let air = Medium::default();
        for p in [-3., -0.5, 0., 0.2, 0.5, 1., 3.] {
            for beam in [H, V, phase(H + V, 0.321) * 2., DARK] {
                let mut m = Motion { right: p, left: 0. };
                let mut other = m.reversed();
                let x = Beam::new(beam, false);
                let e = m.energy() + beam.energy();
                let through = air.transmission(m) * beam.energy();
                let y = air.expose(&mut m, x);
                assert_eq!(y, air.expose(&mut other, x.reverse()));
                assert_eq!(m, other.reversed());
                assert!((through - y.through.energy()).abs() < 1e-14);
                assert!((e - m.energy() - y.energy()).abs() < 2e-14);
                if p == -3. && beam == H {
                    assert!(y.energy() > 1.);
                }
            }
        }
    }
    #[test]
    fn storage_is_not_an_opening() {
        let m = Motion {
            right: 3.,
            left: -3.,
        };
        assert!(m.energy() > 0.);
        assert_eq!(Medium::default().transmission(m), 0.);
    }
}
