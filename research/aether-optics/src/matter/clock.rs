//! A clock read from two internal displacements at the observer. There is
//! no time step, position, lattice, period or target speed in this module.
use std::f64::consts::TAU;

/// Count positive rotations of a local oscillation. Sampling must resolve
/// less than a quarter turn between readings. As with any sampled clock,
/// additional whole turns between samples cannot be detected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    previous: [f64; 2],
    turns: f64,
}

fn unit([x, y]: [f64; 2]) -> Result<[f64; 2], &'static str> {
    let r = x.hypot(y);
    if r.is_finite() && r > 0. {
        Ok([x / r, y / r])
    } else {
        Err("no local oscillation")
    }
}

impl Clock {
    pub fn start(dial: [f64; 2]) -> Result<Self, &'static str> {
        Ok(Self {
            previous: unit(dial)?,
            turns: 0.,
        })
    }

    /// Accumulated turns, including the fraction since the latest whole turn.
    /// Stop on stalled, reversed or unresolved motion.
    pub fn read(&mut self, dial: [f64; 2]) -> Result<f64, &'static str> {
        let [a, b] = self.previous;
        let [x, y] = unit(dial)?;
        let dot = a * x + b * y;
        let cross = a * y - b * x;
        if dot <= 0. || cross <= 0. {
            return Err("unresolved or non-forward clock");
        }
        self.turns += cross.atan2(dot) / TAU;
        self.previous = [x, y];
        Ok(self.turns)
    }
}
