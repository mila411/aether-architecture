//! Integrate the site's *own* motion between spring encounters. Sampling
//! the on-site potential only at bulk impulses can amplify unequal phase
//! errors into bands in a perfectly homogeneous spinning sea. A projected
//! fourth-order Runge–Kutta step gives an independent numerical control
//! without aligning a single bulk or seam event.
use super::{dot, Law, Turn};

impl Turn {
    fn slope(self, k: Law) -> (Self, f64) {
        let mut f = self.p.map(|x| -k.drag * x);
        f[2] -= k.axial_loss * self.p[2];
        f[3] -= k.optical_loss * self.p[3];
        let heat = -dot(f, self.p);
        self.add_local(k, &mut f);
        // Unit norm implies n · p' = -p · p.
        let normal = dot(self.n, f) + dot(self.p, self.p);
        let p = std::array::from_fn(|j| f[j] - normal * self.n[j]);
        (Self { n: self.p, p }, heat)
    }

    fn shifted(mut self, h: f64, v: Self) -> Self {
        for j in 0..5 {
            self.n[j] += h * v.n[j];
            self.p[j] += h * v.p[j];
        }
        self
    }

    /// Local flow, returning dissipated energy per unit area.
    pub(crate) fn flight(&mut self, k: Law, t: f64) -> f64 {
        if t == 0. {
            return 0.;
        }
        let (a, qa) = self.slope(k);
        let (b, qb) = self.shifted(t * 0.5, a).slope(k);
        let (c, qc) = self.shifted(t * 0.5, b).slope(k);
        let (d, qd) = self.shifted(t, c).slope(k);
        let h = t / 6.;
        for j in 0..5 {
            self.n[j] += h * (a.n[j] + 2. * (b.n[j] + c.n[j]) + d.n[j]);
            self.p[j] += h * (a.p[j] + 2. * (b.p[j] + c.p[j]) + d.p[j]);
        }
        self.project();
        h * (qa + 2. * (qb + qc) + qd)
    }
}
