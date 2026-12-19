//! An alternative to the anchored optical memory. During this substep
//! n and p are fixed. Write D for the unscaled forward edge difference.
//! For a natural difference a, its site gradient is A = average(a)/h.
//! Set a' = -D (A . Bv) and pi' = c²/h² Bᵀ[A div(Dw-a)], with unscaled
//! backward divergence. The two energy changes cancel by adjointness.
//! Only a gradient is added. This does not transport the incompatible
//! circulation of a, or the internal material axes.
use super::{norm2, product, Memory, World};
use crate::Result;

impl World {
    pub(super) fn carry(&mut self, dt: f64) -> Result {
        if self.model.memory == Memory::Fixed || self.sea.law().shear.is_none() {
            return Ok(());
        }
        let m = self.mesh;
        let n = m.cells();
        let scale = dt * (self.speed() / m.h()).powi(2);
        let original = self.velocity()?;
        let mut da = vec![[0.; 2]; n];
        let mut dp = da.clone();
        let mut next = dp.clone();
        let mut flux = vec![0.; n];
        let mut v = original.clone();
        // The substep energy is quadratic. Use the same midpoint
        // velocity and natural gradient for both sides of the exchange.
        for _ in 0..60 {
            for i in 0..n {
                v[i] = std::array::from_fn(|j| original[i][j] + 0.5 * dp[i][j]);
            }
            m.project(&mut v, self.model.constraint)?;
            let mut error = 0.;
            let mut norm = 0.;
            next.fill([0.; 2]);
            for (i, f) in flux.iter_mut().enumerate() {
                let mut a = [0.; 2];
                let mut div = 0.;
                let edge = |k: usize, j: usize| self.sea.rest[k][j][3] + 0.5 * da[k][j];
                let w = |k: usize| self.sea.cells[k].n[3];
                for (j, grad) in a.iter_mut().enumerate() {
                    let l = m.minus(i)[j];
                    let r = m.plus(i)[j];
                    let x = edge(i, j);
                    let y = edge(l, j);
                    *grad = (x + y) / (2. * m.h());
                    div += (w(r) - w(i) - x) - (w(i) - w(l) - y);
                }
                *f = dt * product(a, self.at_site(&v, i));
                self.deposit(&mut next, i, a.map(|x| scale * div * x));
            }
            for i in 0..n {
                let val = m.plus(i).map(|k| flux[i] - flux[k]);
                error += norm2(std::array::from_fn(|j| da[i][j] - val[j]))
                    + norm2(std::array::from_fn(|j| dp[i][j] - next[i][j]));
                norm += norm2(val) + norm2(next[i]);
                da[i] = val;
            }
            std::mem::swap(&mut dp, &mut next);
            if !norm.is_finite() {
                return Err("memory transport overflow");
            }
            if error <= 4e-30 * norm.max(1e-50) {
                for i in 0..n {
                    for j in 0..2 {
                        self.canonical[i][j] += dp[i][j];
                        self.sea.rest[i][j][3] += da[i][j];
                    }
                }
                return Ok(());
            }
        }
        Err("optical memory transport did not converge")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        continuum::{Constraint, Model},
        prepare, Axes, Law, Sea, Shear, Turn,
    };
    use std::f64::consts::TAU;

    #[test]
    fn moving_natural_strain_pays_for_the_work_it_does() -> Result {
        let law = Law::default().conservative().with_shear(Shear {
            density: 0.25,
            rigidity: 1.,
            tau: 2.,
            axes: Axes::All,
            thinning: None,
        });
        let k = TAU / 8.;
        let mut s = Sea::new([8; 2], 0.7, law, |i, j| {
            let (w, b) = (0.12 * (k * i as f64).cos() * (k * j as f64).sin()).sin_cos();
            Turn {
                n: [0., 0., 0., w, b],
                p: [0.; 5],
            }
        })?;
        prepare::excite(&mut s, |i, j| (0.06 * (k * (i + j) as f64).sin(), 0.))?;
        for constraint in [Constraint::Free, Constraint::Solenoidal] {
            let mut w = World::new(
                s.clone(),
                Model {
                    memory: Memory::Advected,
                    constraint,
                    ..Model::default()
                },
                |_| ([0.; 2], [0.28, 0.07]),
            )?;
            let e = w.budget()?;
            let original = w.sea().budget().shear;
            for _ in 0..10 {
                w.carry(0.035)?;
            }
            assert!((w.budget()?.energy - e.energy).abs() < 2e-13);
            assert!((w.sea().budget().shear - original).abs() > 1e-6);
            assert_eq!(s.samples(), w.sea().samples());
        }
        Ok(())
    }
}
