//! Mechanical contact laws. Sites have no assigned physical spacing.
//! Units set the local rotor inertia and the periodic restoring scale to one.
use std::f64::consts::PI;

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub q: f64,
    pub p: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Ratio of bond stiffness to the reference on-site coefficient.
    bond: f64,
    periodic: bool,
    pub sites: Vec<Motion>,
}
impl Line {
    pub fn new(half: usize, bond: f64, periodic: bool) -> Self {
        assert!(half >= 3 && bond.is_finite() && bond > 0.);
        Self {
            bond,
            periodic,
            sites: vec![Motion::default(); 2 * half + 1],
        }
    }
    pub fn bond(&self) -> f64 {
        self.bond
    }
    fn restoring(&self, q: f64) -> f64 {
        if self.periodic {
            q.sin()
        } else {
            q
        }
    }
    pub fn accel(&self, i: usize) -> f64 {
        let a = &self.sites;
        let q = a[i].q;
        self.bond * ((a[i + 1].q - q) + (a[i - 1].q - q)) - self.restoring(q)
    }
    /// Site energy includes half of each incident spring.
    pub fn elastic(&self, i: usize) -> f64 {
        let a = &self.sites;
        let q = a[i].q;
        let left = if i > 0 { a[i - 1].q - q } else { 0. };
        let right = if i + 1 < a.len() { a[i + 1].q - q } else { 0. };
        self.bond * 0.25 * (left * left + right * right)
    }
    pub fn energy_at(&self, i: usize) -> f64 {
        let Motion { q, p } = self.sites[i];
        let v = if self.periodic {
            2. * (q / 2.).sin().powi(2)
        } else {
            q * q / 2.
        };
        self.elastic(i) + p * p / 2. + v
    }
    pub fn energy(&self) -> f64 {
        (0..self.sites.len()).map(|j| self.energy_at(j)).sum()
    }
    pub fn sample(&self, i: usize) -> [f64; 3] {
        let Motion { q, p } = self.sites[i];
        [
            q.abs(),
            p.abs() * std::f64::consts::FRAC_1_SQRT_2,
            self.elastic(i).sqrt(),
        ]
    }
    pub fn peak(&self) -> f64 {
        self.sites.iter().map(|r| r.q.abs()).fold(0., f64::max)
    }
    /// Sufficient test for staying inside the first two ridges during
    /// the next interpolated drift of this uncoupled polarization.
    pub fn clear(&self, dt: f64) -> bool {
        (1..self.sites.len() - 1).all(|j| {
            let v = self.sites[j];
            let a = self.accel(j);
            let q = v.q + dt * (v.p + 0.5 * dt * a);
            v.q.abs().max(q.abs()) + a.abs() * dt * dt / 8. < PI
        })
    }
    pub fn half_kick(&mut self, dt: f64) {
        for j in 1..self.sites.len() - 1 {
            self.sites[j].p += 0.5 * dt * self.accel(j);
        }
    }
    pub fn drift(&mut self, dt: f64) {
        let n = self.sites.len();
        for x in &mut self.sites[1..n - 1] {
            x.q += dt * x.p
        }
    }
    pub fn step(&mut self, dt: f64) {
        self.half_kick(dt);
        self.drift(dt);
        self.half_kick(dt)
    }
}

#[derive(Clone, Debug)]
pub struct Pair {
    pub rule: Line,
    pub eye: Line,
    pub dt: f64,
    /// Energy rho (q-b)^2/2 at each contact. Zero in the baseline.
    pub rho: f64,
}
impl Pair {
    pub fn new(half: usize, bond: f64, dt: f64, rho: f64) -> Self {
        assert!(rho >= 0. && dt > 0. && dt * (1. + 4. * bond + 2. * rho).sqrt() < 2.);
        let rule = Line::new(half, bond, true);
        Self {
            eye: rule.clone(),
            rule,
            dt,
            rho,
        }
    }
    pub fn energy(&self) -> f64 {
        let mut e = self.rule.energy() + self.eye.energy();
        if self.rho > 0. {
            for (r, b) in self.rule.sites.iter().zip(&self.eye.sites) {
                e += 0.5 * self.rho * (r.q - b.q).powi(2)
            }
        }
        e
    }
    fn half_kick(&mut self) {
        self.rule.half_kick(self.dt);
        self.eye.half_kick(self.dt);
        if self.rho > 0. {
            for (r, b) in self.rule.sites.iter_mut().zip(&mut self.eye.sites) {
                let k = 0.5 * self.dt * self.rho * (r.q - b.q);
                r.p -= k;
                b.p += k;
            }
        }
    }
    pub fn step(&mut self) {
        self.half_kick();
        self.rule.drift(self.dt);
        self.eye.drift(self.dt);
        self.half_kick();
    }
    /// A positive margin certifies a simultaneous blank over the quadratic
    /// Verlet interpolation. Include both endpoints in time and on the chain.
    pub fn margin(&self) -> f64 {
        let mut largest = 0_f64;
        let dt = self.dt;
        for j in 1..self.rule.sites.len() - 1 {
            let r = self.rule.sites[j];
            let b = self.eye.sites[j];
            let c = self.rho * (r.q - b.q);
            for (v, a) in [(r, self.rule.accel(j) - c), (b, self.eye.accel(j) + c)] {
                let next = v.q + dt * (v.p + 0.5 * dt * a);
                largest = largest.max(next.abs().max(v.q.abs()) + a.abs() * dt * dt / 8.);
            }
            if largest >= PI {
                break;
            }
        }
        PI - largest
    }
}
