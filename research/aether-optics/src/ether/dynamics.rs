//! A dissipative step at fixed positions followed by drift–kick–drift.
//! Every link contributes twice to forces, once to energy, and half of
//! its optical susceptibility to each end. See docs/notes/ETHER.md.
use super::{Amplifier, Balance, Cell, Constitution, Mesh, Result, Structure, Vector, World};

fn dot(v: Vector) -> f64 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

fn difference(l: Vector, r: Vector, h: f64) -> Vector {
    std::array::from_fn(|a| (r[a] - l[a]) / h)
}

fn drift(mut cell: Cell, dt: f64) -> Cell {
    for a in 0..3 {
        cell.site.q[a] += dt * cell.site.p[a];
        cell.displacement[a] += dt * cell.velocity[a];
    }
    cell.site.w += dt * cell.site.rate;
    cell
}

fn stretch(left: &Cell, right: &Cell, a: usize, h: f64) -> f64 {
    (right.displacement[a] - left.displacement[a]) / h
}

fn modulus(k: Constitution, a: &Cell, b: &Cell) -> f64 {
    k.internal.light_speed.powi(2) * (1. - 0.5 * k.structure.contrast * (a.disorder + b.disorder))
}

/// Laboratory fluxes per unit undeformed face, positive along the axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    /// Axial separation divided by the reference spacing.
    pub length: f64,
    /// Difference of the optical coordinate per reference spacing.
    pub strain: f64,
    /// Transverse traction, the derivative of the optical spring energy.
    pub tension: f64,
    /// Work current in w alone. Motion of the rotors and elastic medium
    /// provides additional channels, so this need not be conserved.
    pub power: f64,
    /// Current of internal angular momentum.
    pub spin: f64,
}

// The forward material edges span a local oriented volume. On a sheet
// or line this is the projected area or length in the active axes.
fn volume(mesh: Mesh, cells: &[Cell], i: usize) -> f64 {
    let neighbours = mesh.neighbours(i);
    let mut edges = [[0.; 3]; 3];
    for (a, axis) in edges.iter_mut().enumerate() {
        if a < mesh.dim {
            *axis = difference(
                cells[i].displacement,
                cells[neighbours[a][1]].displacement,
                mesh.h,
            );
        }
        axis[a] += 1.;
    }
    let [x, y, z] = edges;
    x[0] * (y[1] * z[2] - y[2] * z[1]) - x[1] * (y[0] * z[2] - y[2] * z[0])
        + x[2] * (y[0] * z[1] - y[1] * z[0])
}

pub(super) fn validate(mesh: Mesh, law: Constitution, cells: &[Cell]) -> Result<()> {
    validate_range(mesh, law, cells, 0..mesh.count)
}

pub(super) fn validate_range(
    mesh: Mesh,
    law: Constitution,
    cells: &[Cell],
    range: std::ops::Range<usize>,
) -> Result<()> {
    for i in range {
        let cell = &cells[i];
        cell.validate(law)?;
        if mesh.dim > 1 && volume(mesh, cells, i) <= 0.1 {
            return Err("inverted or collapsed material element");
        }
        if cell.rest[mesh.dim..].iter().any(|&r| r != 0.) {
            return Err("rest strain on an absent link");
        }
        for (a, &[_, r]) in mesh.neighbours(i)[..mesh.dim].iter().enumerate() {
            if stretch(cell, &cells[r], a, mesh.h) <= -0.9 {
                return Err("collapsed material link");
            }
        }
    }
    Ok(())
}

impl Structure {
    fn energy(self, m: f64) -> f64 {
        self.barrier * (m * (1. - m)).powi(2) + self.transition * self.entropy * m
    }

    /// Projected gradient motion. For a finite reservoir also check the
    /// *actual* change of entropy, not just its linear approximation.
    fn relax(self, cell: &mut Cell, law: Constitution, drive: f64, dt: f64) -> Result<()> {
        let m = cell.disorder;
        let capacity = law.capacity;
        let temperature = cell.temperature(law);
        let tilt = self.entropy * ((self.transition - law.ambient) - cell.heat / capacity);
        let slope = 2. * self.barrier * m * (1. - m) * (1. - 2. * m) + tilt - drive;
        let mut delta = (m - dt * self.mobility * slope).clamp(0., 1.) - m;
        for _ in 0..64 {
            let next = m + delta;
            if next == m {
                return Ok(());
            }
            // Factor the difference of the quartics. Subtracting the
            // nearly equal phase energies loses the heat of a small step.
            let moved = next - m;
            let elastic = self.barrier * (1. - m - next) * (m * (1. - m) + next * (1. - next));
            let released = moved * (drive - elastic - self.transition * self.entropy);
            let change = released / (capacity * temperature);
            // C log(1+change) + S dm. Keep the first-order term as
            // free energy work, even exactly at coexistence. Otherwise
            // subtraction of latent heats can swamp a weak exposure.
            let remainder = if change.abs() < 1e-4 {
                change
                    * change
                    * (-0.5 + change * (1. / 3. + change * (-0.25 + change * (0.2 - change / 6.))))
            } else {
                change.ln_1p() - change
            };
            let entropy = moved * (drive - elastic - tilt) / temperature + capacity * remainder;
            if temperature * (1. + change) > 1e-8 && entropy >= 0. {
                cell.heat += released;
                cell.disorder = next;
                return Ok(());
            }
            delta *= 0.5;
        }
        Err("structural relaxation did not resolve a non-decreasing entropy step")
    }
}

