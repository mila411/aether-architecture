//! Passive measurements. No observation enters the equations.
use super::prepare::wrap;
use super::{dot, Sea};

#[derive(Clone, Copy, Debug, Default)]
pub struct Budget {
    pub energy: f64,
    pub spin: f64,
    pub momentum: [f64; 2],
    pub wave: f64,
    /// Recoverable energy of the relaxing bonds, already included in energy.
    pub shear: f64,
    /// Maximum magnitude of the local elastic strain (jump divided by h).
    pub peak_strain: f64,
}

impl Sea {
    /// Instantaneous power sent to the positive X and Y neighbours.
    /// Each endpoint owns half of a bond's energy and relaxation loss.
    pub fn outflow(&self, x: usize, y: usize) -> Option<[f64; 2]> {
        let a = self.at(x, y)?;
        let i = y * self.nx + x;
        let k = self.law.springs();
        Some(std::array::from_fn(|d| {
            let b = &self.cells[self.neighbour(i, d)];
            let mut power = 0.;
            for (j, &spring) in k.iter().enumerate() {
                let jump = b.n[j] - a.n[j];
                let mut force = self.law.density() * spring * jump;
                if let Some(s) = self.law.shear {
                    if s.axes.active().contains(&j) {
                        force += s.rigidity * (jump - self.rest[i][d][j]);
                    }
                }
                power -= 0.5 * (a.p[j] + b.p[j]) * force;
            }
            power
        }))
    }

    pub fn budget(&self) -> Budget {
        let mut b = Budget::default();
        let spring = self.law.springs();
        let h = self.h;
        for (i, &c) in self.cells.iter().enumerate() {
            b.spin += h * h * c.spin();
            b.energy += h * h * (self.law.potential(c) + 0.5 * dot(c.p, c.p));
            b.wave += h * h * 0.5 * c.p[3].powi(2);
            for axis in 0..2 {
                let j = self.neighbour(i, axis);
                let other = self.cells[j];
                let dx = std::array::from_fn(|d| other.n[d] - c.n[d]);
                b.momentum[axis] -= 0.5 * h * (dot(c.p, dx) + dot(other.p, dx));
                if let Some(s) = self.law.shear {
                    let mut r2 = 0.;
                    for k in s.axes.active() {
                        r2 += (dx[k] - self.rest[i][axis][k]).powi(2);
                    }
                    b.shear += 0.5 * s.rigidity * r2;
                    b.peak_strain = b.peak_strain.max(r2);
                    b.wave +=
                        0.5 * (s.rigidity / s.density) * (dx[3] - self.rest[i][axis][3]).powi(2);
                }
                for (k, d) in dx.into_iter().enumerate() {
                    b.energy += 0.5 * spring[k] * d * d;
                }
                b.wave += 0.5 * spring[3] * dx[3] * dx[3];
            }
        }
        if let Some(s) = self.law.shear {
            b.peak_strain = b.peak_strain.sqrt() / h;
            b.wave *= s.density;
            b.energy = b.energy * s.density + b.shear;
            b.momentum = b.momentum.map(|v| v * s.density);
            b.spin *= s.density;
        }
        b
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Patch {
    pub centre: [f64; 2],
    pub radius: [f64; 2],
    pub area: f64,
    pub peak: f64,
    pub spin: f64,
    pub reading: Reading,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Reading {
    pub clock: [f64; 2],
    pub tilt: f64,
    pub light: f64,
}

impl Sea {
    /// Connected components in the second basin. Positions are measured
    /// from the field after the fact, including across periodic seams.
    pub fn patches(&self) -> Vec<Patch> {
        let mut found = Vec::new();
        let mut seen = vec![false; self.cells.len()];
        let cut = 0.5 / self.law.depth;
        let h = self.h;
        let lx = h * self.nx as f64;
        let ly = h * self.ny as f64;
        let mut queue = Vec::new();
        for (j, &first) in self.cells.iter().enumerate() {
            if seen[j] || first.hollow() <= cut {
                continue;
            }
            seen[j] = true;
            queue.clear();
            queue.push(j);
            let mut pos = 0;
            let mut patch = Patch::default();
            let mut mass = 0.;
            let x0 = (j % self.nx) as f64;
            let y0 = (j / self.nx) as f64;
            while pos < queue.len() {
                let i = queue[pos];
                pos += 1;
                let x = i % self.nx;
                let y = i / self.nx;
                let c = self.cells[i];
                let v = c.hollow();
                let weight = (v - cut).powi(2);
                patch.area += h * h;
                patch.spin += h * h * c.spin();
                patch.peak = patch.peak.max(v);
                let dx = wrap(h * (x as f64 - x0), lx);
                let dy = wrap(h * (y as f64 - y0), ly);
                mass += weight;
                for (k, d) in [dx, dy].into_iter().enumerate() {
                    patch.centre[k] += weight * d;
                    patch.radius[k] += weight * d * d;
                    patch.reading.clock[k] += weight * c.n[k];
                }
                patch.reading.tilt += weight * c.n[2];
                patch.reading.light += weight * c.n[3];
                for next in [
                    if x > 0 { i - 1 } else { i + self.nx - 1 },
                    if x + 1 < self.nx {
                        i + 1
                    } else {
                        i + 1 - self.nx
                    },
                    (i + self.nx) % self.cells.len(),
                    (i + self.cells.len() - self.nx) % self.cells.len(),
                ] {
                    if !seen[next] && self.cells[next].hollow() > cut {
                        seen[next] = true;
                        queue.push(next);
                    }
                }
            }
            for (d, (o, n, l)) in [(x0, self.nx, lx), (y0, self.ny, ly)]
                .into_iter()
                .enumerate()
            {
                let avg = patch.centre[d] / mass;
                patch.radius[d] = (patch.radius[d] / mass - avg * avg).max(0.).sqrt();
                patch.centre[d] = wrap(avg + (o - (n / 2) as f64) * h, l);
                patch.reading.clock[d] /= mass;
            }
            patch.reading.tilt /= mass;
            patch.reading.light /= mass;
            found.push(patch);
        }
        found
    }
}
