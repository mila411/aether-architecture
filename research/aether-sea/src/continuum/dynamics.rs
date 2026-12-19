//! Symmetric splitting. The middle step is the existing Sea solver.
//! A second kinetic term 1/2 |P(pi - Bᵀ(p_w D w))|² transports the optical
//! coordinate and its conjugate on the moving support.
use super::{norm2, Balance, Constraint, Pair, World};
use crate::{motion, Result, Sea, Turn};

impl World {
    fn spring(&mut self, dt: f64) -> Result {
        let m = self.mesh;
        let t2 = self.speed().powi(2);
        let l2 = t2 * self.model.longitudinal.powi(2);
        let k = self.model.dilation;
        let (phi, _) = self.potential()?;
        let d = &self.position;
        let mut stress = Vec::with_capacity(d.len());
        for (i, c) in self.sea.cells.iter().enumerate() {
            stress.push((l2 - t2) * m.div(d, i) + k * c.hollow() - phi[i]);
        }
        for (i, c) in self.sea.cells.iter_mut().enumerate() {
            let g = m.grad(&stress, i);
            let [a, b] = m.plus(i);
            let [l, r] = m.minus(i);
            for (j, x) in g.into_iter().enumerate() {
                let lap = ((d[a][j] - d[i][j])
                    + (d[l][j] - d[i][j])
                    + (d[b][j] - d[i][j])
                    + (d[r][j] - d[i][j]))
                    / m.h().powi(2);
                self.canonical[i][j] += dt * (t2 * lap + x);
            }
            let local = -2. * (k * m.div(d, i) + self.model.loading * phi[i]);
            c.kick([local * c.n[0], local * c.n[1], local * c.n[2], 0., 0.], dt);
        }
        Ok(())
    }

    fn transport_rate(&self, v: &[Pair], i: usize) -> Turn {
        let a = &self.sea.cells;
        let c = a[i];
        let (r, l) = (self.mesh.plus(i), self.mesh.minus(i));
        let (mut conv, mut div) = (0., 0.);
        for j in 0..2 {
            conv += v[i][j] * (a[r[j]].n[3] - a[l[j]].n[3]);
            div += v[r[j]][j] * a[r[j]].p[3] - v[l[j]][j] * a[l[j]].p[3];
        }
        conv /= 2. * self.mesh.h();
        div /= 2. * self.mesh.h();
        // Cotangent dynamics on the unit sphere. Projecting just
        // the gradients would omit the last two geometric terms.
        let e = |j: usize| {
            if j == 3 {
                1. - c.n[j] * c.n[3]
            } else {
                -c.n[j] * c.n[3]
            }
        };
        Turn {
            n: std::array::from_fn(|j| -conv * e(j)),
            p: std::array::from_fn(|j| -div * e(j) + conv * (c.n[j] * c.p[3] - c.p[j] * c.n[3])),
        }
    }

    fn transport(&mut self, dt: f64) -> Result {
        let v = self.velocity()?;
        if v.iter()
            .any(|u| norm2(*u) * dt * dt > 0.04 * self.mesh.h().powi(2))
        {
            return Err("unresolved transport");
        }
        if self.sea.cells.iter().all(|c| c.n[3] == 0. && c.p[3] == 0.) {
            for (q, u) in self.position.iter_mut().zip(v) {
                for j in 0..2 {
                    q[j] += dt * u[j];
                }
            }
            return Ok(());
        }
        let centred =
            |w: &Self, v: &[Pair]| (0..v.len()).map(|i| w.at_site(v, i)).collect::<Vec<_>>();
        let sites = centred(self, &v);
        let mut midpoint = self.sea.cells.clone();
        let update = |a: &mut Turn, y: Turn, step: f64| {
            for j in 0..5 {
                a.n[j] += step * y.n[j];
                a.p[j] += step * y.p[j];
            }
            a.project();
        };
        for (i, c) in midpoint.iter_mut().enumerate() {
            update(c, self.transport_rate(&sites, i), 0.5 * dt);
        }
        std::mem::swap(&mut self.sea.cells, &mut midpoint);
        let v = self.velocity()?;
        let sites = centred(self, &v);
        for (i, c) in midpoint.iter_mut().enumerate() {
            update(c, self.transport_rate(&sites, i), dt);
            for (x, u) in self.position[i].iter_mut().zip(v[i]) {
                *x += dt * u;
            }
        }
        self.sea.cells = midpoint;
        Ok(())
    }

