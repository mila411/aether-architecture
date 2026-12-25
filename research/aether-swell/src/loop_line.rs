//! Counterpropagating motion on a ring of circumference 2π.
//! The common velocity belongs to a mass of two at x=0. The time
//! coordinate is used only to evaluate the exact continuous solution.
use crate::Result;
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Single,
    Double,
}
impl std::str::FromStr for Shape {
    type Err = &'static str;
    fn from_str(v: &str) -> Result<Self> {
        match v {
            "one" => Ok(Self::Single),
            "two" => Ok(Self::Double),
            _ => Err("use one or two"),
        }
    }
}
pub const BIAS: f64 = 4.;
pub const CONTRAST: f64 = 0.375;

/// Two incident velocities. Reversing the contrast swaps the two sides.
/// These names refer to the lobe count at the standard contrast only.
pub fn incident(shape: Shape, c: f64, phase: f64) -> Result<[f64; 2]> {
    if !(-0.875..=0.875).contains(&c) || !phase.is_finite() || phase.abs() > 1e5 {
        return Err("invalid contrast or phase");
    }
    let b = BIAS + phase.cos();
    let d = difference(shape, c, phase);
    Ok([b + d, b - d])
}
fn difference(shape: Shape, c: f64, t: f64) -> f64 {
    c * match shape {
        Shape::Single => (2. * t).sin(),
        Shape::Double => (2. * t).cos(),
    }
}

#[derive(Clone, Debug)]
struct Wave {
    cos: f64,
    sin: f64,
    // Coefficients of the polynomial multiplying exp(-s).
    poly: Vec<f64>,
}
impl Wave {
    fn value(&self, s: f64) -> f64 {
        let p = self.poly.iter().rev().fold(0., |v, k| v * s + k);
        self.cos * s.cos() + self.sin * s.sin() + p * (-s).exp()
    }
    // For p'+p=2b the degree of the transient increases by one.
    fn inertial(&self, start: f64) -> Self {
        let cos = self.cos - self.sin;
        let mut poly = vec![start - cos];
        poly.extend(
            self.poly
                .iter()
                .enumerate()
                .map(|(i, x)| 2. * x / (i + 1) as f64),
        );
        Self {
            cos,
            sin: self.cos + self.sin,
            poly,
        }
    }
    fn scatter(&self, velocity: &Self) -> Self {
        let mut output = velocity.clone();
        output.cos -= self.cos;
        output.sin -= self.sin;
        for (v, b) in output.poly.iter_mut().zip(&self.poly) {
            *v -= b
        }
        output
    }
}

#[derive(Clone, Debug)]
pub struct Loop {
    // A flight repeats the geometry. The mass never resets at a seam.
    flights: Vec<(Wave, Wave)>,
}
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub incoming: [f64; 2],
    pub outgoing: [f64; 2],
    pub velocity: f64,
    pub acceleration: f64,
}
impl Contact {
    pub fn kinetic(self) -> f64 {
        self.velocity * self.velocity
    }
    pub fn transfer(self) -> f64 {
        2. * self.velocity * self.acceleration
    }
}
impl Loop {
    pub fn new(laps: usize) -> Result<Self> {
        if !(1..=12).contains(&laps) {
            return Err("use 1 to 12 circuits");
        }
        let mut flights = Vec::new();
        let mut b = Wave {
            cos: 1.,
            sin: 0.,
            poly: vec![],
        };
        let mut start = 2.;
        for _ in 0..=laps {
            let v = b.inertial(start);
            start = v.value(TAU);
            let outgoing = b.scatter(&v);
            flights.push((b, v));
            b = outgoing;
        }
        Ok(Self { flights })
    }

    pub fn initial_energy(c: f64) -> Result<f64> {
        incident(Shape::Single, c, 0.)?;
        Ok(2. * TAU * (BIAS * BIAS + 0.5 + c * c * 0.5) + (2. * (BIAS + 1.)).powi(2))
    }

    /// Uniform lower bound from the conserved H1 energy of the
    /// common deviation and the finite-interval trace inequality.
    pub fn floor(c: f64) -> Result<f64> {
        incident(Shape::Single, c, 0.)?;
        Ok(BIAS - ((TAU + 2.) / TAU.tanh()).sqrt() - c.abs())
    }

    pub fn at(&self, shape: Shape, c: f64, t: f64) -> Result<Contact> {
        if !(0.0..TAU * self.flights.len() as f64).contains(&t) || !(-0.875..=0.875).contains(&c) {
            return Err("outside the prepared ring or contrast");
        }
        let lap = (t / TAU).floor() as usize;
        let s = t - lap as f64 * TAU;
        let (common, body) = self.flights.get(lap).ok_or("outside prepared ring")?;
        let b = BIAS + common.value(s);
        let d = difference(shape, c, s);
        let v = 2. * BIAS + body.value(s);
        Ok(Contact {
            incoming: [b + d, b - d],
            outgoing: [v - b + d, v - b - d],
            velocity: v,
            acceleration: 2. * b - v,
        })
    }
    /// x is positive in the direction of the first characteristic.
    /// A point of the string is two distances still to travel.
    pub fn inside(&self, shape: Shape, c: f64, t: f64, x: f64) -> Result<[f64; 2]> {
        if !(0.0..=TAU).contains(&x) || t < 0. {
            return Err("outside the ring");
        }
        Ok([
            self.at(shape, c, t + (TAU - x))?.incoming[0],
            self.at(shape, c, t + x)?.incoming[1],
        ])
    }
}