#[derive(Clone, Copy)]
pub(super) struct Kernel {
    mesh: Mesh,
    law: Constitution,
    dt: f64,
    drag: f64,
    conservative: bool,
}

impl Kernel {
    pub(super) fn new(mesh: Mesh, law: Constitution, dt: f64) -> Result<Self> {
        let internal = law.internal;
        let max_lap = 4. * mesh.dim as f64 / mesh.h.powi(2);
        let fastest = (1. + max_lap * internal.bond_speed.powi(2))
            .max(max_lap * internal.light_speed.powi(2))
            .max(max_lap * law.stiffness / law.mass);
        // Hot viscosity is bounded by twice its reference value.
        let diffusion =
            law.cooling + max_lap * law.viscosity.max(law.shear).max(law.diffusion / 2.);
        if !(dt > 0. && dt.powi(2) * fastest < 4. && dt * diffusion <= 1.) {
            return Err("invalid or unresolved time step");
        }
        Ok(Self {
            mesh,
            law,
            dt,
            drag: (-dt * law.friction).exp(),
            conservative: law.viscosity == 0.
                && law.shear == 0.
                && law.friction == 0.
                && law.diffusion == 0.
                && law.cooling == 0.
                && law.creep == 0.
                && law.structure.mobility == 0.,
        })
    }

    /// stage 1. Fixed positions, simultaneous fluxes from old neighbours.
    pub(super) fn relax(&self, cell: &Cell, neighbours: &[[&Cell; 2]]) -> Result<(Cell, f64)> {
        let k = self.law;
        let h = self.mesh.h;
        let dt = self.dt;
        if self.conservative {
            return Ok((drift(*cell, 0.5 * dt), 0.));
        }
        let scale = dt / h.powi(2);
        let mut dest = *cell;
        let mut dv = [0.; 3];
        let mut dw = 0.;
        let mut release = 0.;
        let mut drive = 0.;
        let u = cell.optical_coordinate(k);
        let bath = dt * k.cooling * cell.heat;
        dest.heat -= bath;
        for (a, pair) in neighbours.iter().enumerate() {
            for (side, &other) in pair.iter().enumerate() {
                let t = k.ambient + 0.5 * (cell.heat + other.heat) / k.capacity;
                let hot = 2. * t / (1. + t);
                let weight = scale * hot;
                let dw_ij = other.site.rate - cell.site.rate;
                dw += weight * k.viscosity * dw_ij;
                release += weight * k.viscosity * dw_ij.powi(2);
                for (l, v) in dv.iter_mut().enumerate() {
                    let d = other.velocity[l] - cell.velocity[l];
                    *v += weight * k.shear * d;
                    release += weight * k.mass * k.shear * d.powi(2);
                }
                dest.heat += scale * k.diffusion * (other.heat - cell.heat);

                let (left, right) = if side == 1 {
                    (cell, other)
                } else {
                    (other, cell)
                };
                let strain = stretch(left, right, a, h);
                let length = 1. + k.strain * strain;
                let wave = k.internal.light_speed * (other.optical_coordinate(k) - u) / h;
                drive += 0.25 * k.structure.contrast * wave.powi(2) / length;

                // The hardening spring has stiffness K/8. Both ends
                // compute the same relaxation. Only the owner stores it.
                let stress = k.stiffness * (strain - 1.125 * left.rest[a]);
                let over = (stress.abs() - k.yield_stress / t.powi(2)).max(0.);
                let dr =
                    (dt * k.creep * hot).min(1.) * over.copysign(stress) / (1.125 * k.stiffness);
                if side == 1 {
                    dest.rest[a] += dr;
                }
                dest.heat += 0.5 * dr * (stress - 0.5625 * k.stiffness * dr);
            }
        }
        dest.site.rate += dw;
        for (v, d) in dest.velocity.iter_mut().zip(dv) {
            *v += d;
        }
        dest.site.p[2] *= self.drag;
        // The quadratic term matters at finite dt. A continuous-time
        // heating formula would create energy at every Euler step.
        dest.heat += 0.5
            * (release - k.mass * dot(dv) - dw.powi(2) + cell.site.p[2].powi(2)
                - dest.site.p[2].powi(2));
        k.structure.relax(&mut dest, k, drive, dt)?;
        Ok((drift(dest, 0.5 * dt), bath))
    }

