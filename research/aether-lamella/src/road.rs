//! A and B from the old level road. The default keeps the old source
//! bit for bit. The optional compliant shoes use the same return map as C.
use super::{Map, Result};
use aether_trestle::{Contact, Exchange, Mount, Site};

#[derive(Clone, Debug)]
pub(crate) struct Support {
    pub site: Site,
    mount: Mount,
    old: Contact,
    z: [f64; 3],
    h: f64,
    c: f64,
    e: [f64; 2],
    d: [f64; 3],
    total: f64,
    law: Map,
}
impl Support {
    pub fn new(m: Mount, z: [f64; 3], rate: usize, c: f64) -> Result<Self> {
        let old = Contact::new(m, z, rate)?;
        let h = 1. / rate as f64;
        let d = [0, 1, 2].map(|i| m.masses()[i] + 0.5 * h * z[i]);
        let total = d.iter().sum::<f64>();
        let k = m.pair;
        let diag =
            [0, 1].map(|i| d[i] * (d[1 - i] + d[2]) / total + 0.5 * h * h * (k.spring[i] + k.link));
        let b = -d[0] * d[1] / total - 0.5 * h * h * k.link;
        // The middle coordinate is uncoupled and has zero right hand side.
        let law = Map::new(
            [[diag[0], 0., b], [0., 1., 0.], [b, 0., diag[1]]],
            [c; 2],
            k.drag,
            h,
        );
        Ok(Self {
            site: Site::default(),
            mount: m,
            old,
            z,
            h,
            c,
            e: [0.; 2],
            d,
            total,
            law,
        })
    }
    pub fn mass(&self) -> f64 {
        self.mount.mass()
    }
    pub fn momentum(&self) -> f64 {
        self.mount.momentum(self.site)
    }
    pub fn energy(&self) -> f64 {
        self.mount.energy(self.site)
            + if self.c == 0. {
                0.
            } else {
                0.5 * self.e.iter().map(|x| x * x).sum::<f64>() / self.c
            }
    }
    pub fn remaining(&self, u: f64) -> f64 {
        let y = if self.mount.admissible(self.site.y) {
            self.site.y
        } else {
            [0.; 2]
        };
        let f = self.mount.pair.strain(y);
        let mut r = self.mount.offset_energy(self.site, y, u);
        if self.c > 0. {
            for (e, k) in self.e.into_iter().zip(f) {
                r += 0.5 * (e + self.c * k).powi(2) / self.c;
            }
        }
        r
    }
    pub fn advance(&mut self, a: [f64; 3]) -> Result<Exchange> {
        if self.c == 0. {
            return Ok(self.old.advance(&mut self.site, a));
        }
        let (old, h, m) = (self.site, self.h, self.mount);
        let mass = m.masses();
        let before = self.energy();
        let u = old.v[2];
        let p = [0, 1, 2].map(|i| mass[i] * (old.v[i] - u) + h * self.z[i] * (a[i] - 0.5 * u));
        let total = p.iter().sum::<f64>();
        let f = m.pair.strain(old.y);
        let b = [0, 1].map(|i| p[i] - self.d[i] * total / self.total - h * f[i]);
        let step = self.law.solve([b[0], 0., b[1]], self.e.map(|x| x / h));
        let w = [step.w[0], step.w[2]];
        let v = u + (total - self.d[0] * w[0] - self.d[1] * w[1]) / self.total;
        self.site.v = [v + w[0], v + w[1], v];
        let mid = m.pair.strain([0, 1].map(|i| old.y[i] + 0.5 * h * w[i]));
        let mut e = Exchange {
            relative: w,
            dry_push: step.j,
            ..Exchange::default()
        };
        for i in 0..2 {
            self.site.y[i] += h * w[i];
            let t = self.e[i] + h * w[i];
            let next = if step.sliding[i] {
                self.c * step.j[i] / h
            } else {
                t
            };
            if (next - self.c * step.j[i] / h).abs() > 1e-15 || (t - next) * step.j[i] < -1e-26 {
                return Err("source shoe");
            }
            e.dry += m.pair.drag[i] * (t - next).abs();
            e.numerical += 0.5 * (next - self.e[i]).powi(2) / self.c;
            e.spring_push[i] = h * mid[i];
            self.e[i] = next;
        }
        for i in 0..3 {
            let dv = self.site.v[i] - old.v[i];
            let out = if self.z[i] > 0. {
                0.5 * self.site.v[i]
            } else {
                0.
            };
            let push = h * self.z[i] * (a[i] - out);
            let local = if i == 2 {
                e.push()
            } else {
                -step.j[i] - e.spring_push[i]
            };
            e.force_error = e.force_error.max((push + local - mass[i] * dv).abs());
            e.numerical += 0.5 * mass[i] * dv * dv;
            e.out[i] = out;
            e.flux += h * self.z[i] * (a[i] * a[i] - out * out);
            e.slip += h * self.z[i] * (a[i] - out).powi(2);
        }
        e.error = self.energy() - before + e.loss() - e.flux;
        Ok(e)
    }
}
