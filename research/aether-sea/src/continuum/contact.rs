//! Contact is a local experiment in reciprocity. During this substep
//! the directions are fixed. T is the tangent gradient of the non-optical
//! coordinates. For slip r=p+TBv, impulses dp and B^t T^t dp do work r.dp.
//! The skew z,w part does no work. The symmetric part produces heat.
use super::{dot, product, Balance, Pair, Reaction, World};
use crate::{Result, Vector};

fn tangent(x: Vector, n: Vector) -> Vector {
    let a = dot(x, n);
    std::array::from_fn(|j| x[j] - a * n[j])
}
fn slip(p: Vector, t: [Vector; 2], v: Pair) -> Vector {
    std::array::from_fn(|j| p[j] + t[0][j] * v[0] + t[1][j] * v[1])
}

impl World {
    fn gradients(&self, i: usize) -> ([Vector; 2], Pair) {
        let m = self.mesh;
        let (r, l) = (m.plus(i), m.minus(i));
        let cells = &self.sea.cells;
        let mut w = [0.; 2];
        let t = std::array::from_fn(|a| {
            let mut g: Vector =
                std::array::from_fn(|j| (cells[r[a]].n[j] - cells[l[a]].n[j]) / (2. * m.h()));
            w[a] = g[3];
            g[3] = 0.;
            tangent(g, cells[i].n)
        });
        (t, w)
    }

    pub(super) fn contact(&mut self, dt: f64, book: &mut Balance) -> Result {
        if self.model.drag == 0. && self.model.induction == 0. {
            return Ok(());
        }
        let v = self.velocity()?;
        let mass = self.weight();
        let mutual = self.model.reaction == Reaction::Mutual;
        let mut active = Vec::new();
        let mut bound = 0f64;
        let mut limit = 0f64;
        for (i, c) in self.sea.cells.iter().enumerate() {
            if c.hollow() == 0. {
                continue;
            }
            let (t, w) = self.gradients(i);
            bound = bound.max(dot(t[0], t[0]) + dot(t[1], t[1]));
            let a = dt * c.hollow() * self.model.drag;
            let b = dt * c.hollow() * self.model.induction;
            limit = limit.max(a.hypot(b));
            let u = self.at_site(&v, i);
            active.push((i, t, w, a, b, u, slip(c.p, t, u)));
        }
        // Both B and its adjoint have operator norm <= 1. Adjacent
        // sites share faces, so solve for their midpoints together.
        if limit * (1. + if mutual { bound } else { 0. }) > 1. {
            return Err("unresolved contact impulse");
        }
        let mut q = vec![[0.; 5]; active.len()];
        let mut dv = vec![[0.; 2]; v.len()];
        let mut next = dv.clone();
        for pass in 0..60 {
            let (mut diff, mut norm, mut heat) = (0f64, 0f64, 0.);
            next.fill([0.; 2]);
            for (&(i, t, _, a, b, _, start), q) in active.iter().zip(&mut q) {
                let change = slip(*q, t, self.at_site(&dv, i));
                let r = std::array::from_fn(|j| start[j] + 0.5 * change[j]);
                let mut f = r.map(|x| -a * x);
                f[2] += b * r[3];
                f[3] -= b * r[2];
                let z = tangent(f, self.sea.cells[i].n);
                let gap = std::array::from_fn(|j| z[j] - q[j]);
                diff += dot(gap, gap);
                norm += dot(z, z);
                *q = z;
                heat += a * dot(r, r);
                if mutual {
                    self.deposit(&mut next, i, t.map(|g| dot(g, z)));
                }
            }
            std::mem::swap(&mut dv, &mut next);
            if diff <= 4e-30 * norm.max(1e-50) {
                book.heat += mass * heat;
                book.contact_heat += mass * heat;
                break;
            }
            if pass == 59 {
                return Err("contact midpoint did not converge");
            }
        }
        // Measure the actual deposited impulse before adding the
        // optical change of canonical coordinates. The projection keeps
        // the two means. Compare with the separate material sum below.
        for impulse in &dv {
            for (net, x) in book.support.iter_mut().zip(impulse) {
                *net += mass * x;
            }
        }
        if mutual && self.model.constraint != super::Constraint::Free {
            // A contact kick is followed by inelastic removal of forbidden
            // components. velocity() applies this projection to pi - B^t j.
            let mut test = dv.clone();
            book.rejected += 0.5 * mass * self.mesh.project(&mut test, self.model.constraint)?;
        }
        for (&(i, t, w, _, _, u, _), q) in active.iter().zip(q) {
            let z = t.map(|g| dot(g, q));
            if !mutual {
                book.work -= mass * product(u, z);
            }
            for (p, x) in self.sea.cells[i].p.iter_mut().zip(q) {
                *p += x;
            }
            for (j, p) in z.iter().enumerate() {
                book.material[j] -= mass * p;
            }
            self.deposit(&mut dv, i, w.map(|x| x * q[3]));
        }
        for (p, d) in self.canonical.iter_mut().zip(dv) {
            p[0] += d[0];
            p[1] += d[1];
        }
        Ok(())
    }
}