    /// stage 2. Negative gradient of the *same* energy used in balance().
    pub(super) fn kick(
        &self,
        cell: &Cell,
        neighbours: &[[&Cell; 2]],
        drive: Amplifier,
    ) -> Result<Cell> {
        let k = self.law;
        let law = k.internal;
        let h = self.mesh.h;
        let mut mechanical = [0.; 3];
        let mut force = 0.;
        let mut rotor = [0.; 3];
        let u = cell.optical_coordinate(k);
        let [x, y, z] = cell.site.q;
        let s = cell.site.amplitude2();
        let b2 = law.bond_speed.powi(2) / h.powi(2);
        let mut restoring = 1. + law.binding * s * (3. * s - 4.);
        for (a, pair) in neighbours.iter().enumerate() {
            for (side, &other) in pair.iter().enumerate() {
                let (left, right, sign) = if side == 1 {
                    (cell, other, 1.)
                } else {
                    (other, cell, -1.)
                };
                let strain = stretch(left, right, a, h);
                if strain <= -0.9 {
                    return Err("collapsed material link during drift");
                }
                let length = 1. + k.strain * strain;
                let modulus = modulus(k, cell, other);
                let du = (other.optical_coordinate(k) - u) / (h * length);
                force += modulus * du / h;
                restoring -= 2. * law.cohesion * b2 * (other.site.amplitude2() - s);
                for l in 0..3 {
                    rotor[l] += b2 * (other.site.q[l] - cell.site.q[l]);
                    mechanical[l] +=
                        k.stiffness * (other.displacement[l] - cell.displacement[l]) / h.powi(2);
                }
                mechanical[a] -=
                    sign * (k.stiffness * left.rest[a] + 0.5 * k.strain * modulus * du.powi(2)) / h;
            }
        }
        let radial = restoring + 2. * law.coupling * z * force;
        let mut dest = *cell;
        dest.site.p[0] += self.dt * (rotor[0] - radial * x);
        dest.site.p[1] += self.dt * (rotor[1] - radial * y);
        dest.site.p[2] +=
            self.dt * (rotor[2] - restoring * z - law.coupling * (x * x + y * y) * force);
        dest.site.rate += self.dt * force;
        for (v, f) in dest.velocity.iter_mut().zip(mechanical) {
            *v += self.dt * f / k.mass;
        }
        let mut final_state = drift(dest, 0.5 * self.dt);
        drive.turn(&mut final_state, self.dt)?;
        Ok(final_state)
    }
}

impl World {
    /// Inertia per current projected volume in the active material axes.
    /// The determinant is that of the forward edges at this label.
    pub fn density(&self, at: super::Index) -> Option<f64> {
        let i = self.mesh.index(at)?;
        Some(self.law.mass / volume(self.mesh, &self.cells, i))
    }

    /// Read the outgoing link on an active axis, including periodic seams.
    pub fn link(&self, at: super::Index, axis: usize) -> Option<Link> {
        if axis >= self.mesh.dim {
            return None;
        }
        let i = self.mesh.index(at)?;
        let left = &self.cells[i];
        let right = &self.cells[self.mesh.neighbours(i)[axis][1]];
        let k = self.law;
        let h = self.mesh.h;
        let strain = (right.optical_coordinate(k) - left.optical_coordinate(k)) / h;
        let extension = stretch(left, right, axis, h);
        let tension = modulus(k, left, right) * strain / (1. + k.strain * extension);
        let [a, b, _] = left.site.q;
        let [x, y, _] = right.site.q;
        Some(Link {
            length: 1. + extension,
            strain,
            tension,
            power: -0.5 * (left.site.rate + right.site.rate) * tension,
            spin: k.internal.bond_speed.powi(2) * (b * x - a * y) / h,
        })
    }

    pub fn step(&mut self, dt: f64) -> Result<()> {
        self.step_with(dt, Amplifier::OFF)
    }

