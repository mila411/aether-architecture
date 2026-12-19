//! Can heat from previous transmissions redirect a later wave?
//! Build and run instructions, units, controls and expected failures are in
//! ../docs/notes/THERMAL_FEEDBACK.md. Use an optimized binary for multi-round runs.
//! Options include --controls, --refine, --grid, --jobs, --arrival, --local 0.18 and --trace.
#[path = "thermal/medium.rs"]
mod medium;
use aether_core::{
    spatial::{HeatBath, ThermalFeedback, ThermalFluctuations},
    AetherConfig, Channel, SpatialAether, Wave,
};
use anyhow::{anyhow, ensure, Result};
use chrono::{DateTime, TimeDelta, Utc};
use medium::{ACTIVE, CAPACITY, EDGE, GAIN, PROBE_WORK, WORK, Y};
use serde_json::json;
use std::io::{self, Write};

const JOB: &str = "jobs.probe";
const CONDUCTIVITY: f64 = 0.0007;
const MID: usize = 7;
const PASSIVE: ThermalFeedback = ThermalFeedback {
    expansion: 0.,
    modulus_slope: 0.,
    viscosity_slope: 0.,
};

// Physical dimensions stay fixed at 24 × 14 as cells per length change.
struct Lab<const N: usize> {
    air: SpatialAether<N>,
    scale: usize,
    dt: f64,
    injected: f64,
    traffic_work: f64,
    peak_error: f64,
}

struct Reading {
    fraction: [f64; 2],
    decoded: [f64; 2],
    peak_level: [f64; 2],
    peak_at: [f64; 2],
    rise: [f64; 2],
    element_rise: f64,
    density: f64,
    stiffness: f64,
    viscosity: f64,
}

struct Setup {
    law: ThermalFeedback,
    scale: usize,
    refine_time: usize,
    conductivity: f64,
    bath: HeatBath,
    fluctuations: ThermalFluctuations,
    two_stage: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            law: ACTIVE,
            scale: 1,
            refine_time: 1,
            conductivity: CONDUCTIVITY,
            bath: HeatBath::default(),
            fluctuations: ThermalFluctuations::default(),
            two_stage: false,
        }
    }
}

impl<const N: usize> Lab<N> {
    fn new(
        law: ThermalFeedback,
        scale: usize,
        refine_time: usize,
        conductivity: f64,
    ) -> Result<Self> {
        Self::configured(Setup {
            law,
            scale,
            refine_time,
            conductivity,
            ..Setup::default()
        })
    }

    fn configured(setup: Setup) -> Result<Self> {
        let Setup {
            law,
            scale,
            refine_time,
            conductivity,
            bath,
            fluctuations,
            two_stage,
        } = setup;
        let step_ms = 80 / (scale * refine_time);
        let dt = step_ms as f64 / 1000.;
        let mut sheet = medium::sheet(law, scale, dt, conductivity, bath, false)
            .and_then(|s| s.with_thermal_fluctuations(fluctuations))
            .map_err(|e| anyhow!(e))?;
        if two_stage {
            sheet = sheet.with_two_stage_integrator().map_err(|e| anyhow!(e))?;
        }
        let air = SpatialAether::simulated(
            sheet,
            AetherConfig::default(),
            GAIN,
            DateTime::<Utc>::UNIX_EPOCH,
            TimeDelta::milliseconds(step_ms as i64),
        )?
        .with_material_attenuation();
        Ok(Self {
            air,
            scale,
            dt,
            injected: 0.,
            traffic_work: WORK,
            peak_error: 0.,
        })
    }

    fn check(&mut self) {
        let actual =
            self.air.sheet().balance().accounted_energy() / (self.scale * self.scale) as f64;
        if self.injected > 0. {
            let error = actual / self.injected - 1.;
            self.peak_error = self.peak_error.max(error.abs());
        }
    }

