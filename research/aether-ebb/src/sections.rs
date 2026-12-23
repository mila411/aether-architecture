//! A small signed area can be the difference of two large, almost
//! opposite motions. Preserve it as a conservative variable between
//! smooth knots moving with the mean. No knot survives its absorption.
use crate::{energy::Dyadic, minima::Certificate, Arc, Result};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sections {
    speed: f64,
    // Differences between these values give twice the current integral
    // of u-speed. A common additive constant has no meaning.
    levels: Vec<Option<Dyadic>>,
}
impl Sections {
    pub fn new(a: &[Arc], c: Certificate) -> Option<Self> {
        if c.offset != 0. || a.len() < 3 {
            return None;
        }
        let speed = c.anchor;
        let centre = Dyadic::of(speed);
        let mut level = Dyadic::of(0.);
        let mut levels = vec![];
        let mut prev = a.last()?.finish;
        for p in a {
            levels.push((p.start == speed && prev == speed).then_some(level));
            let sum = Dyadic::of(p.start)
                .sub(centre)?
                .add(Dyadic::of(p.finish).sub(centre)?)?;
            level = level.add(Dyadic::of(p.width).mul(sum)?)?;
            prev = p.finish;
        }
        // Check periodicity exactly before taking differences across the cut.
        if level.value()? != 0. {
            return None;
        }
        Self::rebase(speed, levels)
    }
    fn rebase(speed: f64, mut levels: Vec<Option<Dyadic>>) -> Option<Self> {
        let mut anchors = levels.iter().flatten();
        let first = *anchors.next()?;
        anchors.next()?;
        for h in levels.iter_mut().flatten() {
            *h = h.sub(first)?;
        }
        Some(Self { speed, levels })
    }
    pub fn project(&self, keep: &[usize]) -> Option<Self> {
        if keep.len() < 3 {
            return None;
        }
        let mut prev = *keep.last()?;
        let mut levels = vec![];
        for &i in keep {
            // Retain a seam only while both original sides remain smooth.
            levels.push(if (prev + 1) % self.levels.len() == i {
                self.levels[i]
            } else {
                None
            });
            prev = i;
        }
        Self::rebase(self.speed, levels)
    }
    // Two expanding sides of one jump between smooth, co-moving knots.
    // View either leg from its own outer end, reversing the sign of u
    // and the direction of x together for the second leg.
    pub fn leg(&self, a: &[Arc], i: usize) -> Option<Leg> {
        let n = a.len();
        let left = a[i].start == self.speed;
        let j = if left { i } else { (i + n - 1) % n };
        let k = (j + 1) % n;
        let area = self.levels[(j + 2) % n]?.sub(self.levels[j]?)?.value()?;
        let m = a[i].slope();
        let other = if left { k } else { j };
        let p = a[other].slope();
        if m <= 0. || p <= 0. || a[j].finish <= a[k].start {
            return None;
        }
        let width = a[j].width + a[k].width;
        let signed = if left { area } else { -area };
        let excess = signed / width / width;
        // Near a short leg's extinction the ordinary width test is
        // better conditioned. Use the integral for the long flight.
        if !excess.is_finite() || (area != 0. && excess == 0.) || excess.abs() > 0.5 * m.min(p) {
            return None;
        }
        Some(Leg {
            left,
            speed: self.speed,
            width,
            m,
            p,
            excess,
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Leg {
    left: bool,
    speed: f64,
    width: f64,
    m: f64,
    p: f64,
    excess: f64,
}
impl Leg {
    pub fn end(self) -> f64 {
        if self.excess < 0. {
            -1. / self.excess - 1. / self.p
        } else {
            f64::INFINITY
        }
    }
    pub fn at(self, t: f64) -> Result<Arc> {
        let m = self.m / (1. + self.m * t);
        let p = self.p / (1. + self.p * t);
        // Solve m z^2 - p (1-z)^2 = excess for the fraction z.
        let s = m.max(p);
        let (l, r, h) = (m / s, p / s, self.excess / s);
        let z = (r + h) / (r + (l * r + h * (l - r)).sqrt());
        if !(z > 0. && z <= 1. + 256. * f64::EPSILON) {
            return Err("unresolved signed section");
        }
        let width = self.width * z.min(1.);
        let d = m * width;
        let (start, finish) = if self.left {
            (self.speed, self.speed + d)
        } else {
            (self.speed - d, self.speed)
        };
        if finish <= start {
            return Err("section below velocity resolution");
        }
        Ok(Arc {
            width,
            start,
            finish,
        })
    }
}
