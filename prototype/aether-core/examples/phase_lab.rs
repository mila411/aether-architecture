//! Sweep a single sheet in both directions. Only the source touches
//! the trajectory. Probe and connectivity measurements are read-only.
#[allow(dead_code)]
#[path = "thermal/anneal.rs"]
mod anneal;
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/phase.rs"]
mod phase;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;
#[path = "thermal/readout.rs"]
mod readout;
#[allow(dead_code)]
#[path = "thermal/records.rs"]
mod records;

use aether_optics::{ElasticSheet, FrozenOptics, LightDrag, LightProbes};
use medium::{CAPACITY, EDGE, PROBE_WORK};
use phase::Specimen;
use plastic::{beam, Result};
use readout::Pulses;
use std::io::{self, Write};

type Sheet = ElasticSheet<1>;
const HELP: &str = "phase_lab [--temperature | --side a|b] [--cycles 1..4] [--cool] \
[--read live|frozen|restore|compare|map|state|trace] [--at 0..6] [--mix B/A | --no-phase] \
[--no-interface] [--work W] [--locked] [--elastic] [--passive] [--refine] [--grid]";
const HEADER:&str="leg,level,time,shots,power,target,mean_t,peak_t,mean_p,span_a,span_b,ordered_a,ordered_b,free_a,free_b,phase_free,phase_entropy,phase_heat,latent,input_work,input_heat,energy_error";
const CUTS: &str = "net7,net11,net15,net19,net19_a,net19_b";
const PERIOD: f64 = 24.;

struct Trial {
    spec: Specimen,
    thermal: bool,
    side: usize,
    cycles: usize,
    cool: bool,
    read: String,
    at: Option<usize>,
}

impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut settings = Vec::new();
        let (mut thermal, mut cool) = (false, false);
        let (mut side, mut read, mut at) = (None, None, None);
        let mut cycles = 1;
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--temperature" => thermal = true,
                "--cool" => cool = true,
                "--cycles" => cycles = args.next().ok_or(HELP)?.parse()?,
                "--read" => read = Some(args.next().ok_or(HELP)?),
                "--at" => at = Some(args.next().ok_or(HELP)?.parse::<usize>()?),
                "--side" => {
                    side = Some(match args.next().as_deref() {
                        Some("a") => 0,
                        Some("b") => 1,
                        _ => return Err(HELP.into()),
                    })
                }
                "--mix" | "--work" => {
                    settings.push(flag);
                    settings.push(args.next().ok_or(HELP)?);
                }
                "--no-phase" | "--no-interface" | "--locked" | "--passive" | "--elastic"
                | "--refine" | "--grid" => settings.push(flag),
                _ => return Err(HELP.into()),
            }
        }
        let read = read.unwrap_or_else(|| if thermal { "frozen" } else { "live" }.into());
        if !(1..=4).contains(&cycles)
            || at.is_some_and(|k| k > 6)
            || !matches!(
                read.as_str(),
                "live" | "frozen" | "restore" | "compare" | "map" | "state" | "trace"
            )
            || (thermal
                && (cool
                    || side.is_some()
                    || read == "live"
                    || settings.iter().any(|s| s == "--work")))
        {
            return Err(HELP.into());
        }
        let mut spec = Specimen::parse(settings.into_iter())?;
        if thermal {
            // Isolate the phase response with the same pulsed heater as
            // phase_cell. Read the junctions on stationary copies only.
            let t = &mut spec.protocol.setup;
            t.feedback = Default::default();
            t.surface = 2. * CAPACITY * std::f64::consts::LN_2 / t.dt;
        }
        Ok(Self {
            spec,
            thermal,
            side: side.unwrap_or(0),
            cycles,
            cool,
            read,
            at,
        })
    }
}

#[derive(Default)]
struct Ledger {
    shots: usize,
    work: f64,
    heat: f64,
}

fn evolve(
    t: &Trial,
    mut observe: impl FnMut(&Sheet, &Ledger, &str, usize) -> Result<()>,
) -> Result<()> {
    let mut s = t.spec.sheet::<1>()?;
    let setup = t.spec.protocol.setup;
    let scale = setup.scale as f64;
    let mut log = Ledger::default();
    let interval = setup.ticks(PERIOD)?;
    let stride = setup.ticks(0.8)?;
    let steps = (0..=6)
        .map(|k| ("up", k, t.cycles))
        .chain((0..6).rev().map(|k| ("down", k, t.cycles)))
        .chain(
            [1, 2, 4, 8]
                .into_iter()
                .filter(|_| t.cool)
                .map(|n| ("rest", 0, n)),
        );
    for (leg, k, repeats) in steps {
        let selected = t.at.is_none_or(|level| level == k);
        for _ in 0..repeats {
            for j in 0..interval {
                if t.thermal {
                    let rise = 0.02 * (k + 1) as f64;
                    log.heat += s
                        .deposit_heat(|_, n| (2. * rise * n.capacity - n.energy).max(0.))?
                        / (scale * scale);
                } else if k > 0 && j.is_multiple_of(interval / k) {
                    // All levels divide the same interval exactly. Each
                    // new pulse adds the same work to the surviving wave.
                    s.kick_with_work(0, setup.work * scale * scale, |p| setup.profile(t.side, p))?;
                    log.work += setup.work;
                    log.shots += 1;
                }
                s.advance()?;
                if selected && t.read == "trace" && (j + 1).is_multiple_of(stride) {
                    observe(&s, &log, leg, k)?;
                }
            }
        }
        if selected && t.read != "trace" {
            observe(&s, &log, leg, k)?;
        }
    }
    Ok(())
}