    fn step(&mut self) -> Result<()> {
        self.air.advance()?;
        self.check();
        Ok(())
    }

    fn wait(&mut self, t: f64) -> Result<()> {
        for _ in 0..(t / self.dt).round() as usize {
            self.step()?;
        }
        Ok(())
    }

    fn emit(&mut self, wave: Wave, work: f64, profile: impl Fn(f64, f64) -> f64) -> Result<()> {
        let sheet = self.air.sheet();
        let s = self.scale as f64;
        let [width, height] = sheet.dimensions();
        let shape = |[x, y]: [usize; 2]| profile(x as f64 / s, y as f64 / s);
        let mut norm = 0.;
        for y in 0..height {
            for x in 0..width {
                let mass = sheet.thermal_node(x, y).unwrap().capacity / CAPACITY;
                norm += mass * shape([x, y]).powi(2);
            }
        }
        // Excite a fresh orthogonal band. Work stays fixed under grid
        // refinement, heating, expansion and changes in medium stiffness.
        let factor = s * (2. * work / norm).sqrt() / GAIN;
        let before = sheet.balance().energy();
        ensure!(self
            .air
            .emit_velocity_profile(wave, |p| factor * shape(p))?);
        let injected = (self.air.sheet().balance().energy() - before) / (s * s);
        ensure!((injected - work).abs() < 1e-10);
        self.injected += injected;
        self.check();
        Ok(())
    }

    fn traffic(&mut self, side: usize, index: usize) -> Result<()> {
        let wave = Wave::builder("traffic.local")
            .timestamp(self.air.now())
            .interference_key(format!("sender-{index}"))
            .payload(json!(index))
            .build();
        // A spatially modulated burst with a Gaussian envelope. No direct
        // change to temperatures, material parameters or routing tables.
        self.emit(wave, self.traffic_work, |x, y| medium::traffic(side, x, y))
    }

    fn power(&self, band: &Channel) -> [f64; 2] {
        let mut pair = [0.; 2];
        let [width, height] = self.air.sheet().dimensions();
        for y in 0..height {
            for x in EDGE * self.scale..width {
                let p = self.air.absorption_power(x, y, band, None).unwrap();
                if y == MID * self.scale {
                    pair[0] += p * 0.5;
                    pair[1] += p * 0.5;
                } else {
                    pair[usize::from(y > MID * self.scale)] += p;
                }
            }
        }
        pair
    }

