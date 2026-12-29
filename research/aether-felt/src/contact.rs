//! A fixed pair of sprung masses. Static friction is a bounded force,
//! including at zero slip. It never asks for the presence of a wave.
use aether_harp::Result;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shoe {
    /// Body first, then the shoe. Stiffness is measured to the frame.
    pub mass: [f64; 2],
    pub spring: [f64; 2],
    pub drag: [f64; 2],
    pub link: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct State {
    pub x: [f64; 2],
    pub v: [f64; 2],
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Flow {
    pub out: [f64; 2],
    pub friction: [f64; 2],
    pub dry: f64,
    pub slip: f64,
    /// The velocity increment costs kinetic energy in this discretisation.
    /// It is never credited to the thermal bath.
    pub numerical: f64,
    pub support: f64,
    pub residual: f64,
    pub impulse_error: f64,
    pub link_work: f64,
}
impl Flow {
    pub fn heat(&self) -> f64 {
        self.dry + self.slip
    }
}

impl Shoe {
    pub(crate) fn check(self, h: f64) -> Result<()> {
        if !(0.001..=65536.).contains(&self.link) {
            return Err("invalid coupling");
        }
        for i in 0..2 {
            if !(0.001..=256.).contains(&self.mass[i])
                || !(0.001..=65536.).contains(&self.spring[i])
                || !(0. ..=1.).contains(&self.drag[i])
                || h * h * (self.spring[i] + 2. * self.link) > self.mass[i]
            {
                return Err("invalid or unresolved catch");
            }
        }
        Ok(())
    }
    pub fn energy(self, y: State) -> f64 {
        0.5 * (self.link * (y.x[0] - y.x[1]).powi(2)
            + self.spring[0] * y.x[0].powi(2)
            + self.spring[1] * y.x[1].powi(2)
            + self.mass[0] * y.v[0].powi(2)
            + self.mass[1] * y.v[1].powi(2))
    }
    /// Elastic load at each dry contact.
    pub fn strain(self, x: [f64; 2]) -> [f64; 2] {
        let f = self.link * (x[0] - x[1]);
        [self.spring[0] * x[0] + f, self.spring[1] * x[1] - f]
    }
    pub fn holds(self, y: State) -> bool {
        let load = self.strain(y.x);
        y.v == [0.; 2] && load[0].abs() <= self.drag[0] && load[1].abs() <= self.drag[1]
    }
    /// Largest readable offset that any static friction forces could hold.
    pub fn static_limit(self) -> f64 {
        let [k, l] = self.spring;
        ((l + self.link) * self.drag[0] + self.link * self.drag[1]) / (k * l + self.link * (k + l))
    }
    /// Minimum work required to move the body one unit, times two.
    pub fn stiffness(self) -> f64 {
        self.spring[0] + self.link * self.spring[1] / (self.link + self.spring[1])
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Port {
    shoe: Shoe,
    z: [f64; 2],
    h: f64,
    diagonal: [f64; 2],
    cross: f64,
    bound: [f64; 2],
}

fn shrink(p: f64, limit: f64) -> f64 {
    p - p.clamp(-limit, limit)
}

impl Port {
    pub fn new(d: Shoe, z: [f64; 2], h: f64) -> Result<Self> {
        d.check(h)?;
        let diagonal = [0, 1].map(|i| d.mass[i] + 0.5 * h * (z[i] + h * (d.spring[i] + d.link)));
        Ok(Self {
            shoe: d,
            z,
            h,
            diagonal,
            cross: 0.5 * h * h * d.link,
            bound: d.drag.map(|f| h * f),
        })
    }
    // Solve the positive definite 2x2 inclusion in the *two* new
    // velocities. First test the two possible stationary faces. If
    // neither is admissible, the two remaining residuals fix the signs.
    fn rates(&self, p: [f64; 2]) -> [f64; 2] {
        let [a, b] = self.diagonal;
        let c = self.cross;
        let [l, r] = self.bound;
        let x = shrink(p[0], l) / a;
        let py = p[1] + c * x;
        if py.abs() <= r {
            return [x, 0.];
        }
        let y = shrink(p[1], r) / b;
        let px = p[0] + c * y;
        if px.abs() <= l {
            return [0., y];
        }
        let u = p[0] - l.copysign(px);
        let v = p[1] - r.copysign(py);
        let det = a * b - c * c;
        [(b * u + c * v) / det, (a * v + c * u) / det]
    }

    pub fn step(&self, y: &mut State, incoming: [f64; 2]) -> Flow {
        let d = self.shoe;
        let h = self.h;
        let old = *y;
        let load = d.strain(old.x);
        let p = [0, 1].map(|i| d.mass[i] * old.v[i] + h * (self.z[i] * incoming[i] - load[i]));
        let v = self.rates(p);
        let mid = [0, 1].map(|i| old.x[i] + 0.5 * h * v[i]);
        let tension = d.strain(mid);
        let mut f = Flow::default();
        let mut input = 0.;
        for i in 0..2 {
            let a = incoming[i];
            let z = self.z[i];
            let dv = v[i] - old.v[i];
            let b = 0.5 * v[i];
            let impulse = h * z * (a - b);
            let remaining = impulse - h * tension[i] - d.mass[i] * dv;
            // Friction opposes velocity. At rest it supplies only the
            // required impulse within its local cone.
            let dry = if v[i] > 0. {
                self.bound[i]
            } else if v[i] < 0. {
                -self.bound[i]
            } else {
                remaining.clamp(-self.bound[i], self.bound[i])
            };
            f.friction[i] = dry;
            f.dry += dry * v[i];
            f.slip += h * z * (a - b).powi(2);
            f.numerical += 0.5 * d.mass[i] * dv * dv;
            f.support += dry + h * d.spring[i] * mid[i];
            f.impulse_error = f.impulse_error.max((remaining - dry).abs());
            f.out[i] = b;
            input += h * z * (a * a - b * b);
            y.v[i] = v[i];
            y.x[i] += h * v[i];
        }
        f.link_work = h * d.link * (mid[0] - mid[1]) * v[1];
        f.residual = d.energy(*y) - d.energy(old) + f.heat() + f.numerical - input;
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_faces_obey_both_force_balances_and_the_dry_graph() {
        let h = 1. / 256.;
        let mut counts = [0; 9];
        for name in ["hold", "pair", "shed"] {
            let d = crate::setups::setup(name).unwrap().sites[1];
            let port = Port::new(d, [8., 8.], h).unwrap();
            for i in -7..=7 {
                for j in -7..=7 {
                    let mut y = State::default();
                    let a = [i as f64 * d.drag[0] / 16., j as f64 * d.drag[1] / 16.];
                    let s = port.step(&mut y, a);
                    let mut index = 0;
                    for k in 0..2 {
                        let v = y.v[k];
                        let friction = s.friction[k];
                        let radius = d.drag[k] * h;
                        assert!(friction.abs() <= radius);
                        if v != 0. {
                            assert_eq!(friction, radius.copysign(v))
                        }
                        index = 3 * index + if v > 0. { 2 } else { usize::from(v == 0.) };
                    }
                    counts[index] += 1;
                    assert!(s.residual.abs() < 1e-22 && s.impulse_error < 1e-19);
                }
            }
        }
        assert!(counts.iter().all(|&n| n > 0));
    }

    #[test]
    fn being_still_cannot_certify_an_overloaded_pad() {
        let d = crate::setups::setup("shed").unwrap().sites[1];
        let mut y = State {
            x: [2. * d.static_limit(), 0.],
            v: [0.; 2],
        };
        assert!(!d.holds(y));
        let s = Port::new(d, [8., 8.], 1. / 256.)
            .unwrap()
            .step(&mut y, [0.; 2]);
        assert!(y.v[0] < 0. && s.heat() > 0.);
    }
}