    fn check_step(&self, dt: f64) -> Result {
        motion::check_step(self.sea.law(), self.mesh.h(), dt)?;
        let c = self.speed();
        let fastest = match self.model.constraint {
            Constraint::Free => c * self.model.longitudinal.max(1.),
            Constraint::Potential => c * self.model.longitudinal,
            Constraint::Solenoidal => c,
            Constraint::Both => 0.,
        };
        if dt * fastest > 0.4 * self.mesh.h() || dt * self.model.dilation.abs() > 0.1 {
            return Err("unresolved support spring");
        }
        Ok(())
    }

    fn evolve(
        &mut self,
        dt: f64,
        advance: impl FnOnce(&mut Sea) -> Result<f64>,
    ) -> Result<Balance> {
        self.check_step(dt)?;
        let mut b = Balance::default();
        let half = 0.5 * dt;
        self.spring(half)?;
        self.contact(half, &mut b)?;
        self.carry(half)?;
        self.transport(half)?;
        b.heat += advance(&mut self.sea)?;
        self.transport(half)?;
        self.carry(half)?;
        self.contact(half, &mut b)?;
        self.spring(half)?;
        self.validate()?;
        Ok(b)
    }

    /// One complete step. A failed experiment leaves the state untouched.
    pub fn step(&mut self, dt: f64) -> Result<Balance> {
        let mut work = self.clone();
        let b = work.evolve(dt, |s| s.step(dt))?;
        *self = work;
        Ok(b)
    }

    /// Advance several steps, committing only after every step succeeds.
    pub fn advance(&mut self, n: usize, dt: f64) -> Result<Balance> {
        let mut work = self.clone();
        let mut b = Balance::default();
        for _ in 0..n {
            b.add(work.evolve(dt, |s| s.step(dt))?);
        }
        *self = work;
        Ok(b)
    }

    fn partition(
        &mut self,
        dt: f64,
        strips: usize,
        seed: u64,
        integrate: impl FnOnce(&Sea, crate::tide::Plan) -> Result<crate::tide::Outcome>,
    ) -> Result<Balance> {
        let mut w = self.clone();
        let b = w.evolve(dt, |sea| {
            let plan = crate::tide::Plan {
                seed,
                ..crate::tide::Plan::new(strips, dt, dt / 2.)
            };
            let out = integrate(sea, plan)?;
            *sea = out.sea;
            Ok(out.logs.iter().map(|r| r.heat).sum())
        })?;
        *self = w;
        Ok(b)
    }

    /// Replay a partitioned interval with the single-process event queue.
    /// This is an audit of a given schedule, not the uniform step solver.
    pub fn step_reference(&mut self, dt: f64, seed: u64, strips: usize) -> Result<Balance> {
        self.partition(dt, strips, seed, crate::tide::reference)
    }

    /// Same outer integration with the central Sea evolution divided
    /// between adjacent processes. Global constraints remain in the parent.
    #[cfg(unix)]
    pub fn step_peers(
        &mut self,
        dt: f64,
        seed: u64,
        team: &mut crate::tide::Team,
    ) -> Result<Balance> {
        self.partition(dt, team.strips(), seed, |sea, plan| {
            team.run(sea, plan).map_err(|_| "optical workers failed")
        })
    }
}

impl World {
    /// Apply an external impulse per unit mass to the two outgoing faces
    /// of each site. Only explicitly driven canonical components change.
    /// The reaction of an ideal constraint is part of the velocity
    /// projection. Return the work that actually entered the system.
    pub fn impulse(&mut self, mut drive: impl FnMut(Pair) -> Pair) -> Result<f64> {
        let mut w = self.clone();
        let before = self.budget()?.kinetic;
        for (i, p) in w.canonical.iter_mut().enumerate() {
            for (v, x) in p.iter_mut().zip(drive(w.mesh.point(i))) {
                *v += x;
            }
        }
        w.validate()?;
        let after = w.budget()?.kinetic;
        *self = w;
        Ok(after - before)
    }
}

impl World {
    /// Remove an ideal velocity constraint. Report the work needed
    /// to match the specified variable across the change of law. A
    /// nonzero jump must be supplied by the apparatus opening the
    /// constraint. This routine never draws it from the heat ledger.
    pub fn release(&mut self, keep: super::Release) -> Result<f64> {
        if self.model.constraint == Constraint::Free {
            return Ok(0.);
        }
        let before = self.budget()?.kinetic;
        let mut next = self.clone();
        if keep == super::Release::Velocity {
            for (i, v) in self.velocity()?.into_iter().enumerate() {
                let optical = self.optical_face(i);
                next.canonical[i] = std::array::from_fn(|j| v[j] + optical[j]);
            }
        }
        next.model.constraint = Constraint::Free;
        next.validate()?;
        let work = next.budget()?.kinetic - before;
        *self = next;
        Ok(work)
    }
}
