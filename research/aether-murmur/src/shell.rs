//! Invariant fixed-energy law of the chamber without the ejecta.
//! A laboratory calculation. Integration is over one polar angle,
//! irrespective of the number of degrees of freedom in the chamber.
use crate::{lab::Blank, Chamber, State, HAND, TIP};
use std::f64::consts::PI;

impl Chamber {
    pub fn dimension(&self, kind: Blank) -> usize {
        match kind {
            Blank::Whole => self.size,
            Blank::Bath => self.hidden().len(),
            Blank::Seated => self.size - 2 - 2 * usize::from(self.material.load.is_some()),
        }
    }

    /// Length of the response row restricted to the prepared subspace.
    pub fn gain(&self, row: &State, kind: Blank) -> f64 {
        assert_eq!(row.0.len(), self.size);
        row.0
            .iter()
            .enumerate()
            .filter(|&(i, _)| match kind {
                Blank::Whole => true,
                Blank::Bath => i >= self.first,
                Blank::Seated => {
                    i / 2 != HAND / 2 && (self.material.load.is_none() || i / 2 != TIP / 2)
                }
            })
            .map(|(_, x)| x * x)
            .sum::<f64>()
            .sqrt()
    }
}
fn radial(d: usize, a: f64, phi: f64) -> f64 {
    let t = a / phi.cos();
    (1. - t * t).max(0.).powi((d / 2 - 1) as i32)
}
fn integrate(d: usize, a: f64, r: f64) -> f64 {
    const PANELS: usize = 256;
    let h = r / PANELS as f64;
    let mut value = radial(d, a, 0.) + radial(d, a, r);
    for i in 1..PANELS {
        value += if i % 2 == 0 { 2. } else { 4. } * radial(d, a, i as f64 * h);
    }
    value * h / 3.
}

/// Probability of |row.z| >= level on the sphere of
/// radius sqrt(2e) in d even coordinates, after projection.
pub fn tail(d: usize, e: f64, gain: f64, level: f64) -> f64 {
    assert!(d >= 4 && d % 2 == 0 && e >= 0. && gain >= 0. && level > 0.);
    if gain == 0. || e == 0. {
        return 0.;
    }
    let a = level / ((2. * e).sqrt() * gain);
    if a >= 1. {
        return 0.;
    }
    2. / PI * integrate(d, a, a.acos())
}

/// Expected number of signed entries in one jump between unit rows
/// separated by angle theta. A switch from + to - counts as a new entry.
/// For a sequence of jumps the sum plus the initial tail is a union bound.
pub fn entries(d: usize, e: f64, level: f64, theta: f64) -> f64 {
    assert!(d >= 4 && d % 2 == 0 && e > 0. && level > 0. && (0.0..=PI).contains(&theta));
    let a = level / (2. * e).sqrt();
    if a >= 1. {
        return 0.;
    }
    2. / PI * integrate(d, a, (0.5 * theta).min(a.acos()))
}

impl Chamber {
    /// The three free substep rows, pulled back to the start of a tick.
    /// They bound the first possible interaction with an output mass.
    pub fn tip_rows(&self) -> [State; 3] {
        assert!(self.material.load.is_some());
        let passes = [&self.half, &self.whole, &self.half];
        std::array::from_fn(|i| {
            let mut z = self.unit(TIP);
            for pass in passes[..=i].iter().rev() {
                for turn in pass.iter() {
                    turn.apply(&mut z.0, -1.);
                }
            }
            z
        })
    }
    /// Angles between successive unit rows for the load extension.
    /// Track all substeps that can touch a free output before it moves.
    pub fn tip_angles(&self) -> [f64; 3] {
        assert!(self.material.load.is_some());
        [&self.half, &self.whole, &self.half].map(|pass| {
            let mut z = self.unit(TIP);
            for turn in pass {
                turn.apply(&mut z.0, 1.);
            }
            z.0[TIP].clamp(-1., 1.).acos()
        })
    }
}
