//! Two spring loads and friction reactions, applied in pairs against
//! the same finite foot. Eliminate the foot speed before solving the
//! two coupled dry contacts. Nothing here reads an absolute position.
use aether_felt::Shoe;
use aether_harp::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mount {
    pub pair: Shoe,
    pub foot: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Site {
    /// Spring elongations relative to the foot.
    pub y: [f64; 2],
    /// For laboratory reconstruction only.
    pub origin: f64,
    /// Absolute velocities, hand, second mass and foot.
    pub v: [f64; 3],
}
impl Site {
    pub fn gap(self) -> f64 {
        self.y[0] - self.y[1]
    }
    pub fn sliding(self) -> bool {
        self.v[0] != self.v[2] || self.v[1] != self.v[2]
    }
}
impl Mount {
    pub fn masses(self) -> [f64; 3] {
        [self.pair.mass[0], self.pair.mass[1], self.foot]
    }
    pub fn mass(self) -> f64 {
        self.pair.mass[0] + self.pair.mass[1] + self.foot
    }
    pub fn energy(self, s: Site) -> f64 {
        self.offset_energy(s, [0.; 2], 0.)
    }
    pub fn offset_energy(self, s: Site, z: [f64; 2], u: f64) -> f64 {
        let x = [s.y[0] - z[0], s.y[1] - z[1]];
        let d = self.pair;
        0.5 * (self
            .masses()
            .iter()
            .zip(s.v)
            .map(|(m, v)| m * (v - u).powi(2))
            .sum::<f64>()
            + d.spring[0] * x[0].powi(2)
            + d.spring[1] * x[1].powi(2)
            + d.link * (x[0] - x[1]).powi(2))
    }
    pub fn momentum(self, s: Site) -> f64 {
        self.masses().iter().zip(s.v).map(|(m, v)| m * v).sum()
    }
    pub fn admissible(self, y: [f64; 2]) -> bool {
        self.pair
            .strain(y)
            .iter()
            .zip(self.pair.drag)
            .all(|(f, b)| f.abs() <= b)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Exchange {
    pub out: [f64; 3],
    pub relative: [f64; 2],
    /// Signed impulses on the foot from dry contact and spring, separately.
    pub dry_push: [f64; 2],
    pub spring_push: [f64; 2],
    pub dry: f64,
    pub slip: f64,
    pub numerical: f64,
    pub flux: f64,
    pub error: f64,
    pub force_error: f64,
}
impl Exchange {
    pub fn push(&self) -> f64 {
        self.dry_push[0] + self.dry_push[1] + self.spring_push[0] + self.spring_push[1]
    }
    pub fn loss(&self) -> f64 {
        self.dry + self.slip + self.numerical
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub(crate) mount: Mount,
    z: [f64; 3],
    h: f64,
    d: [f64; 3],
    total: f64,
    diag: [f64; 2],
    cross: f64,
    cap: [f64; 2],
}
impl Contact {
    /// Zero impedance disconnects a port. All other contacts have slip
    /// resistance equal to the local line impedance.
    pub fn new(mount: Mount, z: [f64; 3], rate: usize) -> Result<Self> {
        let m = mount.masses();
        let p = mount.pair;
        if !(64..=16384).contains(&rate)
            || m.iter().any(|x| !(0.001..=65536.).contains(x))
            || z.iter().any(|x| !(0. ..=256.).contains(x))
            || p.drag.iter().any(|x| !(0. ..=1.).contains(x))
            || p.spring.iter().any(|x| !(0.001..=65536.).contains(x))
            || !(0. ..=65536.).contains(&p.link)
        {
            return Err("invalid mass, rate, resistance or stiffness");
        }
        let h = 1. / rate as f64;
        if (0..2).any(|i| h * h * (p.spring[i] + 2. * p.link) > m[i])
            || h * h * (p.spring[0] + p.spring[1]) > m[2]
        {
            return Err("unresolved spring");
        }
        let d = [0, 1, 2].map(|i| m[i] + 0.5 * h * z[i]);
        let total = d[0] + d[1] + d[2];
        let diag =
            [0, 1].map(|i| d[i] * (d[1 - i] + d[2]) / total + 0.5 * h * h * (p.spring[i] + p.link));
        let cross = d[0] * d[1] / total + 0.5 * h * h * p.link;
        Ok(Self {
            mount,
            z,
            h,
            d,
            total,
            diag,
            cross,
            cap: p.drag.map(|f| h * f),
        })
    }
    // The Schur complement is SPD with off-diagonal -c. Minimise
    // on each stationary face, then use both one-sided residuals to
    // select the sliding quadrant. There is no zero-velocity tolerance.
    fn relative(self, p: [f64; 2]) -> [f64; 2] {
        let [a, b] = self.diag;
        let c = self.cross;
        let [l, r] = self.cap;
        let x = (p[0] - p[0].clamp(-l, l)) / a;
        let py = p[1] + c * x;
        if py.abs() <= r {
            return [x, 0.];
        }
        let y = (p[1] - p[1].clamp(-r, r)) / b;
        let px = p[0] + c * y;
        if px.abs() <= l {
            return [0., y];
        }
        let u = p[0] - l.copysign(px);
        let v = p[1] - r.copysign(py);
        let det = a * b - c * c;
        [(b * u + c * v) / det, (a * v + c * u) / det]
    }
    pub fn advance(&self, s: &mut Site, a: [f64; 3]) -> Exchange {
        let m = self.mount.masses();
        let h = self.h;
        let d = self.d;
        let old = *s;
        let pair = self.mount.pair;
        // Use the previous foot velocity as a common offset. Under a
        // boost U every incident velocity characteristic gains U/2.
        let u = old.v[2];
        let p = [0, 1, 2].map(|i| m[i] * (old.v[i] - u) + h * self.z[i] * (a[i] - 0.5 * u));
        let p_sum = p[0] + p[1] + p[2];
        let load = pair.strain(old.y);
        let w = self.relative([0, 1].map(|i| p[i] - d[i] * (p_sum / self.total) - h * load[i]));
        let t = u + (p_sum - (d[0] * w[0] + d[1] * w[1])) / self.total;
        s.v = [t + w[0], t + w[1], t];
        s.origin += h * t;
        let mid = [0, 1].map(|i| old.y[i] + 0.5 * h * w[i]);
        let k = pair.strain(mid);
        let mut ex = Exchange {
            relative: w,
            ..Exchange::default()
        };
        for i in 0..3 {
            let v = s.v[i];
            let dv = v - old.v[i];
            let z = self.z[i];
            let b = if z == 0. { 0. } else { v * 0.5 };
            ex.out[i] = b;
            ex.numerical += 0.5 * m[i] * dv * dv;
            ex.flux += h * z * (a[i] * a[i] - b * b);
            ex.slip += h * z * (a[i] - b).powi(2);
            let impulse = h * z * (a[i] - b) - m[i] * dv;
            let residual = if i < 2 {
                s.y[i] += h * w[i];
                ex.spring_push[i] = h * pair.spring[i] * mid[i];
                let need = impulse - h * k[i];
                let cap = self.cap[i];
                let f = if w[i] == 0. {
                    need.clamp(-cap, cap)
                } else {
                    cap.copysign(w[i])
                };
                ex.dry_push[i] = f;
                ex.dry += f * w[i];
                need - f
            } else {
                impulse + ex.push()
            };
            ex.force_error = ex.force_error.max(residual.abs());
        }
        ex.error = self.mount.energy(*s) - self.mount.energy(old) + ex.loss() - ex.flux;
        ex
    }
}