    fn probe(
        &mut self,
        index: usize,
        threshold: Option<f64>,
        mut trace: Option<&mut dyn Write>,
    ) -> Result<Reading> {
        let s = self.scale as f64;
        let state = |y| {
            self.air
                .sheet()
                .at([10. * s, y * s])
                .ok_or_else(|| anyhow!("outside"))
        };
        let [a, b] = [state(Y[0])?, state(Y[1])?];
        let msg = Wave::builder(format!("{JOB}.{index}"))
            .timestamp(self.air.now())
            .payload(json!(index))
            .build();
        let id = *msg.id();
        let band = msg.channel().clone();
        let points = Y.map(|y| [EDGE as f64 * s, y * s]);
        let station = |position| {
            self.air
                .station(position, band.clone())?
                .with_threshold(threshold.unwrap_or(0.))
        };
        let mut stations = [station(points[0])?, station(points[1])?];
        self.emit(msg, PROBE_WORK, |x, _| medium::probe(x))?;
        let mut sum = [0.; 2];
        let mut peak = [0.; 2];
        let mut peak_at = [0.; 2];
        let mut first = [0.; 2];
        let mut peak_level = [0_f64; 2];
        let mut prev = self.power(&band);
        for i in 1..=(32. / self.dt).round() as usize {
            self.step()?;
            let t = self.dt * i as f64;
            let power = self.power(&band);
            for j in 0..2 {
                // Power is in grid energy per grid time. Convert both
                // to physical units and divide by injected probe work.
                sum[j] += (prev[j] + power[j]) * 0.5 * self.dt / (s * PROBE_WORK);
                if power[j] > peak[j] {
                    peak[j] = power[j];
                    peak_at[j] = t;
                }
                let level = self
                    .air
                    .level_at(points[j], &band, None)
                    .ok_or_else(|| anyhow!("probe outside"))?;
                peak_level[j] = peak_level[j].max(level);
                if first[j] == 0. {
                    if let Some(read) = stations[j].try_recv(&self.air)? {
                        ensure!(read.wave.id() == &id && read.wave.payload() == &json!(index));
                        first[j] = t;
                    }
                }
            }
            if let Some(out) = trace.as_deref_mut() {
                writeln!(
                    out,
                    "{t:.4},{:.9},{:.9},{:.9},{:.9},{:.4},{:.4}",
                    power[0] / (s * PROBE_WORK),
                    power[1] / (s * PROBE_WORK),
                    sum[0],
                    sum[1],
                    first[0],
                    first[1]
                )?;
            }
            prev = power;
        }
        if threshold.is_none() {
            ensure!(first[0] > 0. && first[1] > 0., "a worker missed the probe");
        }
        Ok(Reading {
            fraction: sum,
            decoded: first,
            peak_level,
            peak_at,
            rise: [a.temperature_rise, b.temperature_rise],
            element_rise: b.element_temperature_rise,
            density: b.material.density(),
            stiffness: b.material.shear_modulus(),
            viscosity: b.dissipation.optical_viscosity / s,
        })
    }
}

fn compare(
    out: &mut dyn Write,
    name: &str,
    law: ThermalFeedback,
    doses: usize,
    side: usize,
    mesh: [usize; 2],
    trace: bool,
) -> Result<Reading> {
    let mut lab = Lab::<5>::new(law, mesh[0], mesh[1], CONDUCTIVITY)?;
    // The probe goes out at the same time in all four dose cases.
    for i in 0..4 {
        if i + doses >= 4 {
            lab.traffic(side, i)?;
        }
        lab.wait(3.2)?;
    }
    lab.wait(4.)?;
    let traffic_work = lab.injected;
    let r = lab.probe(42, None, if trace { Some(&mut *out) } else { None })?;
    if !trace {
        let [a, b] = r.fraction;
        writeln!(
            out,
            "{name},{},{:.3},{traffic_work:.6},{PROBE_WORK:.6},{:.6},{:.6},{:.6},{:.6},{:.6},\
             {:.6},{a:.9},{b:.9},{:.9},{:.9},{:.4},{:.4},{:.4},{:.4},{:.8},{:.8},{:.9}",
            lab.scale,
            lab.dt,
            r.rise[0],
            r.rise[1],
            r.element_rise,
            r.density,
            r.stiffness,
            r.viscosity,
            a + b,
            a / (a + b),
            r.decoded[0],
            r.decoded[1],
            r.peak_at[0],
            r.peak_at[1],
            r.peak_level[0],
            r.peak_level[1],
            lab.peak_error
        )?;
    }
    Ok(r)
}

#[derive(Clone, Copy)]
enum Rule {
    Energy,
    Arrival,
}

