//! Separable sixth-order symmetric composition, Yoshida solution A.
//! A kick sees the complete old geometry. A drift sees all velocities.
use crate::{Exchange, Line, Motion, Relief};
const A: f64 = 0.784_513_610_477_557_3;
const B: f64 = 0.235_573_213_359_358_13;
const C: f64 = -1.177_679_984_178_871;
const D: f64 = 1. - 2. * (A + B + C);

impl Motion {
    /// One autonomous time step. Only material constants enter this path.
    pub fn step<const N: usize>(&self, s: &mut Line<N>) {
        self.compose::<false, N>(s, None, |_, _| {})
    }
    /// Same flow with optional counterforce and a kinetic energy account.
    pub fn measure<const N: usize>(&self, s: &mut Line<N>, port: Option<Relief>) -> Exchange<N> {
        let mut report = Exchange::default();
        self.compose::<true, N>(s, Some((port, &mut report)), |_, _| {});
        report
    }
    /// Inspect every linear drift. Kicks leave both slopes unchanged.
    pub fn inspect<const N: usize>(&self, s: &mut Line<N>, see: impl FnMut(&Line<N>, &Line<N>)) {
        self.compose::<false, N>(s, None, see)
    }
    fn compose<const READ: bool, const N: usize>(
        &self,
        s: &mut Line<N>,
        mut ledger: Option<(Option<Relief>, &mut Exchange<N>)>,
        mut see: impl FnMut(&Line<N>, &Line<N>),
    ) {
        assert!(N >= 6);
        let mut last = 0.;
        for c in [A, B, C, D, C, B, A, 0.] {
            let h = self.step * (last + c) * 0.5;
            let start = *s;
            for (i, p) in s.0.iter_mut().enumerate() {
                let n = start.0[(i + 1) % N];
                p.x += h * self.speed * (n.a - p.a);
                p.y += h * (n.b - p.b);
            }
            see(&start, s);
            if c == 0. {
                break;
            }
            let k = c * self.step;
            let mut extra = [0.; N];
            if READ {
                if let Some(r) = ledger.as_ref().unwrap().0 {
                    assert!(r.at < N && (0.0..=1.).contains(&r.fraction));
                    let i = r.at;
                    let left = (i + N - 1) % N;
                    let tangent = 0.5 * (s.0[left].y + s.0[i].y);
                    // Remove the bow, leaving the same chord in the axial stresses.
                    for j in [left, i] {
                        extra[j] = 0.5 * r.fraction * (tangent * tangent - s.0[j].y.powi(2));
                    }
                }
            }
            let tension = |j: usize| {
                let p = s.0[j];
                let e = p.stretch();
                (self.speed * e, (1. + e) * p.y, self.speed * extra[j])
            };
            let mut l = tension(N - 1);
            let forces: [_; N] = std::array::from_fn(tension);
            for (p, (i, r)) in s.0.iter_mut().zip(forces.into_iter().enumerate()) {
                let (a, b) = (p.a, p.b);
                p.a += k * ((r.0 - l.0) + (r.2 - l.2));
                p.b += k * (r.1 - l.1);
                if READ {
                    let j = &mut ledger.as_mut().unwrap().1;
                    let (u, v) = (0.5 * k * (a + p.a), 0.5 * k * (b + p.b));
                    j.left[i] -= l.0 * u + l.1 * v;
                    j.right[i] += r.0 * u + r.1 * v;
                    j.labour += (r.2 - l.2) * u;
                }
                l = r;
            }
            last = c;
        }
    }
}
