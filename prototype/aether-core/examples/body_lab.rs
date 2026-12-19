//! One inclusion and no software. Write the medium, then fork the full
//! state, either keeping the inert body or extracting only that body.
#[allow(dead_code)]
#[path = "thermal/anneal.rs"]
mod anneal;
#[path = "thermal/body.rs"]
mod body;
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/phase.rs"]
mod phase;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;

use aether_optics::{BodyState, FrozenOptics};
use body::{hat, patch, Experiment};
use medium::{EDGE, GAIN, PROBE_WORK};
use plastic::{beam, Result, Setup, Sheet};
use std::io::{self, Write};

const HELP: &str = "body_lab [--drive incident|local|dark] [--idle T] [--trace]";
const TRACE:&str="background,time,body_present,body_rise,absorbed,supplied,released,body_heat,host_rise,ring_rise,area,modulus,viscosity,disorder,thermal,mechanical,optical,bath,input_work,removed,error,thermoelastic,phase_entropy,removed_heat,removed_kinetic,removed_optical";
const PROBE:&str="background,idle,body_rise,host_rise,ring_rise,area,disorder,removed,body_loss,strip,center,flank,peak,peak_time,dose,static_cut14,static_cut19,static_strip,input_work,error";

#[derive(Clone, Copy, PartialEq)]
enum Drive {
    Incident,
    Local,
    Dark,
}
struct Trial {
    exp: Experiment,
    drive: Drive,
    idle: usize,
    trace: bool,
}

impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let (mut drive, mut idle, mut trace) = (Drive::Incident, None, false);
        let mut settings = Vec::new();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--drive" => {
                    drive = match args.next().ok_or(HELP)?.as_str() {
                        "incident" => Drive::Incident,
                        "local" => Drive::Local,
                        "dark" => Drive::Dark,
                        _ => return Err(HELP.into()),
                    }
                }
                "--idle" => idle = Some(args.next().ok_or(HELP)?.parse()?),
                "--trace" => trace = true,
                "--join" => return Err(HELP.into()),
                _ => settings.push(arg),
            }
        }
        let exp = Experiment::parse(settings.into_iter())?;
        let idle = exp
            .setup()
            .ticks(idle.unwrap_or(if trace { 96. } else { 0. }))?;
        if idle > exp.setup().ticks(256.)? {
            return Err(HELP.into());
        }
        Ok(Self {
            exp,
            drive,
            idle,
            trace,
        })
    }
}

struct History {
    sheet: Sheet,
    t: Setup,
    site: [usize; 2],
    input: f64,
    removed: Option<BodyState<2>>,
}

impl History {
    fn area(&self) -> f64 {
        (self.t.scale * self.t.scale) as f64
    }
    fn extracted(&self) -> f64 {
        self.removed.as_ref().map_or(0., BodyState::energy) / self.area()
    }
    fn log(&self, label: &str, out: &mut impl Write) -> Result<()> {
        let sheet = &self.sheet;
        let b = sheet.body(self.site);
        // A departed body's counters freeze at its exit. No residual
        // temperature or capacity is reported there.
        let tally = b.or(self.removed).ok_or("missing body budget")?;
        let h = sheet.balance();
        let p = patch(sheet, self.site, self.t);
        let area = self.area();
        let law = self.t.feedback;
        let mu = 1. + law.modulus_slope * p.rise;
        let eta = 0.10 * (law.viscosity_slope * p.rise).exp();
        let time = sheet.tick() as f64 * self.t.dt;
        let error = h.accounted_energy() / area + self.extracted() - self.input;
        write!(out, "{label},{time},{}", usize::from(b.is_some()))?;
        for value in [
            b.map_or(0., |v| v.thermal.temperature_rise()),
            tally.absorbed / area,
            tally.supplied / area,
            tally.released / area,
            h.body_thermal / area,
            p.rise,
            p.ring,
            p.area,
            mu,
            eta,
            p.disorder,
            (h.thermal - h.body_thermal) / area,
            (h.kinetic + h.strain) / area,
            h.optical / area,
            h.exchange.net() / area,
            self.input,
            self.extracted(),
            error,
            h.thermoelastic / area,
            h.phase_entropy / area,
            self.removed.map_or(0., |v| v.thermal.energy) / area,
            self.removed.map_or(0., |v| v.kinetic) / area,
            self.removed.map_or(0., |v| v.optical) / area,
        ] {
            write!(out, ",{value}")?;
        }
        writeln!(out)?;
        Ok(())
    }

    fn write(&mut self, trial: &Trial, out: &mut impl Write) -> Result<()> {
        let t = self.t;
        let s = t.scale as f64;
        let area = self.area();
        let site = self.site;
        for k in 0..t.ticks(32.)? {
            if k % t.ticks(8.)? == 0 && k < t.ticks(24.)? {
                if trial.drive != Drive::Dark {
                    self.sheet.kick_with_work(0, t.work * area, |p| {
                        if trial.drive == Drive::Local {
                            hat(t, site, p)
                        } else {
                            let y = (p[1] as f64 / s - 7.) / 1.9;
                            beam(p[0] as f64 / s, 0., None) * (-0.5 * y * y).exp()
                        }
                    })?;
                    self.input += t.work;
                }
                self.sheet.heat_body(site, trial.exp.heat * area)?;
                self.input += trial.exp.heat;
            }
            if trial.trace && k % t.ticks(0.8)? == 0 {
                self.log("write", out)?;
            }
            self.sheet.advance()?;
        }
        if trial.trace {
            self.log("write", out)?;
        }
        Ok(())
    }

