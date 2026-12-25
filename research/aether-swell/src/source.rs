//! Outgoing wave of a three-coordinate emitter. Its current state
//! specifies an amplitude and two internal rates, never an event list.
//! Elapsed time below evaluates the flow of an autonomous linear system.

use crate::Result;

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    z: [f64; 3],
    rate: f64,
}

/// Integral of t^n exp(-rate t) from zero. None is the whole half line.
/// A positive series avoids subtracting two nearly equal tail integrals.
fn moment(n: usize, rate: f64, end: Option<f64>) -> f64 {
    let all = [1., 1., 2., 6., 24.][n] / rate.powi(n as i32 + 1);
    let Some(t) = end else { return all };
    let x = t * rate;
    if x < 2.0 {
        let mut term = 1. / (n + 1) as f64;
        let mut sum = term;
        for j in 2..=32 {
            term *= x / (n + j) as f64;
            sum += term;
        }
        return (-x).exp() * t.powi(n as i32 + 1) * sum;
    }
    let mut term = 1.;
    let mut tail = term;
    for j in 1..=n {
        term *= x / j as f64;
        tail += term
    }
    all * (1. - tail * (-x).exp())
}

pub(crate) fn valid_age(t: f64) -> Result<()> {
    if (0.0..=256.).contains(&t) {
        Ok(())
    } else {
        Err("age must be between 0 and 256")
    }
}

impl Ray {
    pub fn new(z: [f64; 3], rate: f64) -> Result<Self> {
        if !(0.125..=8.).contains(&rate) || z.iter().any(|v| !v.is_finite() || v.abs() > 64.) {
            return Err("invalid emitter state or decay rate");
        }
        Ok(Self { z, rate })
    }
    pub fn amplitude(self) -> f64 {
        self.z[0]
    }
    pub fn modes(self) -> [f64; 3] {
        self.z
    }

    pub fn derivative(self) -> [f64; 3] {
        let [a, b, c] = self.z;
        [b - self.rate * a, 2. * c - self.rate * b, -self.rate * c]
    }

    pub fn travel(self, age: f64) -> Result<Self> {
        valid_age(age)?;
        Ok(self.advanced(age))
    }
    pub(crate) fn advanced(self, t: f64) -> Self {
        let e = (-self.rate * t).exp();
        let [a, b, c] = self.z;
        Self {
            z: [(a + t * (b + t * c)) * e, (b + 2. * t * c) * e, c * e],
            rate: self.rate,
        }
    }

    /// Positive Gram form. Its derivative is minus the square of the
    /// present output. On a prefilled string this is the energy ahead.
    pub fn stored(self) -> f64 {
        self.pair(self, None)
    }

    pub fn radiated(self, age: f64) -> Result<f64> {
        valid_age(age)?;
        Ok(self.pair(self, Some(age)))
    }
    pub(crate) fn pair(self, other: Self, end: Option<f64>) -> f64 {
        let mut dose = 0.;
        for (i, u) in self.z.into_iter().enumerate() {
            for (j, v) in other.z.into_iter().enumerate() {
                dose += u * v * moment(i + j, self.rate + other.rate, end)
            }
        }
        dose
    }
}

// The source age and the contact age below are coordinates of the
// preparation. The waves are already distributed along both lines.
pub fn first() -> Ray {
    Ray {
        z: [0., 4., 0.],
        rate: 1.,
    }
}
pub fn second() -> Ray {
    Ray {
        z: [0., 0., 0.2],
        rate: 0.4,
    }
    .advanced(0.5)
}
pub(crate) fn motion() -> Ray {
    // Solution of h' = first - h, h(0) = 0.
    Ray {
        z: [0., 0., 2.],
        rate: 1.,
    }
}
