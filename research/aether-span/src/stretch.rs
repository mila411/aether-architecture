//! Optional axial motion. Each bond has stretch relative to its original
//! spacing. An overall multiplication of every physical length is immaterial.
use crate::{field::*, readout::*, witness::*};

#[derive(Clone, Debug)]
pub struct Axial {
    /// Displacement in units of an arbitrary original bond and its rate.
    pub points: Vec<Motion>,
    pub spring: f64,
    pub sensitivity: f64,
}
impl Axial {
    pub fn new(w: &World, spring: f64, sensitivity: f64) -> Self {
        Self::from_line(&w.pair.rule, spring, sensitivity)
    }
    pub fn from_line(line: &Line, spring: f64, sensitivity: f64) -> Self {
        assert!(spring > 0. && spring.is_finite() && sensitivity.is_finite());
        Self {
            points: vec![Motion::default(); line.sites.len()],
            spring,
            sensitivity,
        }
    }
    /// Advance a decoupled axis by itself. Return a lower bound for the
    /// spacing during this entire quadratic drift. Abort on loss of order.
    pub fn free_step(&mut self, dt: f64) -> Result<f64, usize> {
        assert!(self.sensitivity == 0. && dt > 0. && dt * self.spring.sqrt() < 1.);
        let end = self.points.len() - 1;
        let accel = |a: &Self, i: usize| {
            if i == 0 || i == end {
                0.
            } else {
                a.spring * (a.strain(i) - a.strain(i - 1))
            }
        };
        let mut floor = f64::INFINITY;
        let mut last = 0.;
        for j in 0..=end {
            let a = accel(self, j);
            self.points[j].p += dt * 0.5 * a;
            if j > 0 {
                let here = 1. + self.strain(j - 1);
                let there = here + dt * (self.points[j].p - self.points[j - 1].p);
                let low = here.min(there) - dt * dt * (a - last).abs() / 8.;
                if low <= 0. || !low.is_finite() {
                    return Err(j - 1);
                }
                floor = floor.min(low);
            }
            last = a;
        }
        for i in 1..end {
            self.points[i].q += dt * self.points[i].p;
        }
        for j in 1..end {
            self.points[j].p += dt * 0.5 * accel(self, j);
        }
        Ok(floor)
    }
    pub fn strain(&self, j: usize) -> f64 {
        self.points[j + 1].q - self.points[j].q
    }
    pub fn factor(&self, j: usize) -> f64 {
        (-self.sensitivity * self.strain(j)).exp()
    }
    /// Diagnostic embedding, known only to the bench. Interpolate within a bond.
    pub fn place(&self, j: f64) -> f64 {
        assert!(j >= 0. && j < (self.points.len() - 1) as f64);
        let i = j.floor() as usize;
        j + self.points[i].q + (j - i as f64) * self.strain(i)
    }
    pub fn extrema(&self) -> (f64, f64) {
        (0..self.points.len() - 1).fold((1., 1.), |(a, b), j| {
            let s = 1. + self.strain(j);
            (s.min(a), s.max(b))
        })
    }
    pub fn energy(&self) -> f64 {
        let k: f64 = self.points.iter().map(|m| m.p * m.p).sum();
        let v: f64 = (0..self.points.len() - 1)
            .map(|j| self.strain(j).powi(2))
            .sum();
        (k + self.spring * v) / 2.
    }
    /// Extra energy above the bare torsional law. Include heat separately.
    pub fn correction(&self, pair: &Pair) -> f64 {
        (0..self.points.len() - 1)
            .map(|i| {
                let a = pair.rule.bond();
                let diff = |l: &Line| l.sites[i + 1].q - l.sites[i].q;
                let turns = diff(&pair.rule).powi(2) + diff(&pair.eye).powi(2);
                0.5 * a * (self.factor(i) - 1.) * turns
            })
            .sum()
    }
    pub(crate) fn correction_for(&self, field: &Line) -> f64 {
        field
            .sites
            .windows(2)
            .enumerate()
            .map(|(i, q)| 0.5 * field.bond() * (self.factor(i) - 1.) * (q[0].q - q[1].q).powi(2))
            .sum()
    }
    /// The same detector uses the actual energy of its two neighbouring bonds.
    pub fn sample(&self, l: &Line, i: usize) -> [f64; 3] {
        if self.sensitivity == 0. {
            return l.sample(i);
        }
        let mut m = l.sample(i);
        let cost = |j: usize| self.factor(j) * (l.sites[j + 1].q - l.sites[j].q).powi(2);
        m[2] = (l.bond() * (cost(i - 1) + cost(i)) / 4.).sqrt();
        m
    }
    /// The original pair already applies the bare torsional force. Add the
    /// difference and both components of the axial force at the same instant.
    fn kick(&mut self, a: &mut Pair) {
        self.coupled_kick(a.dt, [&mut a.rule, &mut a.eye]);
    }
    pub(crate) fn coupled_kick<const N: usize>(&mut self, step: f64, mut fields: [&mut Line; N]) {
        let end = self.points.len() - 1;
        let dt = 0.5 * step;
        let k = fields[0].bond();
        assert!(fields
            .iter()
            .all(|m| m.bond() == k && m.sites.len() == self.points.len()));
        for i in 0..end {
            let f = self.factor(i);
            let mut force = self.spring * self.strain(i);
            if self.sensitivity != 0. {
                for m in &mut fields {
                    let d = m.sites[i + 1].q - m.sites[i].q;
                    let impulse = dt * k * (f - 1.) * d;
                    if i > 0 {
                        m.sites[i].p += impulse
                    }
                    if i + 1 < end {
                        m.sites[i + 1].p -= impulse
                    }
                    force -= 0.5 * self.sensitivity * k * f * d * d;
                }
            }
            if i > 0 {
                self.points[i].p += dt * force
            }
            if i + 1 < end {
                self.points[i + 1].p -= dt * force
            }
        }
    }
    /// Finish the mechanical step, but issue no geometric observation if
    /// a spacing is no longer positive. The caller must stop this run.
    pub fn advance(
        &mut self,
        w: &mut World,
        prior: &mut Vec<f64>,
    ) -> Result<Vec<(usize, Contact)>, usize> {
        self.mechanical(w, prior)?;
        Ok(w.exchange(prior, |l, i| self.sample(l, i)))
    }
    fn mechanical(&mut self, w: &mut World, prior: &mut Vec<f64>) -> Result<(), usize> {
        prior.clear();
        prior.extend(w.pair.eye.sites.iter().map(|m| m.q));
        self.kick(&mut w.pair);
        w.pair.step();
        for m in &mut self.points {
            m.q += w.pair.dt * m.p
        }
        self.kick(&mut w.pair);
        if let Some(record) = &mut w.record {
            record.step(w.pair.dt)
        }
        if let Some(index) = self
            .points
            .windows(2)
            .position(|p| (p[1].q - p[0].q) <= -1.)
        {
            return Err(index);
        }
        Ok(())
    }
    /// A different receiving organ. It feels the signed strain in its own
    /// two axial springs. The equilibrium reference is a material assumption.
    pub fn local_ratio(&self, i: usize) -> f64 {
        1. + (self.strain(i - 1) + self.strain(i)) * 0.5
    }
    pub fn with_strain(
        &mut self,
        w: &mut World,
        prior: &mut Vec<f64>,
    ) -> Result<Vec<(usize, Inspection)>, usize> {
        self.mechanical(w, prior)?;
        let contacts = w.exchange(prior, |l, i| {
            let here = Mark::encode(self.sample(l, i)).map(Mark::read);
            match here {
                Some(Reading::Present(s)) => [s.distance, s.width, self.local_ratio(i)],
                _ => [0.; 3],
            }
        });
        Ok(contacts
            .into_iter()
            .map(|(j, c)| {
                (
                    j,
                    Inspection {
                        old: c.input.trace.map(LocalScale),
                        new: c.input.now.map(LocalScale),
                        paid: c.paid,
                    },
                )
            })
            .collect())
    }
}