    fn probe(&mut self, label: &str, out: &mut impl Write) -> Result<()> {
        let t = self.t;
        let scale = t.scale;
        let s = scale as f64;
        let dt = t.dt * s;
        let work = PROBE_WORK * self.area();
        let p = patch(&self.sheet, self.site, t);
        let temp = self
            .sheet
            .body(self.site)
            .map_or(0., |b| b.thermal.temperature_rise());
        let idle = self.sheet.tick() as f64 * t.dt - 32.;
        let broad = |[x, y]: [usize; 2]| beam(x as f64 / s, y as f64 / s, None);
        let mut grid = FrozenOptics::<1>::launch(
            &self.sheet,
            |_, pos| pos,
            |_, material, j| material.density() / j,
            work,
            |ij, _| [broad(ij)],
        )?;
        // Mode 1 has never been used. Only the ordinary live probe
        // contributes stress and heat, including losses in the body.
        self.sheet.kick_with_work(1, work, broad)?;
        self.input += PROBE_WORK;
        let (mut local, mut central, mut side, mut peak, mut at, mut dose) =
            (0., 0., 0., 0., 0., 0.);
        let (mut net, mut cold) = ([0.; 2], 0.);
        let end = t.ticks(32.)?;
        for k in 0..=end {
            if k > 0 {
                self.sheet.advance()?;
                grid.advance()?;
                if let Some(b) = self.sheet.body(self.site) {
                    local += b.last_absorbed[1] / work;
                }
            }
            let wt = if k == 0 || k == end { 0.5 } else { 1. };
            let ratio = wt * dt / work;
            let level = self
                .sheet
                .at([16. * s, 7. * s])
                .ok_or("outside sample")?
                .light_rate[1]
                .abs()
                / GAIN;
            dose += wt * t.dt * level * level;
            if level > peak {
                peak = level;
                at = k as f64 * t.dt;
            }
            for y in 0..=14 * scale {
                let distance = y.abs_diff(7 * scale);
                let mask = if distance < 2 * scale {
                    1.
                } else if distance == 2 * scale {
                    0.5
                } else {
                    0.
                };
                for x in EDGE * scale..=24 * scale {
                    let q = ratio * self.sheet.absorption_power(x, y).ok_or("missing target")?[1];
                    central += mask * q;
                    side += (1. - mask) * q;
                    cold += ratio * grid.absorption_power(x, y).ok_or("missing reference")?[0];
                }
            }
            // Net signed power, including both diagonals. Count backflow.
            let mut add = |x: usize, w: f64| {
                for (total, cut) in net.iter_mut().zip([14, 19]) {
                    if x + 1 == cut * scale {
                        *total += ratio * w;
                    }
                }
            };
            for f in grid.flux_elements() {
                add(f.cell[0], f.horizontal[0]);
            }
            for f in grid.bond_fluxes() {
                add(f.from[0], f.power[0]);
            }
        }
        let error =
            self.sheet.balance().accounted_energy() / self.area() + self.extracted() - self.input;
        write!(out, "{label}")?;
        for value in [
            idle,
            temp,
            p.rise,
            p.ring,
            p.area,
            p.disorder,
            self.extracted(),
            local,
            central + side,
            central,
            side,
            peak,
            at,
            dose,
            net[0],
            net[1],
            cold,
            self.input,
            error,
        ] {
            write!(out, ",{value}")?;
        }
        writeln!(out)?;
        Ok(())
    }
}

fn run(trial: Trial, out: &mut impl Write) -> Result<()> {
    let t = trial.exp.setup();
    let site = [10 * t.scale, 7 * t.scale];
    let mut h = History {
        sheet: trial.exp.sheet(&[site])?,
        site,
        t,
        input: 0.,
        removed: None,
    };
    writeln!(out, "{}", if trial.trace { TRACE } else { PROBE })?;
    h.write(&trial, out)?;
    for label in ["halt", "gone"] {
        let mut branch = History {
            sheet: h.sheet.clone(),
            ..h
        };
        if label == "gone" {
            branch.removed = Some(branch.sheet.remove_body(site)?);
        }
        for k in 0..=trial.idle {
            if k > 0 {
                branch.sheet.advance()?;
            }
            if trial.trace && (k % t.ticks(0.8)? == 0 || k == trial.idle) {
                branch.log(label, out)?;
            }
        }
        if !trial.trace {
            branch.probe(label, out)?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().any(|arg| arg == "--help") {
        println!("{HELP} {}", body::OPTIONS);
        return Ok(());
    }
    let trial = Trial::parse(std::env::args().skip(1))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    run(trial, &mut out)?;
    Ok(out.flush()?)
}
