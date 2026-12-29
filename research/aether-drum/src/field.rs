//! Prepare one incoming light field on a material strip. Plane j is
//! initially j + 1/2 free-flight cells from the entrance. The time-like
//! coordinate of a plane is just free-flight distance divided by c.
use crate::{Result, Sum, C, LENGTH};
use std::f64::consts::PI;

pub const SOURCE_MASS: f64 = 8.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid(usize, usize);
impl Grid {
    pub fn new(n: usize) -> Result<Self> {
        Self::ring(n, LENGTH)
    }
    pub fn ring(n: usize, length: usize) -> Result<Self> {
        if !(8..=32).contains(&length) || length % 2 != 0 {
            return Err("expected an even circumference in 8..32");
        }
        if !(8..=512).contains(&n) || n % 4 != 0 {
            return Err("need 8..512 cells per unit in groups of four");
        }
        Ok(Self(n, length))
    }
    pub fn rate(self) -> usize {
        self.0
    }
    pub fn len_x(self) -> usize {
        self.1 * self.0
    }
    pub fn h(self) -> f64 {
        1. / self.0 as f64
    }
    pub fn length(self) -> f64 {
        self.1 as f64
    }
    pub fn x(self, i: usize) -> f64 {
        (i as f64 + 0.5) * self.h() - self.length() / 2.
    }
    pub fn steps(self, span: f64) -> Result<usize> {
        let t = span * self.0 as f64;
        if !t.is_finite()
            || t.round() < 1.
            || span <= 0.
            || span > 64.
            || (t - t.round()).abs() > 1e-9
        {
            return Err("duration must cover a whole number of steps within 64 units");
        }
        Ok(t.round() as usize)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub i: usize,
    /// Signed amplitude times sqrt(dt). Its square is energy per unit length.
    pub a: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub(crate) grid: Grid,
    pub(crate) planes: Vec<Vec<Sample>>,
}

/// A launch block initially at rest takes the opposite momentum and is
/// then removed. The supply pays for the field and for that recoil.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Charge {
    pub light: f64,
    pub recoil: f64,
    pub price: f64,
}

impl Field {
    /// Sample the total signed field once. Neither the decomposition nor
    /// the closure survives preparation. A dark plane costs no storage per site.
    pub fn sample(
        grid: Grid,
        span: f64,
        mut amplitude: impl FnMut(f64, f64) -> f64,
    ) -> Result<Self> {
        let steps = grid.steps(span)?;
        let mut planes = Vec::with_capacity(steps);
        let mut count = 0;
        let scale = grid.h().sqrt();
        for j in 0..steps {
            let z = (j as f64 + 0.5) * grid.h();
            let mut row = Vec::new();
            for i in 0..grid.len_x() {
                let raw = amplitude(grid.x(i), z);
                let a = raw * scale;
                if !a.is_finite() || !(a * a).is_finite() {
                    return Err("non-finite field");
                }
                if raw != 0. {
                    if !(a * a * grid.h()).is_normal() || count >= 4_000_000 {
                        return Err("field below range or too large");
                    }
                    row.push(Sample { i, a });
                    count += 1;
                }
            }
            planes.push(row);
        }
        let field = Self { grid, planes };
        if !field.charge().price.is_finite() {
            return Err("launch energy overflow");
        }
        Ok(field)
    }
    pub fn planes(&self) -> &[Vec<Sample>] {
        &self.planes
    }
    pub fn charge(&self) -> Charge {
        let mut sum = Sum::default();
        for s in self.planes.iter().flatten() {
            sum.add(s.a * s.a)
        }
        let light = sum.get() * self.grid.h();
        let recoil = -light / C;
        Charge {
            light,
            recoil,
            price: light + recoil * recoil / (2. * SOURCE_MASS),
        }
    }
    /// This adjustment belongs to preparation, before the source is paid.
    pub fn priced(mut self, energy: f64) -> Result<Self> {
        let raw = self.charge().light;
        if !(energy > 0. && energy.is_finite() && raw > 0.) {
            return Err("cannot normalize absent light");
        }
        let scale = (energy / raw).sqrt();
        for s in self.planes.iter_mut().flatten() {
            s.a *= scale;
            if !(s.a * s.a * self.grid.h()).is_normal() {
                return Err("rescaled site outside energy range");
            }
        }
        let c = self.charge();
        if !(c.price.is_finite() && c.light > 0. && (c.light - energy).abs() <= 2e-13 * energy) {
            return Err("unresolved field normalization");
        }
        Ok(self)
    }
}

/// A finite illumination on the initial optical strip. This object is
/// consumed in preparing the field. It has no place in the equations of motion.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: f64,
    pub start: f64,
    pub width: f64,
    pub duration: f64,
    pub amplitude: f64,
}

fn bump(q: f64, width: f64) -> f64 {
    if 2. * q.abs() >= width {
        0.
    } else {
        (2. / width).sqrt() * (PI * q / width).cos()
    }
}
impl Spot {
    pub fn new(x: f64, start: f64, amplitude: f64) -> Self {
        Self {
            x,
            start,
            width: 0.5,
            duration: 0.5,
            amplitude,
        }
    }
    pub fn value(self, grid: Grid, x: f64, z: f64) -> f64 {
        let mut d = (x - self.x).abs();
        d = d.min(grid.length() - d);
        self.amplitude
            * bump(d, self.width)
            * bump(z - self.start - self.duration / 2., self.duration)
    }
}
pub fn prepare(grid: Grid, span: f64, spots: &[Spot]) -> Result<Field> {
    for s in spots {
        if !(s.width >= 2. * grid.h()
            && s.width <= grid.length()
            && s.x.abs() <= grid.length() / 2.
            && s.start >= 0.
            && s.duration >= 2. * grid.h()
            && s.start + s.duration <= span
            && s.amplitude.is_finite())
        {
            return Err("invalid optical footprint");
        }
    }
    Field::sample(grid, span, |x, z| {
        spots.iter().map(|b| b.value(grid, x, z)).sum()
    })
}
