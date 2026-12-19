//! A sequence of real, independently modulated Wave transmissions.
//! Every --read emits a broad request into the same live sheet. Two
//! stationary receivers apply identical local detection rules. No result
//! feeds back to the transmitter. See ../docs/notes/ANNEALING.md.
#[path = "thermal/anneal.rs"]
mod anneal;
#[path = "thermal/frames.rs"]
mod frames;
#[path = "thermal/medium.rs"]
mod medium;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;

use aether_core::{AetherConfig, Channel, SpatialAether, Station};
use aether_optics::{LightDrag, LightProbes};
use anneal::{heating, Protocol, Step};
use chrono::{DateTime, TimeDelta, Utc};
use frames::{point, send};
use medium::{GAIN, PROBE_WORK};
use plastic::{beam, Result, Setup};
use serde_json::json;
use std::io::{self, Write};

const MODES: usize = 15;
const HEADER: &str =
    "time,request,rank,join,station,threshold,dose_threshold,peak,dose,usable_dose,\
peak_decoded,dose_decoded,reference_error,balance_error";

#[derive(Clone, Copy)]
struct Gates {
    peak: f64,
    dose: f64,
}

// The integrator is an independent receiver. It sees only samples from
// its own joining time onward. Crossing its threshold allows it to try
// decoding the current field, never a stored frame.
struct Sensor {
    side: usize,
    join: usize,
    instantaneous: Station,
    integrating: Station,
    peak: f64,
    dose: f64,
    usable_dose: f64,
    previous: Option<f64>,
    decoded: [Option<usize>; 2],
}

struct Request {
    number: usize,
    sent: u64,
    id: uuid::Uuid,
    channel: Channel,
    reference: LightProbes<1>,
    sensors: Vec<Sensor>,
    error: f64,
    floor: f64,
}

impl Request {
    fn enqueue<const N: usize>(
        space: &mut SpatialAether<N>,
        t: Setup,
        number: usize,
    ) -> Result<Self> {
        let scale = t.scale as f64;
        let reference = LightProbes::launch(
            space.sheet(),
            [LightDrag::FULL],
            PROBE_WORK * scale * scale,
            |[x, y]| beam(x as f64 / scale, y as f64 / scale, None),
        )?;
        let (channel, id) = send(space, t, None, number)?;
        Ok(Self {
            number,
            sent: space.sheet().tick(),
            id,
            channel,
            reference,
            sensors: Vec::new(),
            error: 0.,
            floor: AetherConfig::default().min_amplitude,
        })
    }

    fn sample<const N: usize>(
        &mut self,
        space: &SpatialAether<N>,
        t: Setup,
        joins: &[usize],
        g: Gates,
    ) -> Result<()> {
        let k = (space.sheet().tick() - self.sent) as usize;
        let mut levels = [0.; 2];
        for (i, level) in levels.iter_mut().enumerate() {
            let p = point(t, i);
            if joins.contains(&k) {
                let join = || space.station(p, self.channel.clone());
                self.sensors.push(Sensor {
                    side: i,
                    join: k,
                    instantaneous: join()?.with_threshold(g.peak)?,
                    // The solver's lattice time grows with the number of
                    // material cells per reference unit.
                    integrating: join()?.with_exposure_threshold(g.dose * t.scale as f64)?,
                    peak: 0.,
                    dose: 0.,
                    usable_dose: 0.,
                    previous: None,
                    decoded: [None; 2],
                });
            }
            *level = space
                .level_at(p, &self.channel, None)
                .ok_or("station outside sheet")?;
            let weak = self
                .reference
                .at(space.sheet(), p)
                .ok_or("missing reference")?
                .rate[0]
                .abs()
                / GAIN;
            self.error = self.error.max((*level - weak).abs());
        }
        for rx in &mut self.sensors {
            let level = levels[rx.side];
            if let Some(last) = rx.previous.replace(level) {
                rx.dose += 0.5 * t.dt * (level * level + last * last);
            }
            if level > self.floor {
                // A station cannot lower the medium's floor. Treat a
                // completely sub-floor peak as unusable even at gate 0.
                rx.peak = rx.peak.max(level);
                rx.usable_dose = rx.dose;
            }
            for (i, station) in [&mut rx.instantaneous, &mut rx.integrating]
                .into_iter()
                .enumerate()
            {
                let message = station.try_recv(space)?;
                if i == 1 {
                    let actual = station
                        .exposure(space, &self.channel, None)
                        .ok_or("missing exposure")?
                        / t.scale as f64;
                    if (actual - rx.dose).abs() > 1e-12 || (message.is_some() && rx.dose <= g.dose)
                    {
                        return Err("receiver exposure disagrees with quadrature".into());
                    }
                }
                if let Some(read) = message {
                    if *read.wave.id() != self.id
                        || read.wave.channel() != &self.channel
                        || read.wave.payload() != &json!({"job":self.number})
                        || read.wave.propagation_count() != 1
                        || read.tick != space.sheet().tick()
                        || rx.decoded[i].replace(k).is_some()
                    {
                        return Err("wrong, stale or duplicate request".into());
                    }
                }
            }
        }
        Ok(())
    }

