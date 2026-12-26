//! The force law on one end. The state and input signatures contain
//! no remote position, medium time, observer, job or arrival label.
use super::{Pair, Result, Side};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bearing {
    pub plane: Pair,
    /// Independent transverse bridge coordinate at the divider.
    /// At the twist, use R(beta) plane instead.
    pub near: Pair,
    pub angle: f64,
    pub rate: f64,
    pub slide: f64,
}

impl Bearing {
    pub(super) fn add(self, d: Self, h: f64) -> Self {
        Self {
            plane: self.plane + d.plane * h,
            near: self.near + d.near * h,
            angle: self.angle + d.angle * h,
            rate: self.rate + d.rate * h,
            slide: self.slide + d.slide * h,
        }
    }
    pub(super) fn delta(self, b: Self) -> f64 {
        (self.plane - b.plane)
            .norm2()
            .max((self.near - b.near).norm2())
            .max((self.slide - b.slide).powi(2))
            .max((self.rate - b.rate).powi(2))
            .max((self.angle - b.angle).powi(2))
    }
    pub fn kinetic(self, inverse: f64) -> f64 {
        if inverse == 0. {
            0.
        } else {
            0.5 * self.rate.powi(2) / inverse
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct End {
    pub side: Side,
    pub u: f64,
    pub length: f64,
    pub start: f64,
    pub mobility: f64,
    pub inverse: f64,
    pub brake: f64,
    // h=1 switches both optical brakes off.
    pub h: f64,
    pub scale: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Account {
    pub incident: f64,
    pub reflected: f64,
    pub slide: f64,
    pub optical: f64,
    pub rotational: f64,
    pub outgoing: Pair,
    pub travel: [Pair; 2],
    pub cross: f64,
}

impl Account {
    pub(super) fn collect(&mut self, r: Self, h: f64) {
        self.incident += r.incident * h;
        self.reflected += r.reflected * h;
        self.slide += r.slide * h;
        self.optical += r.optical * h;
        self.rotational += r.rotational * h;
        self.outgoing = self.outgoing + r.outgoing * h;
        for (v, d) in self.travel.iter_mut().zip(r.travel) {
            *v = *v + d * h;
        }
        self.cross += r.cross * h;
    }
    pub fn spent(self, u: f64) -> f64 {
        (1. + u) * self.reflected + self.slide + self.rotational
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rate {
    pub change: Bearing,
    pub account: Account,
    pub road: Pair,
    pub error: f64,
}
impl End {
    pub fn launch(self, t: f64, b: Bearing) -> f64 {
        t - self.start - (self.length + b.slide) / (1. - self.u)
    }
    // For a plain slide use the stable quadratic root. For a
    // pressure-sensitive brake solve the local forces directly.
    fn retreat(self, e: Pair, d0: Pair, eta: f64) -> Result<(f64, f64)> {
        let (m, u, h) = (self.mobility, self.u, self.h);
        let i = e.norm2();
        if m == 0. || (i == 0. && d0.norm2() == 0.) {
            return Ok((0., 0.));
        }
        if h != 1. {
            let beta = h.max(1.);
            let pressure = |w: f64| {
                let k = 1. - w / (1. - u);
                let p = k * i / (1. - u);
                let d = d0 - e * (eta * k);
                let r = d.norm2() / (1. + u + w);
                // The brake takes the pressures and the speed in
                // its own units. The two gains are material constants.
                let z = w / self.scale;
                let extra = (1. - 1. / beta) * p + (1. - h * (1. + z) / (beta * (1. + h * z))) * r;
                (p + r - extra - w / m, extra)
            };
            if pressure(1. - u).0 >= 0. {
                return Err("supercritical optical resistance");
            }
            let (mut l, mut r) = (0., 1. - u);
            for _ in 0..56 {
                let w = (l + r) * 0.5;
                if pressure(w).0 > 0. {
                    l = w
                } else {
                    r = w
                }
            }
            let w = 0.5 * (l + r);
            return Ok((w, pressure(w).1));
        }
        // d = d0 - eta (1-q) e. Solve for q, the fractional take-up
        // of the outgoing ray coordinate, including its effect on d.
        let k = (1. - u) / (1. + u);
        let j = m / (1. - u).powi(2);
        let d = d0 - e * eta;
        let a = k * (1. + j * (1. - eta * eta) * i);
        let b = 1. + j * ((1. - k) * i - 2. * k * eta * d.dot(e));
        let z = j * (i + k * d.norm2());
        let root = (b * b + 4. * a * z).sqrt();
        let q = if b >= 0. {
            2. * z / (b + root)
        } else {
            (root - b) / (2. * a)
        };
        if !(0.0..1.).contains(&q) || j * k * d0.norm2() >= 1. + k {
            return Err("no subsonic slide");
        }
        Ok((q * (1. - u), 0.))
    }
    pub fn respond(self, s: Bearing, launch: Pair, arriving: Pair, width: f64) -> Result<Rate> {
        let f = launch * (1. / (1. - self.u));
        // Use the finite chord of the rotating constraint in both
        // directions. Its transpose supplies the force and the torque.
        let half = 0.5 * width * s.rate;
        let (sine, c) = half.sin_cos();
        let sinc = if half == 0. { 1. } else { sine / half };
        let j = s.rate * sinc;
        let denom = 1. + c * c;
        let x = s.plane;
        let eta = sine * sine / denom;
        let d0 = match self.side {
            Side::Left => s.near * (c * j),
            Side::Right => x.turn() * (c * j) - arriving.rotate(-s.angle) * (2. * c),
        } * (1. / denom);
        let (w, extra) = self.retreat(launch, d0, eta)?;
        let v = self.u + w;
        let a = f * (1. - v);
        let d = d0 - a * eta;
        let (road, near, torque, ports) = match self.side {
            Side::Left => {
                let b = (arriving * (sine * sine) + x * (c * j)) * (1. / denom);
                let h = (a - d) * c + s.near * j;
                let k = (arriving + b) * c - x * j;
                let (sin, cos) = s.angle.sin_cos();
                (
                    b,
                    arriving + b,
                    sinc * (x.dot(k) - s.near.dot(h)),
                    [h * cos + k * sin, k * cos - h * sin],
                )
            }
            Side::Right => {
                let y = x.rotate(s.angle);
                let l = ((a - d) * c + x.turn() * j).rotate(s.angle) - arriving;
                (l, Pair::ZERO, -sinc * y.area(l - arriving), [Pair::ZERO; 2])
            }
        };
        let outgoing = Pair(ports[0].norm2(), ports[1].norm2());
        let incident = (1. - v) * f.norm2();
        let reflected = d.norm2() / (1. + v);
        let account = Account {
            incident,
            reflected,
            slide: w * (incident + reflected),
            optical: w * extra,
            rotational: self.brake * s.rate.powi(2),
            outgoing,
            travel: ports,
            cross: ports[0].dot(ports[1]),
        };
        let change = Bearing {
            plane: a - d,
            near,
            angle: s.rate,
            rate: self.inverse * (torque - self.brake * s.rate),
            slide: w,
        };
        let error = ((1. - self.u) * incident + arriving.norm2()
            - account.spent(self.u)
            - road.norm2()
            - if self.inverse == 0. {
                0.
            } else {
                s.rate * change.rate / self.inverse
            }
            - outgoing.sum())
        .abs();
        if !error.is_finite() || !change.rate.is_finite() || extra < -1e-12 {
            return Err("invalid contact balance");
        }
        Ok(Rate {
            change,
            account,
            road,
            error,
        })
    }
}
