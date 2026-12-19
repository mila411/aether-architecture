//! Prepare one rotating profile in isolation. The auxiliary relaxation
//! never sees a second centre, a relative phase or a requested gap.
//! All evolution after assembly uses Lattice::step.
use super::{Lattice, Law, Mesh, Result, Site};

const SPIN: f64 = 16.;
const RADIUS: usize = 24;

pub(super) struct Profile {
    shape: Vec<f64>,
    omega: f64,
    mesh: Mesh,
    pub residual: f64,
}

impl Profile {
    pub fn solve(mesh: Mesh) -> Result<Self> {
        let h = 1. / mesh.cells as f64;
        let n = RADIUS * mesh.cells + 1;
        // Solve in one quadrant, mirrored on both axes, zero outer edge.
        let mut shape = vec![0.; n * n];
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                shape[j * n + i] = (-0.5 * (i * i + j * j) as f64 * (h / 2.6).powi(2)).exp();
            }
        }
        let mut next = shape.clone();
        let law = Law::default();
        let b2 = (law.bond_speed / h).powi(2);
        let rate = 0.16 * h * h;
        for _ in 0..16_000 {
            let mut integral = 0.;
            for (k, a) in shape.iter().enumerate() {
                let weight = if k % n == 0 { 1. } else { 2. } * if k / n == 0 { 1. } else { 2. };
                integral += weight * a * a;
            }
            let omega = SPIN / (h * h * integral);
            let mut residual = 0_f64;
            for j in 0..n - 1 {
                for i in 0..n - 1 {
                    let k = j * n + i;
                    let a = shape[k];
                    let s = a * a;
                    let lap = (shape[k + 1] + shape[if i == 0 { k + 1 } else { k - 1 }])
                        + (shape[k + n] + shape[if j == 0 { k + n } else { k - n }])
                        - 4. * a;
                    let force =
                        b2 * lap + (omega * omega - 1. - law.binding * s * (3. * s - 4.)) * a;
                    residual = residual.max(force.abs());
                    next[k] = a + rate * force;
                }
            }
            if residual < 1e-10 && omega < 1. && omega.is_finite() {
                return Ok(Self {
                    shape,
                    omega,
                    mesh,
                    residual,
                });
            }
            std::mem::swap(&mut shape, &mut next);
        }
        Err("single profile did not converge")
    }

    // A is the amplitude at the force evaluation (half step). The
    // centred drift-kick-drift sample has displacement A cos(δ/2)
    // and tangent speed ω A, where 2 sin(δ/2) = ω dt.
    fn state(&self, x: f64, y: f64) -> Site {
        let n = RADIUS * self.mesh.cells + 1;
        let index = |v: f64| (v.abs() * self.mesh.cells as f64).round() as usize;
        let (i, j) = (index(x), index(y));
        let a = if i < n && j < n {
            self.shape[i + j * n]
        } else {
            0.
        };
        let cosine = (1. - (self.omega * self.mesh.dt() / 2.).powi(2)).sqrt();
        Site {
            q: [cosine * a, 0., 0.],
            p: [0., self.omega * a, 0.],
            ..Site::default()
        }
    }

    pub fn single(&self) -> Result<Lattice> {
        let mesh = self.mesh;
        Lattice::from_fn(
            mesh.width * mesh.cells + 1,
            1. / mesh.cells as f64,
            Law::default(),
            |x, y| self.state(x, y),
        )
    }
}
