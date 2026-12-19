//! One orthogonal band per emitted pulse, with prescribed physical work.
use super::medium::{EDGE, GAIN, PROBE_WORK, Y};
use super::plastic::{beam, Result, Setup};
use aether_core::{Channel, SpatialAether, Wave};
use serde_json::json;

pub(super) fn point(t: Setup, i: usize) -> [f64; 2] {
    let s = t.scale as f64;
    [EDGE as f64 * s, Y[i] * s]
}

// Matching a prescribed kinetic input is possible because each message
// has its own orthogonal band. These labels do not identify receivers.
pub(super) fn send<const N: usize>(
    space: &mut SpatialAether<N>,
    t: Setup,
    side: Option<usize>,
    number: usize,
) -> Result<(Channel, uuid::Uuid)> {
    let scale = t.scale as f64;
    let (tag, work) = if side.is_some() {
        ("traffic", t.work)
    } else {
        ("request", PROBE_WORK)
    };
    let work = work * scale * scale;
    launch(space, tag, number, work, |[x, y]| {
        beam(x as f64 / scale, y as f64 / scale, side)
    })
}

pub(super) fn launch<const N: usize>(
    space: &mut SpatialAether<N>,
    tag: &str,
    number: usize,
    work: f64,
    profile: impl Fn([usize; 2]) -> f64,
) -> Result<(Channel, uuid::Uuid)> {
    let wave = Wave::builder(format!("{tag}.pulse.{number}"))
        .timestamp(space.now())
        .payload(json!({"job":number}))
        .build();
    emit_work(space, wave, work, profile)
}

// The caller may prepare one physical frame and clone it into paired
// simulations. The normalization does not consult the receiver.
pub(super) fn emit_work<const N: usize>(
    space: &mut SpatialAether<N>,
    wave: Wave,
    work: f64,
    profile: impl Fn([usize; 2]) -> f64,
) -> Result<(Channel, uuid::Uuid)> {
    let id = *wave.id();
    let channel = wave.channel().clone();
    let [w, h] = space.sheet().dimensions();
    let mut norm = 0.;
    for y in 0..h {
        for x in 0..w {
            norm += space
                .sheet()
                .node_mass(x, y)
                .ok_or("missing material point")?
                * profile([x, y]).powi(2);
        }
    }
    let factor = (2. * work / norm).sqrt() / GAIN;
    let rank = space.rank();
    let before = space.sheet().balance().energy();
    if !space.emit_velocity_profile(wave, |p| factor * profile(p))?
        || space.rank() != rank + 1
        || ((space.sheet().balance().energy() - before) / work - 1.).abs() > 1e-8
    {
        return Err("unexpected rank or emitted work".into());
    }
    Ok((channel, id))
}
