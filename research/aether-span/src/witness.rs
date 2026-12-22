//! An elastic record written at a local birth. Nothing queues a mark.
//! The four oscillating components have identical propagation by default.
use crate::{field::*, readout::*};
use std::f64::consts::PI;

/// The transducer only sees a site's stars before and after a drift.
pub fn births(old: &[f64], new: &[Motion]) -> Vec<usize> {
    assert_eq!(old.len(), new.len());
    (1..new.len() - 1)
        .filter(|&i| {
            let x = new[i].q.abs();
            x >= PI
                && x > new[i - 1].q.abs()
                && x > new[i + 1].q.abs()
                && old[i - 1].abs() < PI
                && old[i].abs() < PI
                && old[i + 1].abs() < PI
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Echo {
    pub mark: Option<Mark>,
    /// Quadratic magnitude of the reference polarization at this point.
    pub reference: f64,
    /// Relative disagreement between the position and momentum vectors.
    pub scatter: f64,
}

pub fn decode(v: [Motion; 4]) -> Echo {
    let a = v[0];
    let reference = a.q * a.q + a.p * a.p;
    let mut e = Echo {
        reference,
        ..Echo::default()
    };
    if reference < 1e-16 {
        return e;
    }
    let image = std::array::from_fn(|j| {
        let b = v[j + 1];
        (a.q * b.q + a.p * b.p) / reference
    });
    let mut norm = reference;
    let mut miss = 0.;
    for (x, t) in v[1..].iter().zip(image) {
        norm += x.q * x.q + x.p * x.p;
        miss += (x.q - t * a.q).powi(2) + (x.p - t * a.p).powi(2);
    }
    e.scatter = (miss / norm).sqrt();
    if e.scatter <= 0.01 {
        e.mark = Mark::encode(image)
    }
    e
}

#[derive(Clone, Debug)]
pub struct Record {
    pub modes: [Line; 4],
    pub angle: f64,
    pub drag: f64,
    pub heat: f64,
}
impl Record {
    pub fn new(pair: &Pair, angle: f64, split: f64) -> Self {
        assert!(angle.is_finite());
        let half = pair.rule.sites.len() / 2;
        let modes = std::array::from_fn(|j| {
            let k = pair.rule.bond() * (1. + split * j as f64);
            assert!(pair.dt * (1. + 4. * k).sqrt() < 2.);
            Line::new(half, k, false)
        });
        Self {
            modes,
            angle,
            drag: 0.,
            heat: 0.,
        }
    }
    pub fn step(&mut self, dt: f64) {
        assert!(self.drag >= 0. && self.drag.is_finite());
        let f = (-0.5 * self.drag * dt).exp();
        let damp = |m: &mut Line| {
            if f == 1. {
                return 0.;
            }
            let mut sum = 0.;
            for v in &mut m.sites {
                sum += v.p * v.p;
                v.p *= f
            }
            0.5 * (1. - f * f) * sum
        };
        for m in &mut self.modes {
            self.heat += damp(m);
            m.step(dt);
            self.heat += damp(m);
        }
    }
    pub fn energy(&self) -> f64 {
        self.modes.iter().map(Line::energy).sum()
    }
    pub fn read(&self, i: usize) -> Echo {
        decode(std::array::from_fn(|j| self.modes[j].sites[i]))
    }
    /// Rotate the local velocity of the newly visible second field into
    /// the direction [1, |q|, sqrt K, sqrt G]. An old wave can return work.
    pub fn write(&mut self, i: usize, eye: &mut Motion, mark: Mark) -> f64 {
        let [a, b, c] = mark.values();
        let mut dir = [1., a, b, c];
        let norm = (1. + a * a + b * b + c * c).sqrt();
        for d in &mut dir {
            *d /= norm
        }
        let (sin, cos) = self.angle.sin_cos();
        let old = eye.p;
        let proj: f64 = self
            .modes
            .iter()
            .zip(dir)
            .map(|(m, d)| m.sites[i].p * d)
            .sum();
        eye.p = cos * old - sin * proj;
        let change = sin * old + (cos - 1.) * proj;
        for (mode, d) in self.modes.iter_mut().zip(dir) {
            mode.sites[i].p += change * d;
        }
        0.5 * (old - eye.p) * (old + eye.p)
    }
    pub(crate) fn touch(&mut self, i: usize, eye: &mut Motion, now: Option<Mark>) -> Contact {
        let echo = self.read(i);
        let paid = now.map_or(0., |m| self.write(i, eye, m));
        Contact {
            input: Input {
                trace: echo.mark,
                now,
            },
            echo,
            paid,
        }
    }
    /// Apply the same writing law to (p_a+p_b)/sqrt(2). Both eyes read
    /// the old echo and the same local ruler before this rotation.
    pub fn coincide(
        &mut self,
        i: usize,
        a: &mut Motion,
        b: &mut Motion,
        now: Option<Mark>,
    ) -> Contact {
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let before = s * (a.p + b.p);
        let mut mode = Motion { p: before, q: 0. };
        let c = self.touch(i, &mut mode, now);
        let change = s * (mode.p - before);
        a.p += change;
        b.p += change;
        c
    }
    pub fn erase(&mut self) -> f64 {
        let e = self.energy();
        for m in &mut self.modes {
            m.sites.fill(Motion::default())
        }
        e
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub input: Input,
    pub echo: Echo,
    pub paid: f64,
}

#[derive(Clone, Debug)]
pub struct World {
    pub pair: Pair,
    pub record: Option<Record>,
}
impl World {
    pub fn new(pair: Pair, angle: f64, split: f64) -> Self {
        let record = (angle != 0.).then(|| Record::new(&pair, angle, split));
        Self { pair, record }
    }
    pub fn energy(&self) -> f64 {
        self.pair.energy() + self.record.as_ref().map_or(0., Record::energy)
    }
    pub fn heat(&self) -> f64 {
        self.record.as_ref().map_or(0., |r| r.heat)
    }
    /// Every site uses the same rule, even when several qualify on a step.
    /// Writes at different sites touch disjoint velocities.
    pub fn advance(&mut self, previous: &mut Vec<f64>) -> Vec<(usize, Contact)> {
        previous.clear();
        previous.extend(self.pair.eye.sites.iter().map(|v| v.q));
        self.pair.step();
        if let Some(r) = &mut self.record {
            r.step(self.pair.dt)
        }
        self.exchange(previous, Line::sample)
    }
    pub(crate) fn exchange(
        &mut self,
        previous: &[f64],
        sample: impl Fn(&Line, usize) -> [f64; 3],
    ) -> Vec<(usize, Contact)> {
        births(previous, &self.pair.eye.sites)
            .into_iter()
            .map(|i| {
                let now = Mark::encode(sample(&self.pair.rule, i));
                let contact = match self.record.as_mut() {
                    Some(r) => r.touch(i, &mut self.pair.eye.sites[i], now),
                    None => Contact {
                        input: Input { trace: None, now },
                        echo: Echo::default(),
                        paid: 0.,
                    },
                };
                (i, contact)
            })
            .collect()
    }
}
