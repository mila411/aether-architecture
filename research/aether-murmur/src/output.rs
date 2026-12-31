//! Two finite masses on frictionless guides. Each can only be pushed.
//! A load extension x contacts them through k [±x-q]_+²/2.
//! Their positions and speeds are the only extra dynamical coordinates.
use crate::{Chamber, State, Turn, HAND, TIP};

#[derive(Clone, Copy, Debug)]
pub struct Hardware {
    pub gap: f64,
    pub stiffness: f64,
    pub mass: f64,
}
impl Default for Hardware {
    fn default() -> Self {
        Self {
            gap: 1.5,
            stiffness: 4.,
            mass: 1.,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub distance: f64,
    pub speed: f64,
}

pub struct Machine<'a> {
    w: &'a Chamber,
    state: State,
    unit: f64,
    hardware: Hardware,
    // Negative side first, both coordinates positive outwards.
    bodies: [Body; 2],
}
const SIGNS: [f64; 2] = [-1., 1.];

/// Divided difference of k [d]_+²/2. A chord crossing the edge
/// has to pay for the part in contact, including during separation.
fn force(k: f64, a: f64, b: f64) -> f64 {
    let (lo, hi) = (a.min(b), a.max(b));
    if hi <= 0. {
        0.
    } else if lo >= 0. {
        0.5 * k * (hi + lo)
    } else {
        0.5 * k * hi * (hi / (hi - lo))
    }
}

/// Solve y = free + compliance * f(y) for a nonincreasing force.
/// One fixed-point iterate brackets the root with the unloaded trial.
fn solve(free: f64, compliance: f64, f: impl Fn(f64) -> f64) -> f64 {
    let f0 = f(free);
    if f0 == 0. {
        return 0.;
    }
    let other = free + compliance * f0;
    let mut lo = free.min(other);
    let mut hi = free.max(other);
    for _ in 0..64 {
        let m = lo + 0.5 * (hi - lo);
        if m == lo || m == hi {
            break;
        }
        if m - free < compliance * f(m) {
            lo = m;
        } else {
            hi = m;
        }
    }
    f(lo + 0.5 * (hi - lo))
}

impl<'a> Machine<'a> {
    /// Fitting at an already extended load would preload a contact.
    pub fn new(w: &'a Chamber, state: State, hardware: Hardware) -> Result<Self, &'static str> {
        let (_, k) = w.material.load.ok_or("missing load")?;
        let unit = k.sqrt().recip();
        if state.0.len() != w.size
            || [hardware.gap, hardware.stiffness, hardware.mass]
                .into_iter()
                .any(|x| !(1e-4..=1e4).contains(&x))
            || unit * state.0[TIP].abs() > hardware.gap
        {
            return Err("incompatible apparatus or preloaded output");
        }
        Ok(Self {
            w,
            state,
            unit,
            hardware,
            bodies: [Body {
                distance: hardware.gap,
                speed: 0.,
            }; 2],
        })
    }
    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn bodies(&self) -> [Body; 2] {
        self.bodies
    }
    pub fn compression(&self) -> [f64; 2] {
        let x = self.unit * self.state.0[TIP];
        std::array::from_fn(|i| (SIGNS[i] * x - self.bodies[i].distance).max(0.))
    }
    pub fn travel(&self) -> [f64; 2] {
        self.bodies
            .map(|b| 0.5 * self.hardware.mass * b.speed * b.speed)
    }
    pub fn contact(&self) -> f64 {
        0.5 * self.hardware.stiffness * self.compression().iter().map(|x| x * x).sum::<f64>()
    }
    pub fn energy(&self) -> f64 {
        self.state.energy() + self.contact() + self.travel().iter().sum::<f64>()
    }
    /// Even if all remaining chamber and contact energy went into
    /// the one spring, it could no longer catch this moving mass.
    pub fn clear(&self) -> [bool; 2] {
        let reach = self.unit * (2. * (self.state.energy() + self.contact())).sqrt();
        self.bodies.map(|b| b.speed > 0. && b.distance > reach)
    }
    fn drift(&mut self, h: f64) {
        let x = self.unit * self.state.0[TIP];
        let m = self.hardware.mass;
        let k = self.hardware.stiffness;
        for (b, sign) in self.bodies.iter_mut().zip(SIGNS) {
            let old = b.distance;
            let d = sign * x - old;
            let free = old + h * b.speed;
            let a = 0.5 * h * h / m;
            let push = solve(free, a, |q| force(k, d, sign * x - q));
            b.distance = free + a * push;
            b.speed += h * push / m;
        }
    }
    fn coupled(&mut self, turn: &Turn) {
        let z = &mut self.state.0;
        let old = self.unit * z[TIP];
        turn.apply(z, 1.);
        let free = self.unit * z[TIP];
        let [left, right] = self.bodies.map(|b| b.distance);
        if old.min(free) >= -left && old.max(free) <= right {
            return;
        }
        let k = self.hardware.stiffness;
        let a = -turn.minus_one / (turn.root_k * turn.root_k);
        let relative = solve(free, a, |x| {
            force(k, -old - left, -x - left) - force(k, old - right, x - right)
        });
        // A constant additional force over this local harmonic flow
        // displaces the mass by a*push. Charge every adjoining spring.
        let push = if turn.p == HAND + 1 {
            -relative
        } else {
            relative
        };
        z[turn.p] += turn.sin * push / turn.root_k;
        for &(i, u) in &turn.axes {
            z[i] -= u * turn.root_k * a * push;
        }
    }
    /// Peak compression across completed substeps, for the outside ledger.
    pub fn step(&mut self) -> [f64; 2] {
        let w = self.w;
        let h = 0.5 / w.rate as f64;
        let mut peak = self.compression();
        self.drift(h);
        for pass in [&w.half, &w.whole, &w.half] {
            for turn in pass {
                if turn.p == HAND + 1 || turn.p == TIP + 1 {
                    self.coupled(turn);
                    for (v, d) in peak.iter_mut().zip(self.compression()) {
                        *v = v.max(d);
                    }
                } else {
                    turn.apply(&mut self.state.0, 1.);
                }
            }
        }
        self.drift(h);
        peak
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contact_work_including_opening() {
        for a in [-1., 0., 0.1, 2.] {
            for b in [-3., 0., 0.1, 1.] {
                let work = force(4., a, b) * (b - a);
                let value = |d: f64| 2. * d.max(0.).powi(2);
                assert!((work - value(b) + value(a)).abs() < 1e-14);
            }
        }
    }
}
