//! Free geodesic drift and local impulses. The distributed realization
//! uses these same operations at different times in different regions.
use super::{dot, Law, Result, Sea, Turn, Vector};

impl Turn {
    pub(crate) fn add_local(&self, law: Law, force: &mut Vector) {
        let n = self.n;
        let [x, y, z, w, _] = n;
        let s = self.hollow();
        let diff = law.inside - law.outside;
        let slope = 1. - 2. * law.depth * s
            + diff * z * z
            + law.opacity * w * w
            + 2. * law.coupling * z * w
            + 2. * law.skew * x * z;
        force[0] -= slope * x + law.skew * s * z;
        force[1] -= slope * y;
        force[2] -= (slope + law.outside + diff * s) * z + law.coupling * s * w + law.skew * s * x;
        force[3] -= s * (law.opacity * w + law.coupling * z);
    }

    pub(crate) fn drift(&mut self, dt: f64) {
        let speed = dot(self.p, self.p).sqrt();
        if speed == 0. || dt == 0. {
            return;
        }
        let (s, c) = (speed * dt).sin_cos();
        let u = s / speed;
        let v = s * speed;
        for d in 0..5 {
            let (x, p) = (self.n[d], self.p[d]);
            self.n[d] = c * x + u * p;
            self.p[d] = c * p - v * x;
        }
        self.project();
    }

    // Suppress normal drift from round-off and numerical integration.
    pub(crate) fn project(&mut self) {
        let factor = 1. / dot(self.n, self.n).sqrt();
        for x in &mut self.n {
            *x *= factor;
        }
        let normal = dot(self.n, self.p);
        for d in 0..5 {
            self.p[d] -= normal * self.n[d];
        }
    }

    pub(crate) fn kick(&mut self, force: Vector, dt: f64) {
        let normal = dot(self.n, force);
        for (j, f) in force.into_iter().enumerate() {
            self.p[j] += dt * (f - normal * self.n[j]);
        }
    }

    // Exact subflow of p' = -rate p[k] (e_k - n[k] n).
    fn brake(&mut self, k: usize, amount: f64) {
        if amount == 0. || self.p[k] == 0. {
            return;
        }
        let a = self.n[k];
        let len = 1. - a * a;
        if len <= 0. {
            return;
        }
        let delta = self.p[k] * (-amount * len).exp_m1() / len;
        self.p[k] += delta;
        for d in 0..5 {
            self.p[d] -= a * delta * self.n[d];
        }
    }
}

pub(crate) fn check_step(law: Law, h: f64, dt: f64) -> Result {
    let mut stiff = law.light.max(law.elastic).powi(2);
    if let Some(s) = law.shear {
        if dt > 0.5 * s.tau {
            return Err("unresolved relaxation");
        }
        stiff += s.rigidity / s.density;
    }
    let square = 8. * stiff / (h * h)
        + 1.
        + law.outside.max(law.inside)
        + law.opacity
        + 2. * law.coupling.abs();
    if !(dt.is_normal() && dt > 0. && dt * dt * square < 2.) {
        return Err("unresolved step");
    }
    Ok(())
}

pub(crate) fn link(spring: Vector, n: Vector, other: Vector) -> Vector {
    std::array::from_fn(|j| spring[j] * (other[j] - n[j]))
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Region {
    Whole, // all bonds plus the local potential
    Slab,  // omitted bonds are advanced separately
    Bonds, // the local potential is integrated during free flight
}

// A local potential and the internal bonds of one slab. When closed,
// the top and bottom are adjacent. Otherwise the seam impulses occur
// separately, at their own event times.
pub(crate) fn impulse(
    cells: &mut [Turn],
    nx: usize,
    h: f64,
    law: Law,
    dt: f64,
    region: Region,
) -> f64 {
    let mut heat = 0.;
    let size = cells.len();
    let spring = law.springs().map(|v| v / (h * h));
    let drag = (-0.5 * dt * law.drag).exp();
    for j in 0..size {
        let i = j % nx;
        let mut c = cells[j];
        let n = c.n;
        let l = cells[if i == 0 { j + nx - 1 } else { j - 1 }].n;
        let r = cells[if i + 1 == nx { j + 1 - nx } else { j + 1 }].n;
        let a = if j >= nx {
            cells[j - nx].n
        } else if region == Region::Whole {
            cells[size - nx + j].n
        } else {
            n
        };
        let b = if j + nx < size {
            cells[j + nx].n
        } else if region == Region::Whole {
            cells[i].n
        } else {
            n
        };
        let mut force: Vector = std::array::from_fn(|k| {
            spring[k] * (((l[k] - n[k]) + (r[k] - n[k])) + ((a[k] - n[k]) + (b[k] - n[k])))
        });
        if region == Region::Bonds {
            c.kick(force, dt);
            cells[j].p = c.p;
            continue;
        }
        c.add_local(law, &mut force);
        let a0 = dot(c.p, c.p);
        c.brake(2, 0.5 * dt * law.axial_loss);
        c.brake(3, 0.5 * dt * law.optical_loss);
        c.p = c.p.map(|v| drag * v);
        let a1 = dot(c.p, c.p);
        c.kick(force, dt);
        let a2 = dot(c.p, c.p);
        c.p = c.p.map(|v| drag * v);
        c.brake(3, 0.5 * dt * law.optical_loss);
        c.brake(2, 0.5 * dt * law.axial_loss);
        heat += (a0 - a1) + (a2 - dot(c.p, c.p));
        cells[j].p = c.p;
    }
    0.5 * heat * h * h
}

impl Sea {
    /// Synchronous reference calculation only. Returns the heat released
    /// into the environment during this interval.
    pub fn step(&mut self, dt: f64) -> Result<f64> {
        check_step(self.law, self.h, dt)?;
        for c in &mut self.cells {
            c.drift(0.5 * dt);
        }
        let heat = impulse(
            &mut self.cells,
            self.nx,
            self.h,
            self.law,
            dt,
            Region::Whole,
        ) * self.law.density()
            + self.relax(dt, true);
        for c in &mut self.cells {
            c.drift(0.5 * dt);
        }
        self.validate()?;
        Ok(heat)
    }
    pub fn advance(&mut self, steps: usize, dt: f64) -> Result<f64> {
        let mut heat = 0.;
        for _ in 0..steps {
            heat += self.step(dt)?;
        }
        Ok(heat)
    }
}
