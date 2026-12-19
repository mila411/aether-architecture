//! Conservative phase-cell solver shared by the independent numerical checks.
use aether_sea::{
    continuity::{Drive, Law},
    Result,
};
use std::f64::consts::TAU;

pub(super) struct Grid {
    cell: Vec<[f64; 4]>,
    face: Vec<[f64; 4]>,
    pub(super) dx: f64,
    pub(super) dt: f64,
    pub(super) law: Law,
}

fn basis(x: f64) -> [f64; 4] {
    [x.cos(), x.sin(), (2. * x).cos(), (2. * x).sin()]
}

impl Grid {
    pub(super) fn moment(&self, p: &[f64]) -> [f64; 4] {
        let mut z = [0.; 4];
        for (v, angle) in p.iter().zip(&self.cell) {
            for k in 0..4 {
                z[k] += v * angle[k];
            }
        }
        z.map(|v| v / p.len() as f64)
    }

    // A centered conservative face flux. The checks below make this
    // explicit Euler substep a nonnegative transfer on the test grids.
    pub(super) fn flux(
        &self,
        p: &[f64],
        [x, y, r, s]: [f64; 4],
        drive: Drive,
        second: f64,
        out: &mut [f64],
    ) -> Result {
        let d = self.law.diffusion / self.dx;
        let step = self.dt / self.dx;
        out.copy_from_slice(p);
        for (i, &[c1, s1, c2, s2]) in self.face.iter().enumerate() {
            let j = if i + 1 == p.len() { 0 } else { i + 1 };
            let v = (self.law.first + drive.focus) * (y * c1 - x * s1)
                + drive.twist * (x * c1 + y * s1)
                + second * (s * c2 - r * s2);
            if v.abs() > 2. * d || step * (2. * d + v.abs()) > 1. {
                return Err("phase grid violates the positive flux bounds");
            }
            let flux = step * (0.5 * v * (p[i] + p[j]) - d * (p[j] - p[i]));
            out[i] -= flux;
            out[j] += flux;
        }
        Ok(())
    }
}

// A local fourth-degree interpolant, in units of grid spacing.
pub(super) fn polynomial(p: &[f64], i: isize) -> [f64; 5] {
    let [a, b, c, d, e] =
        [-2, -1, 0, 1, 2].map(|k| p[(i + k).rem_euclid(p.len() as isize) as usize]);
    let l = (a - 8. * b + 8. * d - e) / 12.;
    let q = (-a + 16. * b - 30. * c + 16. * d - e) / 24.;
    let r = (-a + 2. * b - 2. * d + e) / 12.;
    let s = (a - 4. * b + 6. * c - 4. * d + e) / 24.;
    [c, l, q, r, s]
}

pub(super) fn sample(p: &[f64], x: f64) -> f64 {
    let i = x.round() as isize;
    let u = x - i as f64;
    let [c, l, q, r, s] = polynomial(p, i);
    c + u * (l + u * (q + u * (r + u * s)))
}

impl Grid {
    pub(super) fn new(cells: usize, rate: usize, law: Law) -> Self {
        // Co-rotate with the unforced medium. The axes only label
        // quadrature points and carry no observer information.
        let dx = TAU / cells as f64;
        Self {
            cell: (0..cells).map(|i| basis(i as f64 * dx)).collect(),
            face: (0..cells).map(|i| basis((i as f64 + 0.5) * dx)).collect(),
            dx,
            dt: 1. / rate as f64,
            law,
        }
    }
    pub(super) fn ripple(&self, seed: f64) -> Vec<f64> {
        self.cell.iter().map(|z| 1. + 2. * seed * z[0]).collect()
    }
}
