//! How long is a transmission readable, and how long does it change the next one?
//! cargo run -p aether-core --example lifetime [-- --trace | --refine | --memory [--refine] | --materials [--refine]]
use aether_core::{
    spatial::{Dissipation, ElasticSheet, Material},
    AetherConfig, Channel, SpatialAether, Wave,
};
use anyhow::{anyhow, ensure, Result};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use std::io::{self, Write};

type Air = SpatialAether<2>;
const GAIN: f64 = 0.65;
const SOURCE: [f64; 2] = [3., 3.];
const PROBE: [f64; 2] = [6., 3.];
const BAND: &str = "telemetry.load";
const DURATION: usize = 48;

fn medium(p: Dissipation, hz: usize) -> Result<Air> {
    let sheet = ElasticSheet::<2>::uniform(9, 7, Material::REFERENCE, 1. / hz as f64)
        .and_then(|s| s.with_dissipation(p))
        .map_err(|e| anyhow!(e))?;
    Ok(SpatialAether::simulated(
        sheet,
        AetherConfig::default(),
        GAIN,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::nanoseconds(1_000_000_000 / hz as i64),
    )?
    .with_material_attenuation())
}

fn losses(viscosity: f64, optical: f64, absorption: f64) -> Dissipation {
    Dissipation {
        shear_viscosity: viscosity,
        bulk_viscosity: 0.7 * viscosity,
        optical_viscosity: optical,
        optical_relaxation_time: 0.,
        absorption_rate: absorption,
        specific_heat: 1.3,
        conductivity: 0.23,
    }
}

fn transmit(s: &mut Air, amplitude: f64) -> Result<uuid::Uuid> {
    let pulse = Wave::builder(BAND)
        .amplitude(amplitude)
        .timestamp(s.now())
        .payload(json!(42))
        .build();
    let id = *pulse.id();
    ensure!(s.emit_at(SOURCE, pulse)?);
    Ok(id)
}

#[derive(Default)]
struct Window {
    first: Option<f64>,
    last: Option<f64>,
    windows: usize,
    peak: f64,
    inside: bool,
}

// New station on every tick, to measure the opportunity for late join.
// No absorption command, reclamation, or second message in this experiment.
fn observe(
    out: &mut impl Write,
    name: &str,
    p: Dissipation,
    hz: usize,
    trace: bool,
    probes: &[[f64; 2]],
) -> Result<()> {
    let mut s = medium(p, hz)?;
    let band = Channel::new(BAND);
    let floor = AetherConfig::default().min_amplitude;
    // A newly plucked spring stores G + H times as much energy as
    // the unit reference material. Compare at equal injected work.
    let id = transmit(&mut s, (1. + p.relaxation_modulus()).sqrt().recip())?;
    let e0 = s.sheet().balance().energy();
    ensure!((e0 - 2. * GAIN * GAIN).abs() < 1e-12);
    let mut windows: Vec<_> = probes.iter().map(|_| Window::default()).collect();
    let mut quiet = None;
    let mut worst = 0_f64;
    for tick in 0..=DURATION * hz {
        if tick > 0 {
            s.advance()?;
        }
        let t = tick as f64 / hz as f64;
        let bound = s.level_bound();
        let b = s.sheet().balance();
        let error = b.energy() / e0 - 1.;
        worst = worst.max(error.abs());
        if bound < floor {
            quiet.get_or_insert(t);
        }
        for (&probe, window) in probes.iter().zip(&mut windows) {
            let level = s
                .level_at(probe, &band, None)
                .ok_or_else(|| anyhow!("outside sheet"))?;
            window.peak = window.peak.max(level);
            let sample = s.station(probe, BAND)?.try_recv(&s)?;
            let decoded = sample.is_some();
            if let Some(r) = sample {
                ensure!(r.wave.id() == &id && r.wave.payload() == &json!(42));
                window.first.get_or_insert(t);
                window.last = Some(t);
                if !window.inside {
                    window.windows += 1;
                }
            }
            window.inside = decoded;
            ensure!(level <= bound);
            if trace {
                let rise = s
                    .sheet()
                    .at(SOURCE)
                    .ok_or_else(|| anyhow!("source outside sheet"))?
                    .temperature_rise;
                writeln!(
                    out,
                    "{name},{t:.4},{level:.9},{decoded},{bound:.9},{:.12e},{:.12e},\
                     {:.12e},{:.12e},{:.12e},{rise:.9},{error:.9}",
                    b.optical,
                    b.kinetic + b.strain,
                    b.generated.optical(),
                    b.generated.mechanical(),
                    b.thermal
                )?;
            }
        }
    }
    if !trace {
        let time = |t: Option<f64>| t.map(|x| format!("{x:.4}")).unwrap_or_default();
        let b = s.sheet().balance();
        for (&[x, y], window) in probes.iter().zip(windows) {
            writeln!(
                out,
                "{name},{:.4},{x},{y},{},{},{},{},{:.8},{:.9e},{:.9e},{:.9},{worst:.9}",
                s.sheet().time_step(),
                time(window.first),
                time(window.last),
                window.windows,
                time(quiet),
                window.peak,
                b.optical,
                b.kinetic + b.strain,
                b.thermal
            )?;
        }
    }
    Ok(())
}