    fn report(
        &self,
        t: Setup,
        g: Gates,
        rank: usize,
        energy_error: f64,
        out: &mut impl Write,
    ) -> Result<()> {
        if self.error > 1e-10 {
            return Err("reference and transmitted pulse differ".into());
        }
        for r in &self.sensors {
            let [peak, dose] = r.decoded.map(|n| n.map_or(-1., |k| k as f64 * t.dt));
            writeln!(
                out,
                "{},{},{rank},{},{},{},{},{},{},{},{peak},{dose},{},{energy_error}",
                self.sent as f64 * t.dt,
                self.number,
                r.join as f64 * t.dt,
                ["A", "B"][r.side],
                g.peak,
                g.dose,
                r.peak,
                r.dose,
                r.usable_dose,
                self.error
            )?;
        }
        Ok(())
    }
}

fn run<const N: usize>(
    p: &Protocol,
    joins: &[usize],
    g: Gates,
    out: &mut impl Write,
) -> Result<()> {
    let t = p.setup;
    let end = t.ticks(32.)?;
    let count = p.steps.iter().filter(|&&s| s == Step::Read).count();
    if p.count + count > N
        || joins.iter().any(|k| *k > end)
        || ![g.peak, g.dose]
            .into_iter()
            .all(|x| x.is_finite() && x >= 0.)
    {
        return Err("invalid gate, join, or too many independent waves".into());
    }
    let mut space = SpatialAether::<N>::simulated(
        p.medium()?,
        AetherConfig::default(),
        GAIN,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::microseconds((t.dt * 1e6).round() as i64),
    )?
    .with_material_attenuation();
    let (mut shots, mut number, mut heat) = (0, 0, 0.);
    let mut pending: Option<Request> = None;
    writeln!(out, "{HEADER}")?;
    let units = (t.scale * t.scale) as f64;
    for step in p.steps.iter().copied().chain([Step::Wait(end)]) {
        match step {
            Step::Flash(i) => {
                shots += 1;
                send(&mut space, t, Some(i), shots)?;
            }
            Step::Heat(rise, side) => {
                heat +=
                    space.deposit_heat(|[_, y], node| node.capacity * heating(t, rise, side, y))?;
            }
            Step::Read => {
                if pending.is_some() {
                    return Err("leave at least 32 time units between requests".into());
                }
                number += 1;
                let mut q = Request::enqueue(&mut space, t, number)?;
                q.sample(&space, t, joins, g)?;
                pending = Some(q);
            }
            Step::Wait(n) => {
                for _ in 0..n {
                    if let Some(q) = &mut pending {
                        space.advance_with_probes(&mut q.reference)?;
                        q.sample(&space, t, joins, g)?;
                        if space.sheet().tick() - q.sent == end as u64 {
                            let error = (space.sheet().balance().accounted_energy() - heat) / units
                                - shots as f64 * t.work
                                - number as f64 * PROBE_WORK;
                            q.report(t, g, space.rank(), error, out)?;
                            pending = None;
                        }
                    } else {
                        space.advance()?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut settings = Vec::new();
    let mut gates = Gates {
        peak: 0.161,
        dose: 0.071,
    };
    let mut extra = Vec::new();
    while let Some(flag) = args.next() {
        let mut number = || -> Result<f64> { Ok(args.next().ok_or("missing value")?.parse()?) };
        match flag.as_str() {
            "--help" => {
                println!(
                    "anneal_link {} [--also-join T ...] [--threshold P] [--dose D]",
                    anneal::HELP
                );
                println!("Each --read emits an actual request. Separate requests by at least 32 time units, at most {MODES} total waves.");
                return Ok(());
            }
            "--threshold" => gates.peak = number()?,
            "--dose" => gates.dose = number()?,
            "--also-join" => extra.push(number()?),
            _ => settings.push(flag),
        }
    }
    let p = Protocol::parse(settings.into_iter())?;
    let mut joins = vec![p.join];
    for time in extra {
        joins.push(p.setup.ticks(time)?);
    }
    joins.sort_unstable();
    joins.dedup();
    let mut out = io::BufWriter::new(io::stdout().lock());
    run::<MODES>(&p, &joins, gates, &mut out)?;
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_receivers_join_only_after_emission() -> Result<()> {
        let t = Setup::default();
        let p = Protocol::parse("--heat 0.02".split_whitespace().map(str::to_string))?;
        let mut space = SpatialAether::<2>::simulated(
            p.medium()?,
            AetherConfig::default(),
            GAIN,
            DateTime::<Utc>::UNIX_EPOCH,
            TimeDelta::milliseconds(80),
        )?
        .with_material_attenuation();
        let mut reading = Request::enqueue(&mut space, t, 1)?;
        let level = space.sheet().balance().optical;
        let before = space.now();
        assert!(space.deposit_heat(|_, node| 0.02 * node.capacity)? > 0.);
        assert_eq!(space.sheet().balance().optical, level);
        assert_eq!(space.rank(), 1);
        assert_eq!(space.now(), before);
        let gates = Gates { peak: 0., dose: 0. };
        let join = [2, 5];
        for k in 0..=6 {
            if k > 0 {
                space.advance_with_probes(&mut reading.reference)?;
            }
            reading.sample(&space, t, &join, gates)?;
            assert_eq!(
                reading.sensors.len(),
                2 * join.iter().filter(|&&j| k >= j).count()
            );
            for r in &reading.sensors {
                assert_eq!(r.decoded, [None; 2]);
                assert_eq!((r.peak, r.usable_dose), (0., 0.));
                if r.join == k {
                    assert_eq!(r.dose, 0.);
                }
            }
        }
        Ok(())
    }
}