/// Four equal modes carry a reference and three bins, now D/M, W/M
/// and the local stretch. A zero span cannot certify a shape.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct LocalScale(pub Mark);
impl LocalScale {
    pub fn shape(self, use_strain: bool) -> Option<Shape> {
        self.scaled(|ratio| if use_strain { ratio } else { 1. })
    }
    /// Uniform frozen-strain approximation. Bond energy changes the
    /// torsional length in contacts by the square root of the stiffness ratio.
    pub fn material(self, beta: f64) -> Option<Shape> {
        self.scaled(|ratio| ratio * (-0.5 * beta * (ratio - 1.)).exp())
    }
    fn scaled(self, scale: impl FnOnce(f64) -> f64) -> Option<Shape> {
        let [d, w, ratio] = self.0.values();
        let f = scale(ratio);
        if !(w > 0. && ratio > 0. && f > 0. && (d * f).is_finite() && (w * f).is_finite()) {
            return None;
        }
        Some(Shape {
            distance: d * f,
            width: w * f,
        })
    }
}
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Inspection {
    pub old: Option<LocalScale>,
    pub new: Option<LocalScale>,
    pub paid: f64,
}
impl Inspection {
    pub fn material_changes(self, beta: f64) -> Option<[Change; 2]> {
        Some(self.old?.material(beta)?.changes(self.new?.material(beta)?))
    }
    pub fn changes(self, use_strain: bool) -> Option<[Change; 2]> {
        Some(
            self.old?
                .shape(use_strain)?
                .changes(self.new?.shape(use_strain)?),
        )
    }
}