    /// Complete one free step, then apply the optional local feedback.
    /// Neither stage is committed on a numerical error.
    pub fn step_with(&mut self, dt: f64, drive: Amplifier) -> Result<()> {
        let k = Kernel::new(self.mesh, self.law, dt)?;
        let mut bath = 0.;
        for (i, c) in self.cells.iter().enumerate() {
            let neighbours = self
                .mesh
                .neighbours(i)
                .map(|pair| pair.map(|j| &self.cells[j]));
            let (result, loss) = k.relax(c, &neighbours[..self.mesh.dim])?;
            self.half[i] = result;
            bath += loss;
        }
        for (i, c) in self.half.iter().enumerate() {
            let neighbours = self
                .mesh
                .neighbours(i)
                .map(|pair| pair.map(|j| &self.half[j]));
            self.next[i] = k.kick(c, &neighbours[..self.mesh.dim], drive)?;
        }
        validate(self.mesh, self.law, &self.next)?;
        let exported = self.bath + bath * self.mesh.measure();
        let time = self.time + dt;
        if !(time > self.time && time.is_finite() && exported.is_finite()) {
            return Err("unresolved laboratory clock or reservoir");
        }
        std::mem::swap(&mut self.cells, &mut self.next);
        self.bath = exported;
        self.time = time;
        Ok(())
    }

    /// Includes all positive links once. The mixed spring belongs to
    /// `light`, so a mechanical tilt alone can contribute to that column.
    pub fn balance(&self) -> Balance {
        let k = self.law;
        let law = k.internal;
        let h = self.mesh.h;
        let volume = self.mesh.measure();
        let mut total = Balance {
            bath: self.bath,
            entropy: self.bath / k.ambient,
            ..Balance::default()
        };
        for (i, c) in self.cells.iter().enumerate() {
            let s = c.site.amplitude2();
            let mut internal = dot(c.site.p) + s * (1. + law.binding * s * (s - 2.));
            let mut light = c.site.rate.powi(2);
            let mut motion = k.mass * dot(c.velocity);
            for (p, v) in total.momentum.iter_mut().zip(c.velocity) {
                *p += k.mass * v * volume;
            }
            for (a, &[_, j]) in self.mesh.neighbours(i)[..self.mesh.dim].iter().enumerate() {
                let r = &self.cells[j];
                let mut strain = difference(c.displacement, r.displacement, h);
                let length = 1. + k.strain * strain[a];
                strain[a] -= c.rest[a];
                motion += k.stiffness * (dot(strain) + 0.125 * c.rest[a].powi(2));
                let delta = difference(c.site.q, r.site.q, h);
                internal += law.bond_speed.powi(2)
                    * (dot(delta) + law.cohesion * ((r.site.amplitude2() - s) / h).powi(2));
                let du = (r.optical_coordinate(k) - c.optical_coordinate(k)) / h;
                light += modulus(k, c, r) * du.powi(2) / length;
            }
            total.internal += 0.5 * volume * internal;
            total.light += 0.5 * volume * light;
            total.motion += 0.5 * volume * motion;
            total.structure += volume * k.structure.energy(c.disorder);
            total.heat += volume * c.heat;
            total.spin += volume * c.site.spin();
            total.entropy += volume
                * (k.capacity * (c.heat / (k.capacity * k.ambient)).ln_1p()
                    + k.structure.entropy * c.disorder);
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dissipative_stage_pays_for_every_change_at_fixed_positions() -> Result<()> {
        let law = Constitution {
            ambient: 1.08,
            ..Constitution::default()
        };
        let w = World::new([7, 5, 1], 0.72, law, |[i, j, _]| {
            let mut c = Cell::rotating(1., 0.5).unwrap();
            let s = (0.2 * i as f64 + 0.8 * j as f64).sin();
            c.site.rate = 0.25 * s;
            c.site.w = 0.03 * s;
            c.site.p[2] = 0.12 * s;
            c.displacement = [-0.03 * s, 0.08 * s, 0.02 * s];
            c.velocity = [0.04 * s, 0.05 * s, -0.1 * s];
            c.rest = [0.015 * s, 0.012 * s, 0.];
            c.disorder = 0.5 + 0.49 * s;
            c.heat = 0.03 * s;
            c
        })?;
        let dt = 0.13;
        let mut after = w.clone();
        let k = Kernel::new(w.mesh, law, dt)?;
        for (i, c) in w.cells.iter().enumerate() {
            let near = w.mesh.neighbours(i).map(|pair| pair.map(|j| &w.cells[j]));
            let (mid, q) = k.relax(c, &near[..2])?;
            after.bath += q * w.mesh.measure();
            after.cells[i] = drift(mid, -0.5 * dt);
        }
        let a = w.balance();
        let b = after.balance();
        assert!(b.entropy > a.entropy && b.heat > a.heat);
        assert!((b.energy() - a.energy()).abs() < 1e-13);
        assert!((b.structure - a.structure).abs() > 1e-6);
        Ok(())
    }
}