// Both stations decode the same frame. This *explicit* arbitration step
// demonstrates what an application can and cannot infer from the field.
fn jobs(
    out: &mut dyn Write,
    name: &str,
    law: ThermalFeedback,
    rule: Rule,
    mut side: usize,
    refinement: usize,
) -> Result<[usize; 2]> {
    // Two fresh bands per job. No messages, heat or residual motion
    // are cleared between rounds, including during arbitration.
    let mut lab = Lab::<16>::new(law, 1, refinement, CONDUCTIVITY)?;
    let mut load = [0usize; 2];
    for i in 0..8 {
        // One already-active worker starts the sequence. From then on
        // each accepted job creates next round's local communication.
        lab.traffic(side, i)?;
        lab.wait(4.)?;
        let r = lab.probe(i, None, None)?;
        let [a, b] = r.fraction;
        let [ta, tb] = r.decoded;
        let scores = match rule {
            Rule::Energy => [a, b],
            Rule::Arrival => [-ta, -tb],
        };
        // Explicit priority to A for equal observations.
        let winner = usize::from(scores[1] > scores[0]);
        load[winner] += 1;
        ensure!(lab.air.rank() == 2 * (i + 1));
        let label = ["A", "B"];
        writeln!(
            out,
            "{name},{i},{},{:.6},{:.6},{a:.9},{b:.9},{ta:.4},{tb:.4},{},{},{},{},{},{:.9}",
            label[side],
            r.rise[0],
            r.rise[1],
            scores[0] == scores[1],
            label[winner],
            load[0],
            load[1],
            lab.air.rank(),
            lab.peak_error
        )?;
        side = winner;
    }
    Ok(load)
}

// This experiment has no broker-side winner. Each station independently
// accepts a decoded job and sends one local response in the next round.
// There can be two responses or none. Preserve both outcomes.
fn local(out: &mut dyn Write, threshold: f64, options: &[String]) -> Result<()> {
    ensure!(
        threshold.is_finite() && threshold >= 0.01,
        "threshold must be finite and ≥ 0.01"
    );
    let mut setup = Setup::default();
    let mut initial = None;
    let mut delay = 4_f64;
    let mut rounds = 8;
    let mut work = WORK;
    let mut args = options.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| anyhow!("missing value for {arg}"))
        };
        match arg.as_str() {
            "--passive" => setup.law = PASSIVE,
            "--mirror" | "--cold" | "--both" => {
                ensure!(initial.is_none(), "choose only one initial condition");
                initial = Some(match arg.as_str() {
                    "--mirror" => [true, false],
                    "--both" => [true, true],
                    _ => [false, false],
                });
            }
            "--delay" => delay = value()?.parse()?,
            "--refine" => setup.refine_time = 2,
            "--grid" => setup.scale = 2,
            "--conductivity" => setup.conductivity = value()?.parse()?,
            "--surface" => setup.bath.surface = value()?.parse()?,
            "--two-stage" => setup.two_stage = true,
            "--fluctuations" => {
                setup.fluctuations.boltzmann = value()?.parse()?;
                setup.fluctuations.seed = value()?.parse()?;
            }
            "--edge" => setup.bath.edge = value()?.parse()?,
            "--radiation" => setup.bath.radiation = value()?.parse()?,
            "--rounds" => rounds = value()?.parse()?,
            "--work" => work = value()?.parse()?,
            _ => anyhow::bail!("unknown --local option {arg}"),
        }
    }
    ensure!((1..=16).contains(&rounds), "expected 1 to 16 rounds");
    ensure!(work.is_finite() && work >= 0., "expected nonnegative work");
    if work == 0. {
        ensure!(
            initial.is_none_or(|prior| prior == [false, false]),
            "a primer needs positive work"
        );
        initial = Some([false, false]);
    }
    let run = LocalRun {
        rounds,
        threshold,
        work,
        conductivity: setup.conductivity,
        delay,
        seed: initial.unwrap_or([false, true]),
    };
    if rounds == 1 && run.seed == [false, false] {
        run.measure(Lab::<1>::configured(setup)?, out)
    } else if rounds <= 8 {
        run.measure(Lab::<24>::configured(setup)?, out)
    } else {
        run.measure(Lab::<48>::configured(setup)?, out)
    }
}

struct LocalRun {
    rounds: usize,
    threshold: f64,
    work: f64,
    conductivity: f64,
    delay: f64,
    seed: [bool; 2],
}

