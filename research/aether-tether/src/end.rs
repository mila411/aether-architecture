//! Moving termination of a string. A finite dashpot lets the end and
//! the receiver move at different speeds. Their displacements need not
//! coincide when the bench separates the two states on a copy.
use aether_witness::Motion;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Mobile,
    Ringing,
    Matched,
    Fixed,
    /// Lock the mass while retaining the same viscous joint.
    Pinned,
    Free,
}

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub mass: f64,
    pub stiffness: f64,
    /// G/(G+Z) where G is the slip resistance. A value of one
    /// locks both velocities and is used for an analytical check.
    pub grip: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Contact {
    pub outgoing: f64,
    pub slip: f64,
    pub seat: f64,
    pub averaging: f64,
    pub heat_sink: f64,
    pub force_impulse: f64,
    pub support: f64,
    pub residual: f64,
    pub impulse_error: f64,
}
impl Contact {
    pub fn heat(self) -> f64 {
        self.slip + self.seat + self.averaging + self.heat_sink
    }
}

impl Spring {
    // A discrete gradient of k y^2/2. Acceleration is driven by the
    // incident characteristic a and by the velocity of this same mass.
    fn drift(self, x: Motion, z: f64, h: f64, a: f64) -> (f64, Motion) {
        let g = z * self.grip;
        let s = (2. * self.mass * x.v + h * (2. * g * a - self.stiffness * x.x))
            / (2. * self.mass + h * g + 0.5 * self.stiffness * h * h);
        (
            s,
            Motion {
                x: x.x + h * s,
                v: 2. * s - x.v,
            },
        )
    }
    pub(crate) fn step(self, x: &mut Motion, z: f64, h: f64, a: f64, end: End) -> Contact {
        let mut c = Contact::default();
        let before = *x;
        let k = self.stiffness;
        let m = self.mass;
        let g = self.grip;
        match end {
            End::Fixed => {
                c.outgoing = -a;
                c.support = 2. * z * h * a
            }
            End::Pinned => {
                c.outgoing = (1. - 2. * g) * a;
                c.support = 2. * z * h * g * a;
                c.slip = 4. * h * z * g * (1. - g) * a * a;
            }
            End::Free => c.outgoing = a,
            End::Matched => {
                c.heat_sink = h * z * a * a;
                c.support = h * z * a
            }
            End::Mobile | End::Ringing => {
                let (mut s, next) = self.drift(before, z, h, a);
                let mut dt = h;
                let seat = end == End::Mobile
                    && a == 0.
                    && before.x != 0.
                    && (next.x == 0. || next.x.is_sign_positive() != before.x.is_sign_positive());
                if seat {
                    // First free passage through the natural length. The
                    // stop spends the remaining kinetic energy locally.
                    let (mut lo, mut hi) = (0., h);
                    for _ in 0..56 {
                        let t = 0.5 * (lo + hi);
                        let y = self.drift(before, z, t, a).1.x;
                        if y == 0. || y.is_sign_positive() != before.x.is_sign_positive() {
                            hi = t
                        } else {
                            lo = t
                        }
                    }
                    dt = hi;
                    s = -before.x / dt;
                    let v = 2. * s - before.v;
                    c.seat = 0.5 * m * v * v;
                    c.support = m * v;
                    *x = Motion::default();
                } else {
                    *x = next
                }
                let b = (1. - 2. * g) * a + g * s;
                c.outgoing = b * (dt / h);
                c.slip = dt * z * g * (1. - g) * (2. * a - s).powi(2);
                // After arrest there is no incident field. Store the
                // cell average of the short pulse and charge its variance.
                c.averaging = dt * z * b * b * (1. - dt / h);
                c.support += 0.5 * k * dt * (before.x + x.x);
            }
        }
        c.force_impulse = h * z * (a - c.outgoing);
        c.residual = x.energy(m, k) - before.energy(m, k) + c.heat()
            - h * z * (a * a - c.outgoing * c.outgoing);
        c.impulse_error = m * (x.v - before.v) + c.support - c.force_impulse;
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tuned_receiver_delays_and_reverses_two_cells() {
        // Exact binary control with no dry stop. The two internal
        // coordinates act as two stages of a travelling field.
        let (h, z) = (1. / 64., 8.);
        let d = Spring {
            mass: z * h / 4.,
            stiffness: z / h,
            grip: 1.,
        };
        let mut y = Motion::default();
        let a = [1., 0.25, -0.125, 0., -1., 0., 0.];
        for (i, w) in a.into_iter().enumerate() {
            let c = d.step(&mut y, z, h, w, End::Ringing);
            assert_eq!(c.outgoing, if i < 2 { 0. } else { -a[i - 2] });
            assert_eq!(y.x / (2. * h) + y.v / 4., w);
            assert_eq!(
                y.x / (2. * h) - y.v / 4.,
                if i == 0 { 0. } else { a[i - 1] }
            );
            assert_eq!((c.residual, c.impulse_error, c.heat()), (0., 0., 0.));
        }
        assert_eq!(y, Motion::default());
    }
}
