//! A different medium. Exact continuous solutions with the same optical
//! history and pointwise initial energy. No lattice or sampling clock
//! enters the differential equation. The signed light is velocity 0.
use crate::Result;
use std::f64::consts::FRAC_1_SQRT_2;

pub type Triple = [f64; 3];
pub const B: f64 = 1.5 * FRAC_1_SQRT_2;
pub const G: [Triple; 3] = [[2.5, B, B], [B, 1.5, 0.], [B, 0., 1.75]];
pub const K: Triple = [0., 1., 0.75];

fn dot(x: Triple, y: Triple) -> f64 {
    x.into_iter().zip(y).map(|(a, b)| a * b).sum()
}
fn stress(dx: Triple) -> Triple {
    G.map(|row| dot(row, dx))
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Branch {
    First,
    Second,
}
impl Branch {
    pub fn slot(self) -> usize {
        match self {
            Self::First => 1,
            Self::Second => 2,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub displacement: Triple,
    pub velocity: Triple,
    pub gradient: Triple,
}
impl Field {
    pub fn light(self) -> f64 {
        self.velocity[0]
    }
    pub fn energy(self) -> f64 {
        let restoring = dot(self.displacement.map(|s| s * s), K);
        (dot(self.velocity, self.velocity) + dot(self.gradient, stress(self.gradient)) + restoring)
            / 2.
    }
    pub fn flux(self) -> f64 {
        -dot(self.velocity, stress(self.gradient))
    }
}

/// Evolve one mode in the *same* material by a convergent power series.
/// The short-time control below adds an optical coupling at k=2.
/// This procedure knows neither the closed forms nor their frequencies.
pub fn mode(k: u8, t: f64, initial: Triple) -> Result<(Triple, Triple)> {
    if k > 2 || !(0.0..=1.0).contains(&t) || initial.iter().any(|x| !x.is_finite() || x.abs() > 4.)
    {
        return Err("short mode outside certified range");
    }
    let mut q = [0.; 3];
    let mut p = initial;
    let mut v = initial;
    for i in 0..24 {
        let l = f64::from(2 * i + 1);
        let elastic = stress(v);
        for j in 0..3 {
            q[j] += t * v[j] / l;
            v[j] = -(f64::from(k).powi(2) * elastic[j] + K[j] * v[j]) * t * t / (l * (l + 1.));
            p[j] += v[j];
        }
    }
    Ok((q, p))
}

/// The two preparations use unit amplitude for the cosine and the
/// uniform motion. Compare the labelled internal oscillator only in
/// the laboratory. The eye has access solely to the common velocity.
pub fn twin(which: Branch, x: f64, t: f64) -> Result<Field> {
    if !x.is_finite() || x.abs() > 1e4 || !t.is_finite() || t.abs() > 1e4 {
        return Err("position or time outside sample range");
    }
    let (sin, cos) = t.sin_cos();
    let (s2, c2) = (2. * t).sin_cos();
    let shape = |m: f64, n: f64| {
        [
            (m - n) * 0.5,
            (m + n) * 0.5 * FRAC_1_SQRT_2,
            (m + n) * 0.5 * FRAC_1_SQRT_2,
        ]
    };
    let v = shape(c2, cos);
    let u = shape(0.5 * s2, sin);
    let mut displacement = u.map(|f| x.cos() * f);
    let mut velocity = v.map(|f| x.cos() * f);
    let gradient = u.map(|f| -x.sin() * f);
    let i = which.slot();
    let w = K[i].sqrt();
    displacement[i] += (w * t).sin() / w;
    velocity[i] += (w * t).cos();
    Ok(Field {
        displacement,
        velocity,
        gradient,
    })
}
/// Replace the constant velocity by 1 + epsilon cos(2x). Both initial
/// energy profiles still agree, now the extra motion becomes visible.
pub fn perturbed(which: Branch, x: f64, t: f64, epsilon: f64) -> Result<Field> {
    let mut y = twin(which, x, t)?;
    let mut velocity = [0.; 3];
    velocity[which.slot()] = epsilon;
    let (q, p) = mode(2, t, velocity)?;
    for j in 0..3 {
        y.displacement[j] += q[j] * (2. * x).cos();
        y.velocity[j] += p[j] * (2. * x).cos();
        y.gradient[j] -= 2. * q[j] * (2. * x).sin();
    }
    Ok(y)
}
