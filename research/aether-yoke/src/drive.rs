//! The matched bridge from Shuttle, without its original report outlet.
//! It can be solved separately after the first local pitches are known.
use crate::{Result, Rig, CUT, DRIFT, STROKE};
use aether_shuttle::{
    bridge::Feed,
    shuttle::{rig, TURN},
    Pair,
};

#[derive(Debug, Clone, Copy)]
pub struct Current {
    pub end: f64,
    pub power: f64,
}
#[derive(Debug, Default)]
pub struct Drive {
    pub streams: [Vec<Current>; 2],
    pub total: [f64; 2],
    pub reserve: f64,
    pub overshoot: f64,
    pub peak: f64,
}

pub fn from_lamps(spec: Rig, starts: [f64; 2]) -> Result<Drive> {
    let mut source = rig(DRIFT, STROKE, 0.)?;
    source.origins = Pair(starts[spec.arm(0)], starts[spec.arm(1)]);
    let mut drive = Drive::default();
    let run = source.run_resolved(
        &Feed::oblique(TURN)?,
        spec.n,
        CUT,
        spec.reverse,
        |_| {},
        |side, t, h, power| {
            let stream = &mut drive.streams[spec.arm(side as usize)];
            let end = t + h;
            if let Some(v) = stream.last_mut().filter(|v| v.power == power) {
                v.end = end;
            } else {
                stream.push(Current { end, power });
            }
        },
    )?;
    let Pair(l, r) = run.end.work();
    drive.total = [spec.arm(0), spec.arm(1)].map(|i| [l, r][i]);
    drive.reserve = run.reserve;
    drive.overshoot = run.overshoot;
    drive.peak = run.peak;
    Ok(drive)
}
