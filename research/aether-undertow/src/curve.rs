//! A constitutive control. The carrier's unit direction turns continuously
//! in the x-y plane. There is still a continuum of initial directions.
use crate::{Profile, Reading};

#[derive(Debug, Clone, Copy)]
pub struct Bend {
    pub rate: f64,
}
impl Bend {
    /// Coefficients of the initial direction cosines in axial displacement.
    /// The straight law is the continuous zero-rate limit.
    pub fn shift(self, age: f64) -> (f64, f64) {
        if self.rate == 0. {
            return (age, 0.);
        }
        let (s, c) = (self.rate * age / 2.).sin_cos();
        let d = 2. * s / self.rate;
        (d * c, -d * s)
    }

    pub fn span(self, age: f64) -> f64 {
        let (a, b) = self.shift(age);
        a.hypot(b)
    }

    /// Isotropy identifies the displacement distribution. The flux also
    /// needs the projection of the current direction on that displacement.
    pub fn read(self, p: &Profile, x: f64, age: f64) -> Reading {
        let (a, b) = self.shift(age);
        let d = a.hypot(b);
        let mut r = p.read(x, d);
        if d > 0. {
            let (s, c) = (self.rate * age).sin_cos();
            let dot = (a * c - b * s) / d;
            r.flux *= dot;
            r.energy_flux *= dot;
        }
        r
    }

    /// Independent surface quadrature. Advance the actual initial direction
    /// in the plane. Do not rotate the integration axis onto displacement.
    pub fn sphere(self, p: &Profile, x: f64, age: f64, n: usize) -> Reading {
        assert!((1..=2048).contains(&n));
        let (s, c) = (self.rate * age).sin_cos();
        let mut out = Reading::default();
        let w = 1. / (2 * n * n) as f64;
        for i in 0..n {
            let a = (2. * i as f64 + 1.) / n as f64 - 1.;
            let radius = (1. - a * a).sqrt();
            for j in 0..2 * n {
                let b = radius * (std::f64::consts::PI * (j as f64 + 0.5) / n as f64).cos();
                let now = a * c - b * s;
                let shift = if self.rate == 0. {
                    a * age
                } else {
                    (a * s + b * (c - 1.)) / self.rate
                };
                let f = p.at(x - shift);
                out.light += w * f;
                out.flux += w * f * now;
                out.energy += w * f * f / 2.;
                out.energy_flux += w * f * f * now / 2.;
            }
        }
        out
    }

    /// A cold fundamental wave with a continuous distribution of rates
    /// from rate to rate*(1+spread). Integrate amplitude before squaring.
    pub fn broadened(self, half: f64, age: f64, spread: f64, steps: usize) -> f64 {
        assert!(half > 0. && spread >= 0. && (1..=65536).contains(&steps));
        let f = |i: usize| {
            let rate = self.rate * (1. + spread * (i as f64 / (2 * steps) as f64));
            let q = std::f64::consts::PI * Bend { rate }.span(age) / half;
            if q == 0. {
                1.
            } else {
                q.sin() / q
            }
        };
        let mut sum = f(0) + f(2 * steps);
        for j in 1..2 * steps {
            sum += if j % 2 == 0 { 2. } else { 4. } * f(j)
        }
        sum / (6 * steps) as f64
    }
}