impl LocalRun {
    fn measure<const N: usize>(self, mut lab: Lab<N>, out: &mut dyn Write) -> Result<()> {
        let Self {
            rounds,
            threshold,
            work,
            conductivity,
            delay,
            seed,
        } = self;
        let scale = lab.scale;
        lab.traffic_work = work;
        let mut responders = seed;
        ensure!(
            (0.0..=32.).contains(&delay)
                && (delay - (delay / lab.dt).round() * lab.dt).abs() < 1e-10,
            "delay must be 0 to 32 and a multiple of dt"
        );
        writeln!(
        out,
        "threshold,conductivity,resolution,dt,job,prior_A,prior_B,rise_A,rise_B,level_A,level_B,\
         accepted_A,accepted_B,accepted_count,rank,peak_energy_error"
    )?;
        for job in 0..rounds {
            for (side, active) in responders.iter().enumerate() {
                if *active {
                    lab.traffic(side, 2 * job + side)?;
                }
            }
            lab.wait(delay)?;
            let r = lab.probe(job, Some(threshold), None)?;
            let accepted = r.decoded.map(|t| t > 0.);
            let count = accepted.iter().filter(|v| **v).count();
            writeln!(
            out,
            "{threshold},{conductivity},{scale},{:.3},{job},{},{},{:.6},{:.6},{:.8},{:.8},{},{},{count},{},{:.9}",
            lab.dt,
            responders[0],
            responders[1],
            r.rise[0],
            r.rise[1],
            r.peak_level[0],
            r.peak_level[1],
            accepted[0],
            accepted[1],
            lab.air.rank(),
            lab.peak_error
        )?;
            responders = if work == 0. { [false; 2] } else { accepted };
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let usage = "thermal_routing [--controls | --refine | --grid | --trace | \
        (--jobs | --arrival) [--mirror | --refine] | --local LEVEL [--conductivity K] \
        [--work W] [--surface H] [--edge H] [--radiation R] [--passive] [--mirror | --cold | --both] [--delay T] [--refine] [--grid] [--fluctuations K SEED] [--two-stage] [--rounds N]]";
    let mode = args.first().map(String::as_str).unwrap_or("");
    if mode == "--local" {
        ensure!(args.len() >= 2, usage);
        local(&mut out, args[1].parse()?, &args[2..])?;
        return Ok(out.flush()?);
    }
    ensure!(
        args.len() <= 1 || (args.len() == 2 && matches!(mode, "--jobs" | "--arrival")),
        usage
    );
    match mode {
        "--trace" => {
            writeln!(
                out,
                "t,power_A,power_B,received_A,received_B,first_A,first_B"
            )?;
            compare(&mut out, "hot_B", ACTIVE, 4, 1, [1, 1], true)?;
        }
        "--jobs" | "--arrival" => {
            let rule = if mode == "--arrival" {
                Rule::Arrival
            } else {
                Rule::Energy
            };
            writeln!(
                out,
                "case,job,prior_sender,rise_A,rise_B,fraction_A,fraction_B,first_A,\
                           first_B,tie,winner,count_A,count_B,rank,peak_energy_error"
            )?;
            let (side, refinement) = match args.get(1).map(String::as_str) {
                None => (1, 1),
                Some("--mirror") => (0, 1),
                Some("--refine") => (1, 2),
                _ => anyhow::bail!(usage),
            };
            if args.len() == 1 {
                jobs(&mut out, "passive", PASSIVE, rule, side, refinement)?;
            }
            jobs(&mut out, "feedback", ACTIVE, rule, side, refinement)?;
        }
        "" | "--refine" | "--grid" | "--controls" => {
            let mesh = match mode {
                "--refine" => [1, 2],
                "--grid" => [2, 1],
                _ => [1, 1],
            };
            writeln!(out, "case,resolution,dt,traffic_work,probe_work,rise_A,rise_B,element_rise_B,\
                           density_B,modulus_B,viscosity_B,fraction_A,fraction_B,total,share_A,first_A,\
                           first_B,peak_A,peak_B,level_A,level_B,peak_energy_error")?;
            let mut run =
                |name, law, count, side| compare(&mut out, name, law, count, side, mesh, false);
            if mode == "--controls" {
                run(
                    "expansion",
                    ThermalFeedback {
                        expansion: ACTIVE.expansion,
                        ..PASSIVE
                    },
                    4,
                    1,
                )?;
                run(
                    "elastic",
                    ThermalFeedback {
                        modulus_slope: ACTIVE.modulus_slope,
                        ..PASSIVE
                    },
                    4,
                    1,
                )?;
                run(
                    "viscosity",
                    ThermalFeedback {
                        viscosity_slope: ACTIVE.viscosity_slope,
                        ..PASSIVE
                    },
                    4,
                    1,
                )?;
                run(
                    "softening",
                    ThermalFeedback {
                        modulus_slope: -1.,
                        ..ACTIVE
                    },
                    4,
                    1,
                )?;
            } else {
                run("cold", ACTIVE, 0, 1)?;
                run("passive", PASSIVE, 4, 1)?;
                if mode.is_empty() {
                    run("one_B", ACTIVE, 1, 1)?;
                    run("two_B", ACTIVE, 2, 1)?;
                }
                run("hot_B", ACTIVE, 4, 1)?;
                run("hot_A", ACTIVE, 4, 0)?;
            }
        }
        _ => anyhow::bail!(usage),
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_local_receiver_follows_the_field_when_the_sender_is_mirrored() -> Result<()> {
        for (side, law, expected) in [
            (1, ACTIVE, [true, false]),
            (0, ACTIVE, [false, true]),
            (1, PASSIVE, [false, false]),
        ] {
            let mut lab = Lab::<2>::new(law, 1, 1, 0.05)?;
            lab.traffic(side, 0)?;
            lab.wait(4.)?;
            let p = lab.probe(0, Some(0.18), None)?;
            assert!(p.rise[side] > p.rise[1 - side]);
            assert_eq!(p.decoded.map(|t| t > 0.), expected);
            assert_eq!(p.peak_level.map(|level| level > 0.18), expected);
            assert!(lab.peak_error < 0.006);
        }
        Ok(())
    }

    #[test]
    fn an_unprimed_probe_is_decoded_where_the_fluctuating_medium_carries_it() -> Result<()> {
        let bath = HeatBath {
            surface: 0.002,
            ..Default::default()
        };
        let noise = ThermalFluctuations {
            boltzmann: 0.0001,
            seed: 1,
        };
        let mut lab = Lab::<1>::configured(Setup {
            conductivity: 0.05,
            bath,
            fluctuations: noise,
            two_stage: true,
            ..Setup::default()
        })?;
        lab.wait(4.)?;
        assert_eq!(lab.air.rank(), 0);
        assert_eq!(lab.air.sheet().balance().optical, 0.);
        // probe checks the decoded id and payload at each crossing.
        let reading = lab.probe(0, Some(0.18), None)?;
        let crossed = reading.peak_level.map(|v| v > 0.18);
        assert_eq!(crossed, [true, false]);
        assert_eq!(reading.decoded.map(|t| t > 0.), crossed);
        Ok(())
    }

    #[test]
    fn reject_conflicting_and_unresolved_local_conditions() {
        for args in [
            vec!["--cold", "--mirror"],
            vec!["--rounds", "17"],
            vec!["--surface", "-0.1"],
            vec!["--fluctuations", "-1", "42"],
            vec!["--fluctuations", "0.001"],
            vec!["--work", "NaN"],
            vec!["--work", "0", "--both"],
            vec!["--delay", "0.01"],
            vec!["--conductivity", "-1"],
        ] {
            let args = args.into_iter().map(str::to_string).collect::<Vec<_>>();
            assert!(local(&mut Vec::new(), 0.18, &args).is_err());
        }
    }
}
