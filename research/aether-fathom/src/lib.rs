#![forbid(unsafe_code)]
//! Local torsion with periodic wells. The chain never looks for a wall.
//! There is no integrator state attached to a moving object.
pub mod bench;
pub mod lamp;
pub mod observe;
pub mod ruler;
use std::f64::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rotor {
    /// Unwrapped. The neighbours are coupled by the full difference.
    pub q: f64,
    pub p: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub h: f64,
    pub dt: f64,
    pub speed: f64,
    pub drag: f64,
    /// Retain the origin's curvature but remove the other wells.
    pub harmonic: bool,
}
impl Law {
    pub fn new(h: f64) -> Self {
        Self {
            h,
            dt: h / 4.,
            speed: 1.,
            drag: 0.,
            harmonic: false,
        }
    }
    fn check(self) {
        assert!(self.h > 0. && self.h.is_finite() && self.dt > 0.);
        assert!(self.speed > 0. && self.drag >= 0. && self.drag.is_finite());
        assert!(self.dt * (1. + 4. * (self.speed / self.h).powi(2)).sqrt() < 2.);
    }
    pub fn potential(self, q: f64) -> f64 {
        if self.harmonic {
            0.5 * q * q
        } else {
            2. * (q / 2.).sin().powi(2)
        }
    }
    pub fn force(self, q: f64) -> f64 {
        if self.harmonic {
            -q
        } else {
            -q.sin()
        }
    }
    fn spring(self) -> f64 {
        (self.speed / self.h).powi(2)
    }
}

/// The sign of the tilt sets an initial current. A zero tilt with a
/// symmetric kick has no reason to prefer either end of the line.
#[derive(Clone, Copy, Debug)]
pub struct Kick {
    pub rate: f64,
    pub tilt: f64,
    pub radius: f64,
}
impl Kick {
    pub fn at(self, x: f64) -> Rotor {
        if x.abs() >= self.radius {
            return Rotor::default();
        }
        let f = (FRAC_PI_2 * x / self.radius).cos().powi(2);
        Rotor {
            q: -self.tilt * x * f,
            p: self.rate * f,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    law: Law,
    /// Both endpoints are pinned to the central well.
    pub sites: Vec<Rotor>,
}
impl Line {
    pub fn new(law: Law, half: usize) -> Self {
        law.check();
        assert!(half >= 2);
        Self {
            law,
            sites: vec![Rotor::default(); 2 * half + 1],
        }
    }
    pub fn law(&self) -> Law {
        self.law
    }
    pub fn origin(&self) -> usize {
        self.sites.len() / 2
    }
    pub fn x(&self, i: usize) -> f64 {
        (i as f64 - self.origin() as f64) * self.law.h
    }
    pub fn prepare(&mut self, f: impl Fn(f64) -> Rotor) {
        for i in 1..self.sites.len() - 1 {
            self.sites[i] = f(self.x(i))
        }
    }
    pub fn acceleration(&self, i: usize) -> f64 {
        let a = &self.sites;
        self.law.spring() * ((a[i - 1].q - a[i].q) + (a[i + 1].q - a[i].q)) + self.law.force(a[i].q)
    }
    pub fn energy_at(&self, i: usize) -> f64 {
        let Rotor { q, p } = self.sites[i];
        let left = if i > 0 { q - self.sites[i - 1].q } else { 0. };
        let right = if i + 1 < self.sites.len() {
            self.sites[i + 1].q - q
        } else {
            0.
        };
        self.law.h
            * (p * p / 2.
                + self.law.potential(q)
                + 0.25 * self.law.spring() * (left * left + right * right))
    }
    pub fn energy(&self) -> f64 {
        (0..self.sites.len()).map(|i| self.energy_at(i)).sum()
    }
    /// Change the local rate once. Return the work removed (negative for a drive).
    pub fn set_rate(&mut self, i: usize, p: f64) -> f64 {
        assert!(i > 0 && i + 1 < self.sites.len() && p.is_finite());
        let old = self.sites[i].p;
        self.sites[i].p = p;
        0.5 * self.law.h * (old - p) * (old + p)
    }
    fn drag(&mut self, r: f64) -> f64 {
        if r == 1. {
            return 0.;
        }
        let mut before = 0.;
        for v in &mut self.sites {
            before += v.p * v.p;
            v.p *= r;
        }
        0.5 * self.law.h * before * (1. - r * r)
    }
    fn kick(&mut self) {
        let l = self.law;
        let c = l.spring();
        let a = &mut self.sites;
        for i in 1..a.len() - 1 {
            let q = a[i].q;
            let lap = (a[i - 1].q - q) + (a[i + 1].q - q);
            a[i].p += 0.5 * l.dt * (c * lap + l.force(q));
        }
    }
    /// Symmetric velocity Verlet with optional split friction. Returns heat.
    pub fn step(&mut self) -> f64 {
        let r = (-0.5 * self.law.drag * self.law.dt).exp();
        let loss = self.drag(r);
        self.kick();
        for v in &mut self.sites {
            v.q += self.law.dt * v.p
        }
        self.kick();
        loss + self.drag(r)
    }
    /// One sufficient bound on the margin below the first ridge over a
    /// whole interpolated step, for a pinned line without friction.
    pub fn clearance(&self) -> f64 {
        assert_eq!(self.law.drag, 0.);
        let dt = self.law.dt;
        let mut peak: f64 = 0.;
        for i in 1..self.sites.len() - 1 {
            let Rotor { q, p } = self.sites[i];
            let a = self.acceleration(i);
            let end = q + dt * (p + 0.5 * dt * a);
            peak = peak.max(q.abs().max(end.abs()) + a.abs() * dt * dt / 8.);
        }
        PI - peak
    }
}
