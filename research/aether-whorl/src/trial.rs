//! Outside measurements. Neither a mark on a load nor the end of a
//! piece of the guide alters any physical state.
use crate::{
    contact::{Mount, Rotor},
    light::{Beam, Line, Past, LENGTH},
    Pair, Result,
};

#[derive(Clone, Copy, Debug)]
pub struct Trial {
    pub past: Past,
    pub delay: f64,
    pub beam: Beam,
    pub length: f64,
    pub mount: Mount,
}
impl Trial {
    pub const FORWARD: Self = Self {
        past: Past::Positive,
        delay: 0.,
        beam: Beam::STRAIGHT,
        length: 1.,
        mount: Mount::FREE,
    };
    pub const REVERSE: Self = Self {
        past: Past::Negative,
        ..Self::FORWARD
    };
    pub fn prepare(self, n: usize) -> Result<Vec<Line>> {
        if !(64..=16384).contains(&n)
            || !(0.0..=4.).contains(&self.delay)
            || !(0.01..=2.).contains(&self.length)
        {
            return Err("unsupported trial");
        }
        let mut v = vec![Line::sample(LENGTH, 8 * n, |t| self.past.field(t))?];
        if self.delay > 0. {
            v.push(Line::sample(
                self.delay,
                n.max((self.delay * 32.).ceil() as usize),
                |_| Pair::ZERO,
            )?)
        }
        v.push(self.beam.profile(self.length, n)?);
        Ok(v)
    }
    pub fn run(self, n: usize) -> Result<Reading> {
        self.observe(n, |_| {})
    }
    pub fn observe(self, n: usize, observer: impl FnMut(Frame)) -> Result<Reading> {
        let lines = self.prepare(n)?;
        pass(self.mount, 0., &lines, observer)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub age: f64,
    pub part: usize,
    pub panel: usize,
    pub incident: Pair,
    pub rotor: Rotor,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Passage(pub Option<f64>, pub Option<f64>);
impl Passage {
    fn update(&mut self, lo: Pair, hi: Pair, t: f64, h: f64) {
        let first = |a: f64, b: f64, out: &mut Option<f64>| {
            if out.is_none() && a < 1. && b >= 1. {
                *out = Some(t + h * (1. - a) / (b - a));
            }
        };
        first(lo.0, hi.0, &mut self.0);
        first(lo.1, hi.1, &mut self.1);
    }
    pub fn label(self) -> &'static str {
        match (self.0, self.1) {
            (None, None) => "none",
            (Some(_), None) => "B",
            (None, Some(_)) => "C",
            (Some(x), Some(y)) if (x - y).abs() < 1e-8 => "unresolved",
            (Some(x), Some(y)) if x < y => "BC",
            _ => "CB",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// End of the first supplied piece and entry into the last.
    pub prepared: Rotor,
    pub before: Rotor,
    pub end: Rotor,
    pub passage: Passage,
    pub peak_energy_error: f64,
    pub peak_angular_error: f64,
}

/// Use one uninterrupted rotor and one set of loads. A callback can
/// read a copy of the state and cannot alter the field or its evolution.
pub fn pass(
    mount: Mount,
    heading: f64,
    lines: &[Line],
    mut observe: impl FnMut(Frame),
) -> Result<Reading> {
    if lines.is_empty() {
        return Err("missing wave");
    }
    let mut rotor = Rotor::rest(mount, heading)?;
    let mut result = Reading {
        prepared: rotor,
        before: rotor,
        end: rotor,
        passage: Passage::default(),
        peak_energy_error: 0.,
        peak_angular_error: 0.,
    };
    let mut age = 0.;
    for (part, piece) in lines.iter().enumerate() {
        if part + 1 == lines.len() {
            result.before = rotor
        }
        let h = piece.step();
        let samples = piece.samples();
        observe(Frame {
            age,
            part,
            panel: 0,
            incident: samples[0],
            rotor,
        });
        for (j, light) in samples.windows(3).step_by(2).enumerate() {
            let t = age + h * j as f64;
            let previous = rotor.ledger().work;
            rotor.advance(h, [light[0], light[1], light[2]])?;
            result.passage.update(previous, rotor.ledger().work, t, h);
            result.peak_energy_error = result.peak_energy_error.max(rotor.energy_error().abs());
            result.peak_angular_error = result.peak_angular_error.max(rotor.angular_error().abs());
            observe(Frame {
                age: age + h * (j + 1) as f64,
                part,
                panel: j + 1,
                incident: light[2],
                rotor,
            });
        }
        age += piece.length();
        if part == 0 {
            result.prepared = rotor
        }
    }
    result.end = rotor;
    Ok(result)
}