// Percolation is measured only after propagation. A disordered strip
// and a connected set of intact links are distinct measurements.
fn span(s: usize, field: &[f64], side: usize) -> f64 {
    let mut strip = Vec::new();
    for y in (2 + 6 * side) * s..(6 + 6 * side) * s {
        let start = 24 * s * y;
        strip.extend_from_slice(&field[start + 6 * s..start + EDGE * s]);
    }
    records::span((EDGE - 6) * s, &strip).0
}

fn state(t: &Trial, s: &Sheet, log: &Ledger, leg: &str, k: usize) -> String {
    let setup = t.spec.protocol.setup;
    let n = setup.scale;
    let area = (n * n) as f64;
    let b = s.balance();
    let cells: Vec<_> = s.bond_cells().map(|c| c.unbound()).collect();
    let mut p = vec![0.; cells.len()];
    for (value, site) in p.iter_mut().zip(s.phase_cells()) {
        *value = site.disorder;
    }
    let mean = p.iter().sum::<f64>() / p.len() as f64;
    let ordered: Vec<_> = p.iter().map(|v| 1. - v).collect();
    let [w, h] = s.dimensions();
    let mut peak: f64 = 0.;
    let mut total = 0.;
    for y in 0..h {
        for x in 0..w {
            let node = s.thermal_node(x, y).unwrap();
            total += node.capacity;
            peak = peak.max(1. + node.temperature_rise());
        }
    }
    let (power, target) = if t.thermal {
        (0., 1.02 + k as f64 * 0.02)
    } else {
        (k as f64 * setup.work / PERIOD, 0.)
    };
    let mut row = format!(
        "{leg},{k},{},{},{power},{target},{},{peak},{mean}",
        s.tick() as f64 * setup.dt,
        log.shots,
        1. + b.thermal / total
    );
    for v in [
        span(n, &p, 0),
        span(n, &p, 1),
        span(n, &ordered, 0),
        span(n, &ordered, 1),
        span(n, &cells, 0),
        span(n, &cells, 1),
        b.phase_storage / area,
        b.phase_entropy / area,
        b.generated.phase / area,
        b.generated.latent / area,
        log.work,
        log.heat,
        b.accounted_energy() / area - log.work - log.heat,
    ] {
        row.push_str(&format!(",{v}"));
    }
    row
}

// Work across four material cuts. Integrate the signed flux, including
// diagonal springs, on the very same ticks as the absorber readings.
struct Meter {
    grid: FrozenOptics<3>,
    scale: usize,
    dt_over_work: f64,
    previous: [[f64; 6]; 3],
    net: [[f64; 6]; 3],
}

impl Meter {
    fn sample(&self) -> [[f64; 6]; 3] {
        let mut power = [[0.; 6]; 3];
        let n = self.scale;
        let mut add = |x: usize, twice_y: usize, v: [f64; 3]| {
            if !(x + 1).is_multiple_of(n) {
                return;
            }
            let cut = match (x + 1) / n {
                7 => 0,
                11 => 1,
                15 => 2,
                19 => 3,
                _ => return,
            };
            for (m, value) in v.into_iter().enumerate() {
                power[m][cut] += value;
                if cut == 3 {
                    for (i, c) in [4, 10].into_iter().enumerate() {
                        let distance = twice_y.abs_diff(2 * c * n);
                        if distance <= 4 * n {
                            power[m][4 + i] += value * if distance == 4 * n { 0.5 } else { 1. };
                        }
                    }
                }
            }
        };
        for f in self.grid.flux_elements() {
            add(f.cell[0], 2 * f.corner[1], f.horizontal);
        }
        for f in self.grid.bond_fluxes() {
            add(f.from[0], f.from[1] + f.to[1], f.power);
        }
        power
    }
}

impl Pulses<3> for Meter {
    fn advance(&mut self) -> Result<()> {
        self.grid.advance()?;
        let now = self.sample();
        for (m, mode) in now.iter().enumerate() {
            for (i, v) in mode.iter().enumerate() {
                self.net[m][i] += 0.5 * self.dt_over_work * (self.previous[m][i] + v);
            }
        }
        self.previous = now;
        Ok(())
    }
    fn rates(&self, point: [f64; 2]) -> Option<[f64; 3]> {
        Some(self.grid.at(point)?.rate)
    }
    fn power(&self, x: usize, y: usize) -> Option<[f64; 3]> {
        self.grid.absorption_power(x, y)
    }
}

