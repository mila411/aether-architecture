//! Two quadratures, no uniform velocity. The common mode exchanges
//! energy with a massive junction. A separate port can spend the
//! antisymmetric mode in a short and a long path. Their light feeds
//! two leaky stores. Neither store knows the path length or the phase.
use crate::{crossing::power, loop_line::Shape, Result};
use std::f64::consts::{PI, TAU};

const W: f64 = 5. / 3.;
const EXTRA: f64 = 1. / 256.;
const LEAK: f64 = 0.25;
fn tau() -> f64 {
    3_f64.sqrt() * 3. / 5.
}
pub type Pair = [f64; 2];
fn plus([a, b]: Pair, [x, y]: Pair) -> Pair {
    [a + x, b + y]
}
fn scale([a, b]: Pair, s: f64) -> Pair {
    [a * s, b * s]
}
fn minus(a: Pair, b: Pair) -> Pair {
    plus(a, scale(b, -1.))
}
fn rotate(x: f64, a: f64) -> Pair {
    [a * x.cos(), a * x.sin()]
}
fn stretch([x, y]: Pair) -> Pair {
    [x, y * (1. + EXTRA).sqrt()]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Empty,
    Filled,
}

#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    m: f64,
    length: f64,
    eta: f64,
    gamma: f64,
    arm: Arm,
    sign: f64,
    mirror: f64,
    amplitude: f64,
}
#[derive(Debug, Clone, Copy)]
pub struct Record {
    pub incoming: [Pair; 2],
    pub outgoing: [Pair; 2],
    pub velocity: Pair,
    pub kinetic: f64,
    pub on_ring: f64,
    pub in_arm: f64,
    pub power: Pair,
    pub stored: Pair,
    pub radiated: Pair,
}
impl Record {
    pub fn total(self) -> f64 {
        self.kinetic
            + self.on_ring
            + self.in_arm
            + self.stored.iter().sum::<f64>()
            + self.radiated.iter().sum::<f64>()
    }
    /// Two equal unit-torque drives on opposite sides of a differential.
    /// Both charges matter. Their displacement difference is the output.
    pub fn travel(self) -> f64 {
        self.radiated[0] - self.radiated[1]
    }
    pub fn outputs(self) -> Pair {
        scale(self.stored, LEAK)
    }
    pub fn contrast(self) -> f64 {
        LEAK * (self.stored[0] - self.stored[1])
    }
}

// The odd component rotates on a circle, the common component on
// an ellipse. Equal odd energies hold pointwise in both preparations.
fn area(k: f64, a: f64, b: f64) -> f64 {
    if k == 0. {
        b - a
    } else {
        (k * a).exp() * (k * (b - a)).exp_m1() / k
    }
}
fn common(t: f64) -> f64 {
    let h = 2. * W;
    4. * ((1. + EXTRA / 2.) * TAU - EXTRA * 0.5 * ((h * (t + TAU)).sin() - (h * t).sin()) / h)
}

impl Orbit {
    /// The antisymmetric mode has one round-trip transmission
    /// amplitude sqrt(1-eta). Its decay is fixed by that material.
    pub fn new(shape: Shape, eta: f64, length: f64, arm: Arm) -> Result<Self> {
        if !(0.0..=0.96).contains(&eta) || !(0.0..=TAU).contains(&length) {
            return Err("invalid tap or path length");
        }
        let m = match shape {
            Shape::Single => 2.,
            Shape::Double => 1.,
        };
        let gamma = -(-eta).ln_1p() / (2. * TAU);
        Ok(Self {
            m,
            length,
            eta,
            gamma,
            arm,
            sign: 1.,
            mirror: 1.,
            amplitude: 1.,
        })
    }
    /// Resource-matched control. Scaling changes the prepared field
    /// before any reading. Include all light already in the long arm.
    pub fn matched(mut self) -> Self {
        self.amplitude = 1.;
        self.amplitude = (PI / self.prepared_odd()).sqrt();
        self
    }
    pub fn prepared_odd(self) -> f64 {
        let arm = if self.arm == Arm::Filled {
            self.eta * self.odd_energy(-self.length, 0.)
        } else {
            0.
        };
        2. * self.odd_energy(0., TAU) + arm
    }
    pub fn reversed(mut self) -> Self {
        self.sign *= -1.;
        self
    }
    pub fn mirrored(mut self) -> Self {
        self.mirror *= -1.;
        self
    }
    pub fn decay(self) -> f64 {
        self.gamma
    }
    /// Both stores eventually empty. Keep zero tap separate from its
    /// one-sided limit. A vanishingly small tap needs unbounded time.
    pub fn lifetime_travel(self) -> f64 {
        if self.eta == 0. {
            return 0.;
        }
        let exponent = if self.arm == Arm::Empty { -1. } else { 1. } * self.length * self.gamma;
        let budget = 2. * TAU * (self.eta / (-(-self.eta).ln_1p()));
        self.amplitude.powi(2) * budget * (self.m * self.length).cos() * exponent.exp()
    }
    fn odd(self, t: f64) -> Pair {
        rotate(
            self.m * t,
            self.amplitude * self.sign * self.mirror * (-self.gamma * t).exp(),
        )
    }
    fn odd_energy(self, a: f64, b: f64) -> f64 {
        self.amplitude.powi(2) * area(-2. * self.gamma, a, b)
    }
    fn budgets(self, t: f64) -> (Pair, Pair) {
        // The arm and the reservoirs are distinct. Empty reservoirs
        // at birth need no repeated preparation or reset.
        let lag = rotate(-self.m * self.length, (self.gamma * self.length).exp());
        let split = if self.arm == Arm::Filled {
            0.
        } else {
            self.length.min(t)
        };
        let mut absorbed = [0.; 2];
        let mut stored = [0.; 2];
        for (i, vec) in [plus([1., 0.], lag), minus([1., 0.], lag)]
            .into_iter()
            .enumerate()
        {
            let integral = |k| {
                self.amplitude.powi(2)
                    * self.eta
                    * 0.5
                    * (area(k, 0., split) + power(vec) * area(k, split, t))
            };
            absorbed[i] = integral(-2. * self.gamma);
            stored[i] = integral(LEAK - 2. * self.gamma) * (-LEAK * t).exp();
        }
        (stored, minus(absorbed, stored))
    }
    /// Exact solution. The only leading edge in the empty control
    /// is the time of flight down its initially vacant arm.
    pub fn at(self, t: f64) -> Result<Record> {
        if !(0.0..=256.).contains(&t) {
            return Err("outside observation range");
        }
        let b = stretch(rotate(W * t, 2. * self.sign));
        let velocity = stretch(rotate(W * t - PI / 3., 2. * self.sign));
        let d = self.odd(t);
        let scatter = minus(velocity, b);
        let residual = scale(d, (1. - self.eta).sqrt());
        let origin = if self.arm == Arm::Filled {
            t - self.length
        } else {
            (t - self.length).max(0.)
        };
        let delayed = if self.arm == Arm::Empty && t < self.length {
            [0.; 2]
        } else {
            self.odd(t - self.length)
        };
        let rates = [plus(d, delayed), minus(d, delayed)].map(|x| self.eta * power(x) / 2.);
        let (stored, radiated) = self.budgets(t);
        Ok(Record {
            incoming: [plus(b, d), minus(b, d)],
            outgoing: [plus(scatter, residual), minus(scatter, residual)],
            velocity,
            kinetic: tau() * power(velocity),
            on_ring: 2. * (common(t) + self.odd_energy(t, t + TAU)),
            in_arm: self.eta * self.odd_energy(origin, t),
            power: rates,
            stored,
            radiated,
        })
    }
}