// Distinct channels share the mechanical state. Their optical components
// are orthogonal. Compare the entire new signal to an unilluminated control.
fn next_message(mut s: Air, hz: usize) -> Result<Vec<f64>> {
    let band = Channel::new("other.probe");
    let msg = Wave::builder(band.clone())
        .timestamp(s.now())
        .amplitude(0.5)
        .payload(json!(63))
        .build();
    let id = *msg.id();
    ensure!(s.emit_at([4., 3.], msg)?);
    let mut rx = s.station(PROBE, band.clone())?;
    let mut received = false;
    let mut signal = Vec::with_capacity(8 * hz.min(25));
    for tick in 0..8 * hz {
        s.advance()?;
        if !received {
            if let Some(read) = rx.try_recv(&s)? {
                ensure!(read.wave.id() == &id && read.wave.payload() == &json!(63));
                received = true;
            }
        }
        // Compare at the same observation instants as Δt is refined.
        if (tick + 1) % (hz / 25).max(1) == 0 {
            signal.push(
                s.level_at(PROBE, &band, None)
                    .ok_or_else(|| anyhow!("probe outside sheet"))?,
            );
        }
    }
    ensure!(received, "second observation was lost");
    Ok(signal)
}

fn waveform_difference(data: &[f64], reference: &[f64]) -> f64 {
    let scale = reference.iter().map(|x| x * x).sum::<f64>();
    let difference = data
        .iter()
        .zip(reference)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f64>();
    (difference / scale).sqrt()
}

fn memory(out: &mut impl Write, hz: usize, delays: &[usize]) -> Result<()> {
    for (name, p) in [
        ("optical_only", losses(0., 0.1, 0.45)),
        ("viscous", losses(0.48, 0.1, 0.45)),
    ] {
        let reference = next_message(medium(p, hz)?, hz)?;
        for &delay in delays {
            let mut s = medium(p, hz)?;
            transmit(&mut s, 1.)?;
            for _ in 0..delay * hz {
                s.advance()?;
            }
            let b = s.sheet().balance();
            let data = next_message(s, hz)?;
            let difference = waveform_difference(&data, &reference);
            writeln!(
                out,
                "{name},{:.4},{delay},{:.9e},{:.9e},{:.9},{difference:.9}",
                1. / hz as f64,
                b.optical,
                b.kinetic + b.strain,
                b.thermal
            )?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let viscous = losses(0.48, 0.1, 0.45);
    let summary = "case,dt,x,y,first,last,windows,quiet_bound,peak,final_optical,\
                   final_mechanical,final_heat,peak_energy_error";
    match args.as_slice() {
        [flag, rest @ ..] if flag == "--memory" => {
            writeln!(
                out,
                "case,dt,wait,prior_optical,prior_mechanical,prior_heat,\
                           relative_waveform_difference"
            )?;
            match rest {
                [] => memory(&mut out, 25, &[1, 8, 16, 32, 48])?,
                [f] if f == "--refine" => {
                    for hz in [25, 50, 100] {
                        memory(&mut out, hz, &[48])?;
                    }
                }
                _ => anyhow::bail!("lifetime --memory [--refine]"),
            }
        }
        [flag] if flag == "--refine" => {
            writeln!(out, "{summary}")?;
            for hz in [25, 50, 100] {
                observe(&mut out, "viscous", viscous, hz, false, &[PROBE])?;
            }
        }
        [flag, rest @ ..] if flag == "--materials" => {
            let hz = match rest {
                [] => 25,
                [f] if f == "--refine" => 50,
                _ => anyhow::bail!("lifetime --materials [--refine]"),
            };
            writeln!(out, "{summary}")?;
            for (name, viscosity, tau) in [
                ("eta_0.10", 0.10, 0.),
                ("eta_0.20", 0.20, 0.),
                ("eta_0.20_tau_0.25", 0.20, 0.25),
                ("eta_0.20_tau_1.00", 0.20, 1.),
            ] {
                observe(
                    &mut out,
                    name,
                    Dissipation {
                        optical_relaxation_time: tau,
                        ..Dissipation::viscous(viscosity)
                    },
                    hz,
                    false,
                    &[PROBE, [5., 3.], [3., 5.], [7., 2.]],
                )?;
            }
        }
        [] | [_] => {
            let trace = !args.is_empty();
            ensure!(
                !trace || args[0] == "--trace",
                "lifetime [--trace | --refine | --memory [--refine] | --materials [--refine]]"
            );
            if trace {
                writeln!(
                    out,
                    "case,t,level,decoded,bound,optical,mechanical,heat_from_light,\
                               heat_from_motion,stored_heat,source_rise,energy_error"
                )?;
            } else {
                writeln!(out, "{summary}")?;
            }
            for (name, p) in [
                ("lossless", Dissipation::default()),
                ("optical_only", losses(0., 0.1, 0.45)),
                ("mild", losses(0.48, 0.045, 0.18)),
                ("viscous", viscous),
            ] {
                observe(&mut out, name, p, 25, trace, &[PROBE])?;
            }
        }
        _ => anyhow::bail!(
            "lifetime [--trace | --refine | --memory [--refine] | --materials [--refine]]"
        ),
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prior_transmission_has_a_mechanical_effect_on_a_different_band() -> Result<()> {
        let hz = 10;
        let compare = |viscosity| -> Result<f64> {
            let p = losses(viscosity, 0.1, 0.45);
            let control = next_message(medium(p, hz)?, hz)?;
            let mut s = medium(p, hz)?;
            transmit(&mut s, 1.)?;
            for _ in 0..32 * hz {
                s.advance()?;
            }
            let b = s.sheet().balance();
            assert!(b.optical < 1e-8 && b.thermal > 0.8);
            Ok(waveform_difference(&next_message(s, hz)?, &control))
        };
        let ringing = compare(0.)?;
        let quiet = compare(0.48)?;
        assert!(ringing > 0.01 && quiet < ringing / 10.);
        Ok(())
    }
}
