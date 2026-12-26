//! Resolve the passive, matched part of the old bridge independently.
//! Its only coupling from the new guides is through lamp triggers.
use crate::{Pair, Result};
use aether_shuttle::{
    bridge::{Feed, Side},
    shuttle::{rig, CUT, STROKE, TURN},
    thermal::Sample,
};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Current {
    pub stop: f64,
    pub power: f64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Supply {
    pub shaft: [Vec<Current>; 2],
    pub left: Vec<Sample>,
    pub total: Pair,
    pub error: f64,
    pub unused: f64,
    pub overshoot: f64,
}
impl Supply {
    pub fn from_lamps(exp: crate::Bench, origins: Pair, later: Option<f64>) -> Result<Self> {
        // The old report outlet is off. Both matched shafts pass their
        // whole input to the new device, which makes its own fee split.
        let mut rig = rig(exp.drift, STROKE, 0.)?;
        rig.origins = origins;
        let mut feed = Feed::oblique(TURN)?;
        if let Some(t) = later {
            feed = feed.then(Side::Left, t - origins.0, 0.625, Pair(0.4, 0.8))?;
        }
        let mut out = Self::default();
        let retained = exp.meter.kept();
        let run = rig.run_resolved(
            &feed,
            exp.n,
            CUT,
            exp.reverse,
            |f| {
                let b = f.left.bearing;
                out.left.push(Sample {
                    x: b.plane,
                    z: b.near,
                    angle: b.angle,
                    slide: b.slide,
                    heat: f.left.ledger.slide,
                    work: f.left.shaft.work * retained,
                });
            },
            |side, t, h, power| {
                let strip = &mut out.shaft[side as usize];
                let stop = t + h;
                if let Some(prev) = strip.last_mut().filter(|p| p.power == power) {
                    prev.stop = stop;
                } else {
                    strip.push(Current { stop, power })
                }
            },
        )?;
        out.error = run.peak;
        out.total = run.end.work();
        out.unused = run.reserve;
        out.overshoot = run.overshoot;
        Ok(out)
    }
}
