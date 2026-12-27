//! Two local catches. Both loads push back. Only the length of
//! the third line differs. Nothing here waits for the other load.
use crate::{
    bench::{Bench, Machine, Reading},
    end::End,
    series::{Pulse, A, B},
    spacing, Result, CATCH,
};

pub const LONG: f64 = 9. / 8.;
pub const SHORT: f64 = 3. / 8.;
pub const GAP: f64 = 9. / 4.;
pub const LOAD: End = End::new(1. / 8., 1. / 4., 2.);
pub const PATHS: [f64; 2] = [LONG, SHORT];
pub const NAMES: [&str; 2] = ["long", "short"];

/// Every member of the intended alphabet has the same input power
/// profile on each arm. Only the sources know the sign pair.
pub fn pair(signs: &str, gap: f64, gain: f64) -> Result<[Pulse; 4]> {
    let sign = |ch| match ch {
        b'+' => Ok(1.),
        b'-' => Ok(-1.),
        _ => Err("expected plus or minus"),
    };
    let &[s, t] = signs.as_bytes() else {
        return Err("expected two signs");
    };
    if !((1.25..=6.).contains(&gap) && (0.0..=2.).contains(&gain)) {
        return Err("unsupported pulse pair");
    }
    Ok([
        A,
        B.scaled(sign(s)?),
        A.later(gap),
        B.later(gap).scaled(sign(t)?),
    ]
    .map(|p| p.scaled(gain)))
}
/// The load sees only its own motion. A second turn costs another
/// full price. The reader emits once, never inferring a negative
/// from a quiet interval.
#[derive(Clone, Copy, Debug, Default)]
pub struct Catch {
    work: f64,
}
impl Catch {
    pub fn work(self) -> f64 {
        self.work
    }
    pub fn hear(&mut self, width: f64, velocity: f64) -> Result<bool> {
        if !(width > 0. && width <= 1. / 64. && velocity.abs() <= 64.) {
            return Err("invalid velocity strip");
        }
        let before = self.work;
        self.work += width * 2. * velocity * velocity;
        Ok(before < 2. * CATCH && self.work >= 2. * CATCH)
    }
}

pub struct Duet {
    motors: [Machine; 2],
}
impl Duet {
    pub fn new(n: usize) -> Result<Self> {
        let make = |flight| {
            Bench {
                material: LOAD,
                flight,
                connected: true,
            }
            .start(n)
        };
        Ok(Self {
            motors: [make(LONG)?, make(SHORT)?],
        })
    }
    /// The two inputs have to be paid for separately.
    pub fn step(&mut self, left: [f64; 2], right: [f64; 2]) -> Result<[f64; 2]> {
        let u = self.motors[0].step(left)?;
        let v = self.motors[1].step(right)?;
        Ok([u.velocity, v.velocity])
    }
    pub fn read(&self) -> Result<[Reading; 2]> {
        Ok([self.motors[0].read()?, self.motors[1].read()?])
    }
}
pub fn drive(
    n: usize,
    signs: &str,
    gap: f64,
    gain: f64,
    mut observe: impl FnMut(f64, [f64; 2]) -> Result<()>,
) -> Result<[Reading; 2]> {
    let mut machine = Duet::new(n)?;
    let h = spacing(n)?;
    let pulses = pair(signs, gap, gain)?;
    if (gap / h).fract() != 0. {
        return Err("unresolved gap");
    }
    for j in 0..12 * n {
        let t = j as f64 * h;
        let mut waves = [0.; 2];
        for p in &pulses {
            if (p.at..p.at + 0.5).contains(&t) {
                waves = p.wave;
            }
        }
        observe(h, machine.step(waves, waves)?)?;
    }
    machine.read()
}
