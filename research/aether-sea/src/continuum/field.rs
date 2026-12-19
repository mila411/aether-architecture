//! A rigid-translation, quasistatic electromagnetic test on a neutral
//! pair. No retarded fields, acceleration radiation or mechanical
//! supports for a capacitor are implicit in this calculation.
use super::{dot, norm2, product, Pair, World};
use crate::Result;

#[derive(Debug, Clone, Copy, Default)]
pub struct FieldProbe {
    pub charge: f64,
    pub absolute_charge: f64,
    pub peak_b: f64,
    pub electric_torque: f64,
    pub magnetic_torque: f64,
    pub force: Pair,
    /// Interaction energy after eliminating the steady potentials.
    pub energy: f64,
    /// Change in the lattice orbital momentum divided by the pulse length.
    pub orbital_rate: f64,
}

fn cross([x, y]: Pair, [a, b]: Pair) -> f64 {
    x * b - y * a
}
impl World {
    fn orbital(&self) -> f64 {
        let m = self.mesh;
        let mut sum = 0.;
        for (i, c) in self.sea.cells.iter().enumerate() {
            let (r, l) = (m.plus(i), m.minus(i));
            let p = std::array::from_fn(|a| {
                let gradient = std::array::from_fn(|j| {
                    (self.sea.cells[r[a]].n[j] - self.sea.cells[l[a]].n[j]) / (2. * m.h())
                });
                -dot(c.p, gradient)
            });
            sum += cross(m.point(i), p);
        }
        self.weight() * sum
    }

    /// Treat the rotating material's signed spin as charge, with a
    /// prescribed velocity relative to a uniform support. Compute both
    /// forces from the potentials. Apply the Hamiltonian of their
    /// co-moving reduction once, then measure the actual phase impulse.
    pub fn field_pulse(
        &mut self,
        velocity: Pair,
        charge_scale: f64,
        dt: f64,
    ) -> Result<FieldProbe> {
        let c = self.speed();
        let beta = velocity.map(|u| u / c);
        let factor = 1. - norm2(beta);
        if !(factor > 1e-6 && charge_scale.abs() <= 10. && (1e-8..=1.).contains(&dt)) {
            return Err("invalid co-moving field pulse");
        }
        let mesh = self.mesh;
        let area = mesh.h().powi(2);
        let mut report = FieldProbe::default();
        let charge = self
            .sea
            .cells
            .iter()
            .map(|p| {
                let q = self.sea.law.density() * charge_scale * p.spin();
                report.charge += area * q;
                report.absolute_charge += area * q.abs();
                -q
            })
            .collect::<Vec<_>>();
        if report.charge.abs() > 1e-11 * report.absolute_charge {
            return Err("co-moving probe requires a neutral pair");
        }
        let phi = mesh.inverse(&charge, beta)?;
        let grad = mesh.gradient(&phi)?;
        let before = self.orbital();
        let mut next = self.clone();
        for (i, cell) in next.sea.cells.iter_mut().enumerate() {
            let g = grad[i];
            // A = velocity * phi / c² in units with permittivity one.
            let b = cross(g, velocity) / (c * c);
            let scalar = product(g, velocity) / (c * c);
            let e = [-g[0] + velocity[0] * scalar, -g[1] + velocity[1] * scalar];
            let magnetic = [velocity[1] * b, -velocity[0] * b];
            let dq = -charge[i] * area;
            let r = mesh.point(i);
            report.peak_b = report.peak_b.max(b.abs());
            report.electric_torque += dq * cross(r, e);
            report.magnetic_torque += dq * cross(r, magnetic);
            for j in 0..2 {
                report.force[j] += dq * (e[j] + magnetic[j]);
            }
            report.energy += 0.5 * factor * dq * phi[i];
            // q_i generates rotations in the x,y plane. The pulse
            // leaves every q_i invariant, so the potential stays fixed.
            let (sn, cs) = (dt * charge_scale * factor * phi[i]).sin_cos();
            for v in [&mut cell.n, &mut cell.p] {
                let [x, y] = [v[0], v[1]];
                v[0] = cs * x - sn * y;
                v[1] = sn * x + cs * y;
            }
        }
        next.validate()?;
        report.orbital_rate = (next.orbital() - before) / dt;
        *self = next;
        Ok(report)
    }
}
