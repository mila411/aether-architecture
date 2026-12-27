//! Preparation for the separated clock experiment. Only the two
//! pitches leave the clock guide. No report or reply drives the lamps.
use crate::{spacing, Result, STROKE};
use aether_shuttle::{
    bridge::Feed,
    shuttle::{rig, TURN},
    Pair,
};
use aether_yoke::{isolation, CUT, DRIFT};

pub struct Lamps {
    pub(crate) n: usize,
    /// Matched shaft energies before the report fee, one pair per strip.
    cells: Vec<[f64; 2]>,
    dial: Vec<f64>,
    pub triggers: [f64; 2],
    pub energy: [f64; 2],
    pub reserve: f64,
    pub error: f64,
}
impl Lamps {
    pub fn new(n: usize) -> Result<Self> {
        spacing(n)?;
        // Yoke exposes the isolated clock together with a discarded
        // reference run. Never inspect the latter or its verdict.
        let clock = isolation::experiment("light", 1., n)?.clock;
        let triggers = clock.triggers()?;
        let dial: Vec<_> = clock.log[1].iter().map(|v| v.dial).collect();
        let mut source = rig(DRIFT, STROKE, 0.)?;
        source.origins = Pair(triggers[0], triggers[1]);
        let mut work = Vec::with_capacity(n * 16 + 1);
        let lamp = source.run(&Feed::oblique(TURN)?, n, CUT, false, |f| {
            work.push(f.work())
        })?;
        let Pair(l, r) = lamp.end.work();
        let error = lamp
            .peak
            .max(lamp.overshoot.abs())
            .max(clock.account.error.abs());
        if work.len() != n * 16 + 1
            || dial.len() != work.len()
            || !(error < 1e-8 && lamp.reserve >= 0.)
        {
            return Err("source or clock failed its account");
        }
        let cells: Vec<_> = work
            .windows(2)
            .map(|p| [p[1].0 - p[0].0, p[1].1 - p[0].1])
            .collect();
        if cells.iter().flatten().any(|x| !x.is_finite() || *x < 0.) {
            return Err("negative shaft input");
        }
        Ok(Self {
            n,
            cells,
            dial,
            triggers,
            energy: [l, r],
            reserve: lamp.reserve,
            error,
        })
    }
    pub fn strips(&self) -> &[[f64; 2]] {
        &self.cells
    }
    pub fn dial(&self) -> &[f64] {
        &self.dial
    }
    pub fn mesh(&self) -> usize {
        self.n
    }
}