fn read(t: &Trial, s: &Sheet, line: &str, out: &mut impl Write) -> Result<()> {
    let setup = t.spec.protocol.setup;
    let n = setup.scale;
    let join = t.spec.protocol.join;
    let work = PROBE_WORK * (n * n) as f64;
    let profiles = |[x, y]: [usize; 2]| {
        [None, Some(0), Some(1)].map(|side| beam(x as f64 / n as f64, y as f64 / n as f64, side))
    };
    let mut write_rows =
        |label: &str, r: [readout::Reading; 3], net: [[f64; 6]; 3]| -> Result<()> {
            for (m, input) in ["broad", "a", "b"].into_iter().enumerate() {
                write!(out, "{line}")?;
                for value in net[m] {
                    write!(out, ",{value}")?;
                }
                write!(out, ",{label},{input}")?;
                r[m].row(out)?;
            }
            Ok(())
        };
    if !t.thermal && matches!(t.read.as_str(), "live" | "compare") {
        let probe = LightProbes::launch_profiles(s, [LightDrag::FULL; 3], work, profiles)?;
        let live = readout::measure(setup, &mut (s.clone(), probe), join)?;
        // The material cuts refer only to stationary specimens.
        write_rows("live", live, [[-1.; 6]; 3])?;
    }
    for label in ["frozen", "restore"] {
        if t.read != label && t.read != "compare" {
            continue;
        }
        let oriented: Vec<_> = s.phase_cells().map(|c| c.oriented).collect();
        let grid = FrozenOptics::launch_with_bonds(
            s,
            |_, p| p,
            |_, m, j| m.density() / j,
            |c| {
                let [x, y] = c.cell;
                if label == "restore" && !oriented.is_empty() && (6 * n..EDGE * n).contains(&x) {
                    oriented[y * 24 * n + x]
                } else {
                    c.bound
                }
            },
            work,
            |p, _| profiles(p),
        )?;
        let mut meter = Meter {
            grid,
            scale: n,
            dt_over_work: s.time_step() / work,
            previous: [[0.; 6]; 3],
            net: [[0.; 6]; 3],
        };
        meter.previous = meter.sample();
        let readings = readout::measure(setup, &mut meter, join)?;
        write_rows(label, readings, meter.net)?;
    }
    Ok(())
}

fn run(t: &Trial, out: &mut impl Write) -> Result<()> {
    match t.read.as_str() {
        "map" => writeln!(out, "leg,level,time,x,y,p,positive,negative,temperature")?,
        "state" | "trace" => writeln!(out, "{HEADER}")?,
        _ => writeln!(out, "{HEADER},{CUTS},{}", readout::PROBES)?,
    }
    evolve(t, |s, log, leg, k| {
        if t.read == "map" {
            let time = s.tick() as f64 * t.spec.protocol.setup.dt;
            let mut sites = s.phase_cells();
            for c in s.bond_cells() {
                let [x, y] = c.cell;
                let p = sites.next().map_or(0., |site| site.disorder);
                let mut inv = 0.;
                for u in [x, x + 1] {
                    for v in [y, y + 1] {
                        inv += 0.25 / (1. + s.thermal_node(u, v).unwrap().temperature_rise());
                    }
                }
                writeln!(
                    out,
                    "{leg},{k},{time},{x},{y},{p},{},{},{}",
                    c.bound[0],
                    c.bound[1],
                    1. / inv
                )?;
            }
            return Ok(());
        }
        let line = state(t, s, log, leg, k);
        if matches!(t.read.as_str(), "state" | "trace") {
            writeln!(out, "{line}")?;
        } else {
            read(t, s, &line, out)?;
        }
        Ok(())
    })
}

fn main() -> Result<()> {
    if std::env::args().any(|v| v == "--help") {
        println!("{HELP}");
        return Ok(());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    run(&Trial::parse(std::env::args().skip(1))?, &mut out)?;
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crack_blocks_connectivity_without_changing_the_bulk_much() {
        let mut field = vec![1.; 24 * 14];
        for y in 2..6 {
            field[24 * y + 10] = 0.;
        }
        assert_eq!(span(1, &field, 0), 0.);
        assert_eq!(span(1, &field, 1), 1.);
        field[24 * 3 + 10] = 0.37;
        assert_eq!(span(1, &field, 0), 0.37);
    }

    #[test]
    fn the_source_schedule_adds_the_specified_number_of_pulses() -> Result<()> {
        for dt in [0.08, 0.04, 0.02, 0.01] {
            let setup = plastic::Setup {
                dt,
                ..Default::default()
            };
            let interval = setup.ticks(PERIOD)?;
            for k in 1..=6 {
                assert_eq!(interval % (interval / k), 0);
                assert_eq!((0..interval).step_by(interval / k).count(), k);
            }
        }
        for bad in [
            "--side c",
            "--temperature --side a",
            "--temperature --work 0.1",
            "--temperature --read live",
            "--cycles 5",
            "--mix NaN",
            "--at 7",
        ] {
            assert!(Trial::parse(bad.split_whitespace().map(str::to_owned)).is_err());
        }
        Ok(())
    }
}
