//! Reproducible preparations and an external client for the dark strip.
use crate::{
    drum::{Bridge, Drum, Profile},
    field::{prepare, Field, Grid, Spot},
    lab::{follow, Audit, Run},
    marks::Recorder,
    Result,
};
pub const DOSE: f64 = 0.25;
pub const HALF: f64 = 2.;
pub const CUT: f64 = 2.;
pub const TAIL: f64 = 24.;
pub const BIN: f64 = 1. / 16777216.;
pub fn belt() -> Bridge {
    Bridge {
        radius: 1.,
        drag: 4.,
        yield_speed: 0.125,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Exposure {
    pub half: f64,
    pub shift: f64,
    pub gap: f64,
    pub bias: f64,
}
impl Exposure {
    pub fn balanced(gap: f64, shift: f64) -> Self {
        Self {
            half: HALF,
            shift,
            gap,
            bias: 0.,
        }
    }
    /// A common preparation offset, followed by the signed separation.
    pub fn light(self, g: Grid, offset: f64) -> Result<Field> {
        if !(self.half > 0. && offset >= 0. && self.bias.abs() <= 1.) {
            return Err("invalid light pair");
        }
        let a = Spot::new(
            self.shift - self.half,
            offset + (-self.gap).max(0.),
            (DOSE * (1. + self.bias)).sqrt(),
        );
        let b = Spot::new(
            self.shift + self.half,
            offset + self.gap.max(0.),
            (DOSE * (1. - self.bias)).sqrt(),
        );
        prepare(g, offset + 0.5 + self.gap.abs(), &[a, b])
    }
}

pub fn write(grid: Grid, source: Exposure, law: Bridge, cut: f64) -> Result<(Run, Recorder)> {
    let mut recorder = Recorder::default();
    let r = follow(
        Drum::new(grid, Profile::Cosine, law)?,
        source.light(grid, 0.)?,
        cut,
        Audit::Final,
        |tick, s| recorder.observe(grid, tick, s.transfer),
    )?;
    Ok((r, recorder))
}

/// Pause the press after the last light and before any work. This also
/// prevents the tail recorder from splitting a mark at the decision cut.
/// Only an explicit decision can pay for another preparation.
#[derive(Clone, Debug)]
pub struct Waiting {
    pub run: Run,
    source: Exposure,
}
impl Waiting {
    pub fn launch(grid: Grid, source: Exposure, law: Bridge) -> Result<Self> {
        let (run, _) = write(grid, source, law, CUT)?;
        if run.first_work.is_some() {
            return Err("the decision cut must precede all paid work");
        }
        Ok(Self { run, source })
    }
    pub fn finish(&self, decision: &str, extra_flight: f64) -> Result<(Run, Recorder)> {
        let grid = self.run.medium.grid();
        let field = match decision {
            "original" => prepare(grid, 0.5, &[])?,
            "copy" => self.source.light(grid, extra_flight)?,
            _ => return Err("expected original or copy"),
        };
        let mut recorder = Recorder::default();
        let r = follow(
            self.run.medium.clone(),
            field,
            TAIL,
            Audit::Final,
            |tick, s| recorder.observe(grid, tick, s.transfer),
        )?;
        Ok((r, recorder))
    }
}
