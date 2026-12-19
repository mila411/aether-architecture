//! Decode a new Wave after an optical history. With --frames every shot
//! is its own message and the field is never cleared. Otherwise two
//! coherent optical modes write the sheet and their residual transverse
//! energy is extracted and measured before opening a new message basis.
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/plastic.rs"]
mod plastic;

use aether_core::{AetherConfig, SpatialAether, Wave};
use aether_optics::{ElasticSheet, LightDrag, LightProbes};
use chrono::{DateTime, TimeDelta, Utc};
use medium::{EDGE, GAIN, PROBE_WORK, Y};
use plastic::{beam, Result, Setup};
use serde_json::json;
use std::io::{self, Write};

#[derive(Clone, Copy)]
struct Request {
    join: usize,
    threshold: f64,
    lab: bool,
}

#[derive(Default, Copy, Clone)]
struct Receiver {
    peak: f64,
    reference_error: f64,
    decoded: Option<usize>,
}

fn clocked<const N: usize>(t: Setup, sheet: ElasticSheet<N>) -> Result<SpatialAether<N>> {
    let start = DateTime::<Utc>::UNIX_EPOCH;
    let step = TimeDelta::microseconds((1e6 * t.dt).round() as i64);
    Ok(
        SpatialAether::simulated(sheet, AetherConfig::default(), GAIN, start, step)?
            .with_material_attenuation(),
    )
}

// Each message uses its own band. This eliminates the cross term with
// previous optical velocities, even when past frames still carry energy.
fn frames<const N: usize>(t: Setup, wait: usize) -> Result<SpatialAether<N>> {
    if t.shots >= N || t.side == plastic::Side::Split {
        return Err("--frames takes up to 12 single-source shots plus the new request".into());
    }
    let mut space = clocked(t, t.medium()?)?;
    let work = t.work * (t.scale * t.scale) as f64;
    let [w, h] = space.sheet().dimensions();
    for shot in 0..t.shots {
        if shot > 0 {
            for _ in 0..t.ticks(t.period)? {
                space.advance()?;
            }
        }
        let side = usize::from(t.weights(shot)[1] > 0.);
        let mut norm = 0.;
        for y in 0..h {
            for x in 0..w {
                let v = t.profile(side, [x, y]);
                norm += space.sheet().node_mass(x, y).ok_or("missing node")? * v * v;
            }
        }
        let wave = Wave::builder(format!("work.past.{shot}"))
            .timestamp(space.now())
            .payload(json!({"job":shot}))
            .build();
        let factor = (2. * work / norm).sqrt() / GAIN;
        let before = space.sheet().balance().energy();
        if !space.emit_velocity_profile(wave, |p| factor * t.profile(side, p))?
            || space.rank() != shot + 1
            || ((space.sheet().balance().energy() - before) / work - 1.).abs() > 1e-8
        {
            return Err("unexpected history work or rank".into());
        }
    }
    for _ in 0..wait {
        space.advance()?;
    }
    Ok(space)
}

