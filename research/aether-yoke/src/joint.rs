//! One slider per transverse mode and a single angle in the plane of
//! the two ports. A strip contains velocities. Its power is their squared norm.
use crate::Result;
use std::f64::consts::FRAC_PI_4;

pub const MODES: usize = 3;
pub type Field = [f64; MODES];
pub type Ends = [Field; 2];

pub fn power(a: Field) -> f64 {
    dot(a, a)
}

fn dot(a: Field, b: Field) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bearing {
    Locked(f64),
    Free { inertia: f64, drag: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    bearing: Bearing,
    angle: f64,
    speed: f64,
    slider: Field,
    heat: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Scatter {
    pub out: Ends,
    /// Connect a matched line here in place of the local brake.
    /// Its energy is exactly the amount reported in heat.
    pub takeoff: f64,
    /// Signed energy from each pair of lines into the common bearing.
    pub work: Field,
    pub heat: f64,
    pub residual: f64,
    pub chord_error: f64,
    pub iterations: u8,
}

struct Chord {
    delta: Field,
    out: Ends,
    next: f64,
}

impl Bearing {
    pub fn start(self) -> Result<Joint> {
        let angle = match self {
            Self::Locked(a) if a.is_finite() && a.abs() <= std::f64::consts::PI => a,
            Self::Free { inertia, drag }
                if (1e-6..=100.).contains(&inertia) && (0.0..=100.).contains(&drag) =>
            {
                FRAC_PI_4
            }
            _ => return Err("invalid bearing"),
        };
        Ok(Joint {
            bearing: self,
            angle,
            speed: 0.,
            slider: [0.; MODES],
            heat: 0.,
        })
    }
}

impl Joint {
    pub fn angle(self) -> f64 {
        self.angle
    }
    pub fn speed(self) -> f64 {
        self.speed
    }
    pub fn slider(self) -> Field {
        self.slider
    }
    pub fn heat(self) -> f64 {
        self.heat
    }
    pub fn kinetic(self) -> f64 {
        match self.bearing {
            Bearing::Locked(_) => 0.,
            Bearing::Free { inertia, .. } => 0.5 * inertia * self.speed * self.speed,
        }
    }
    pub fn ends(self) -> Ends {
        let (s, c) = self.angle.sin_cos();
        [c, s].map(|n| self.slider.map(|x| n * x))
    }
    // For the chord from Y=n(theta)X to Y', the midpoint components
    // of (Y'-Y)/h are 2 n.a and omega Z. The contact force a-b has
    // no tangential component. The other component turns the bearing.
    fn chord(self, a: Ends, h: f64, omega: f64) -> Result<Chord> {
        let half = h * omega * 0.5;
        if !half.is_finite() || half.abs() >= 0.25 {
            return Err("refine the angular step");
        }
        let (s, c) = (self.angle + half).sin_cos();
        let sinc = if half == 0. { 1. } else { half.sin() / half };
        let mut delta = [0.; MODES];
        let mut z = [0.; MODES];
        let mut normal = [0.; MODES];
        let mut out = [[0.; MODES]; 2];
        for k in 0..MODES {
            let along = c * a[0][k] + s * a[1][k];
            normal[k] = c * a[1][k] - s * a[0][k];
            delta[k] = 2. * h * along / half.cos();
            z[k] = sinc * (self.slider[k] + 0.5 * delta[k]);
            let across = omega * z[k] - normal[k];
            out[0][k] = c * along - s * across;
            out[1][k] = s * along + c * across;
        }
        let next = match self.bearing {
            Bearing::Locked(_) => 0.,
            Bearing::Free { inertia, drag } => {
                (2. * inertia * self.speed + 2. * h * dot(z, normal))
                    / (2. * inertia + h * (drag + power(z)))
            }
        };
        Ok(Chord { delta, out, next })
    }

    /// A discrete work identity, including finite angular increments.
    /// Reject an unresolved strip without advancing the state.
    pub fn scatter(&mut self, a: Ends, h: f64) -> Result<Scatter> {
        if !(h > 0. && h <= 0.125 && power(a[0]) + power(a[1]) <= 128.) {
            return Err("invalid joint illumination");
        }
        let mut omega = self.speed;
        for iterations in 1..=32 {
            let Chord { delta, out, next } = self.chord(a, h, omega)?;
            if (next - omega).abs() > 4e-15 * (1. + omega.abs()) {
                omega = next;
                continue;
            }
            let takeoff = match self.bearing {
                Bearing::Locked(_) => 0.,
                Bearing::Free { drag, .. } => drag.sqrt() * omega,
            };
            let heat = h * takeoff * takeoff;
            let moved = Self {
                angle: self.angle + h * omega,
                speed: 2. * omega - self.speed,
                slider: std::array::from_fn(|i| self.slider[i] + delta[i]),
                heat: self.heat + heat,
                ..*self
            };
            let before = self.ends();
            let after = moved.ends();
            let mut chord_error: f64 = 0.;
            for i in 0..2 {
                for k in 0..MODES {
                    let d = after[i][k] - before[i][k] - h * (a[i][k] + out[i][k]);
                    chord_error = chord_error.max(d.abs());
                }
            }
            let work: Field = std::array::from_fn(|k| {
                h * (a[0][k].powi(2) + a[1][k].powi(2) - out[0][k].powi(2) - out[1][k].powi(2))
            });
            let residual = work.iter().sum::<f64>() - heat - (moved.kinetic() - self.kinetic());
            if !(residual.abs() < 2e-12 && chord_error < 2e-12 && moved.heat.is_finite()) {
                return Err("joint work or displacement did not close");
            }
            *self = moved;
            return Ok(Scatter {
                out,
                work,
                takeoff,
                heat,
                residual,
                chord_error,
                iterations,
            });
        }
        Err("joint iteration did not settle")
    }
}