fn send<const N: usize>(
    t: Setup,
    request: Request,
    mut space: SpatialAether<N>,
) -> Result<[Receiver; 2]> {
    let s = t.scale as f64;
    let rank = space.rank();
    let channel = "work.new";
    let wave = Wave::builder(channel)
        .timestamp(space.now())
        .payload(json!({"job":37}))
        .build();
    let id = *wave.id();
    let band = wave.channel().clone();
    let mut norm = 0.;
    let [w, h] = space.sheet().dimensions();
    let mut source = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let [a, b] = if request.lab {
                space.sheet().node_position(x, y).ok_or("missing node")?
            } else {
                [x as f64, y as f64]
            };
            let v = beam(a / s, b / s, None);
            norm += space.sheet().node_mass(x, y).ok_or("missing node")? * v * v;
            source.push(v);
        }
    }
    let profile = |[x, y]: [usize; 2]| source[y * w + x];
    let work = PROBE_WORK * s * s;
    let mut test = LightProbes::launch(space.sheet(), [LightDrag::FULL], work, profile)?;
    let factor = (2. * work / norm).sqrt() / GAIN;
    let before = space.sheet().balance().energy();
    if !space.emit_velocity_profile(wave, |p| factor * profile(p))?
        || space.rank() != rank + 1
        || ((space.sheet().balance().energy() - before) / work - 1.).abs() > 1e-8
    {
        return Err("unexpected request work".into());
    }

    let points = Y.map(|y| [EDGE as f64 * s, y * s]);
    let mut stations = None;
    let mut output = [Receiver::default(); 2];
    for k in 0..=t.ticks(32.)? {
        if k > 0 {
            space.advance_with_probes(&mut test)?;
        }
        if k == request.join {
            let join = |p| space.station(p, channel)?.with_threshold(request.threshold);
            stations = Some([join(points[0])?, join(points[1])?]);
        }
        let Some(rx) = &mut stations else { continue };
        for (i, r) in output.iter_mut().enumerate() {
            let actual = space
                .level_at(points[i], &band, None)
                .ok_or("station outside sheet")?;
            let reference = test
                .at(space.sheet(), points[i])
                .ok_or("probe outside sheet")?
                .rate[0]
                .abs()
                / GAIN;
            r.peak = r.peak.max(actual);
            r.reference_error = r.reference_error.max((reference - actual).abs());
            if let Some(read) = rx[i].try_recv(&space)? {
                if *read.wave.id() != id
                    || read.wave.payload() != &json!({"job":37})
                    || r.decoded.replace(k).is_some()
                {
                    return Err("bad or duplicate decoded request".into());
                }
            }
        }
    }
    Ok(output)
}

fn main() -> Result<()> {
    let mut t = Setup::default();
    let mut waits = Vec::new();
    let mut continuous = false;
    let (mut join, mut threshold, mut lab) = (12., 0.137_f64, false);
    let mut args = std::env::args().skip(1);
    while let Some(k) = args.next() {
        match k.as_str() {
            "--help" => {
                println!(
                    "plastic_link {} [--join T] [--threshold L] [--lab] [--frames]",
                    plastic::SETTINGS
                );
                return Ok(());
            }
            "--join" => join = args.next().ok_or("missing join")?.parse()?,
            "--threshold" => threshold = args.next().ok_or("missing threshold")?.parse()?,
            "--lab" => lab = true,
            "--frames" => continuous = true,
            _ => t.option(&k, &mut args, &mut waits)?,
        }
    }
    let schedule = t.schedule(waits)?;
    if join > 32. || !(threshold.is_finite() && threshold >= 0.) {
        return Err("invalid join or threshold".into());
    }
    let threshold = threshold.max(AetherConfig::default().min_amplitude);
    let request = Request {
        join: t.ticks(join)?,
        threshold,
        lab,
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        "wait,join,threshold,lab,station,extracted,peak,decoded,reference_error"
    )?;
    let mut report = |k: usize, extracted: f64, result: [Receiver; 2]| -> Result<()> {
        for (r, name) in result.into_iter().zip(["A", "B"]) {
            let decoded = r
                .decoded
                .map_or_else(String::new, |tick| format!("{}", tick as f64 * t.dt));
            writeln!(
                out,
                "{},{join},{threshold},{lab},{name},{extracted},{},{decoded},{}",
                k as f64 * t.dt,
                r.peak,
                r.reference_error
            )?;
        }
        Ok(())
    };
    if continuous {
        let [k] = schedule[..] else {
            return Err("--frames needs exactly one wait".into());
        };
        report(k, 0., send(t, request, frames::<13>(t, k)?)?)?;
    } else {
        t.run(&schedule, |s, k| {
            let mut sheet = s.clone();
            let extracted = sheet.absorb_light()? / (t.scale * t.scale) as f64;
            report(k, extracted, send(t, request, clocked(t, sheet)?)?)
        })?;
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_message_can_remain_in_the_same_medium_as_a_new_one() -> Result<()> {
        let t = Setup {
            shots: 1,
            compact: true,
            ..Default::default()
        };
        let space = frames::<2>(t, 2)?;
        assert_eq!(space.rank(), 1);
        assert!(space.sheet().balance().optical > 0.1);
        let req = Request {
            join: t.ticks(12.)?,
            threshold: 0.05,
            lab: false,
        };
        for r in send(t, req, space)? {
            assert!(r.decoded.is_some());
            assert!(r.reference_error < 2e-12);
        }
        Ok(())
    }
}
