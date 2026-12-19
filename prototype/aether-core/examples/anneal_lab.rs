//! Rewriting a material history without a route table. All experiments
//! use synthetic pulses. See ../docs/notes/ANNEALING.md for units and controls.
#[path = "thermal/anneal.rs"]
mod anneal;
#[path = "thermal/medium.rs"]
mod medium;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;
#[path = "thermal/readout.rs"]
mod readout;

use aether_optics::{ElasticSheet, FrozenOptics, LightDrag, LightProbes};
use anneal::{heating, Protocol, Step};
use medium::{EDGE, PROBE_WORK};
use plastic::{beam, Result, Setup};
use std::io::{self, Write};

const STATE: &str = "time,shots_a,shots_b,input_work,input_heat,optical,temperature,wind,strain,hardening,bond_energy,\
shear,rest,elastic,area,compact,rest_a,rest_b,compact_a,compact_b,unbound,orientation,empty,ever_empty,repaired90,\
free_a,free_b,free_entry,free_exit,peak_free,peak_order,min_j,flow_work,compact_work,recovery_work,exchange_work,\
bath,balance_error,px,py,angular,entropy";
const MAP: &str =
    "time,x,y,triangle,shear,rest,area_ratio,rest_area_ratio,gxx,gxy,gyy,rise,plus,minus,free";
const INPUTS: [&str; 3] = ["broad", "a", "b"];
const SPECIMENS: [&str; 8] = [
    "cold", "shape", "links", "entry", "interior", "exit", "no_entry", "virgin",
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Output {
    Live,
    State,
    Cold,
    Controls,
    Map,
    Flux,
}

#[derive(Default)]
struct Ledger {
    shots: [usize; 2],
    heat: f64,
    // A diagnostic only. The sheet never receives this record.
    emptied: Vec<[bool; 2]>,
}

fn evolve<const N: usize>(
    protocol: &Protocol,
    independent: bool,
    mut inspect: impl FnMut(&ElasticSheet<N>, &Ledger) -> Result<()>,
) -> Result<()> {
    if independent && protocol.count > N {
        return Err("too many independent inputs".into());
    }
    let t = protocol.setup;
    let mut sheet = protocol.medium::<N>()?;
    let mut ledger = Ledger {
        emptied: vec![[false; 2]; sheet.bond_cells().len()],
        ..Default::default()
    };
    for &step in &protocol.steps {
        match step {
            Step::Flash(i) => {
                let mode = if independent {
                    ledger.shots.iter().sum()
                } else {
                    i
                };
                sheet.kick_with_work(mode, t.work * (t.scale * t.scale) as f64, |p| {
                    t.profile(i, p)
                })?;
                ledger.shots[i] += 1;
            }
            Step::Heat(rise, side) => {
                ledger.heat +=
                    sheet.deposit_heat(|[_, y], node| node.capacity * heating(t, rise, side, y))?;
            }
            Step::Wait(ticks) => {
                for _ in 0..ticks {
                    sheet.advance()?;
                    for (lost, cell) in ledger.emptied.iter_mut().zip(sheet.bond_cells()) {
                        for (flag, w) in lost.iter_mut().zip(cell.bound) {
                            *flag |= w == 0.;
                        }
                    }
                }
            }
            Step::Read => inspect(&sheet, &ledger)?,
        }
    }
    Ok(())
}

fn zone([x, y]: [usize; 2], scale: usize) -> usize {
    if x < 6 * scale {
        2
    } else if x >= EDGE * scale {
        3
    } else {
        usize::from(y >= 7 * scale)
    }
}

// Count the same material triangles each time, even if they change area.
fn state<const N: usize>(t: Setup, s: &ElasticSheet<N>, log: &Ledger) -> String {
    let scale = t.scale as f64;
    let units = scale * scale;
    let b = s.balance();
    let mut peaks = [0_f64; 2];
    let mut count = [0.; 4];
    let mut sums = [0.; 5];
    let mut local = [[0.; 4]; 2];
    let mut free = [0.; 4];
    let mut order = 0.;
    let mut empty = 0.;
    let n = s.deformation_elements().len() as f64;
    for e in s.deformation_elements() {
        let p = 1. - e.rest_area_ratio;
        let i = zone(e.cell, t.scale);
        count[i] += 1.;
        local[0][i] += e.rest_shear.powi(2);
        local[1][i] += p * p;
        for (sum, x) in
            sums.iter_mut()
                .zip([e.shear, e.rest_shear, e.elastic_shear, 1. - e.area_ratio, p])
        {
            *sum += x * x;
        }
    }
    let (mut ever_empty, mut repaired) = (0., 0.);
    for (lost, cell) in log.emptied.iter().zip(s.bond_cells()) {
        for (&flag, m) in lost.iter().zip(cell.bound) {
            if flag {
                ever_empty += 1.;
                if m >= 0.45 {
                    repaired += 1.;
                }
            }
        }
        let v = cell.unbound();
        let d = cell.bound[0] - cell.bound[1];
        free[zone(cell.cell, t.scale)] += 2. * v;
        order += 2. * d * d;
        empty += cell.bound.into_iter().filter(|&w| w == 0.).count() as f64;
        peaks[0] = peaks[0].max(v);
        peaks[1] = peaks[1].max(d.abs());
    }
    let unbound = free.iter().sum::<f64>() / n;
    for (i, m) in count.into_iter().enumerate() {
        for field in &mut local {
            field[i] = (field[i] / m).sqrt();
        }
        free[i] /= m;
    }
    let [w, h] = s.dimensions();
    let mut rise = 0_f64;
    for y in 0..h {
        for x in 0..w {
            rise = rise.max(s.thermal_node(x, y).unwrap().temperature_rise().abs());
        }
    }
    let [shear, rest, elastic, area, p] = sums.map(|x| (x / n).sqrt());
    let [a, c] = log.shots;
    let work = (a + c) as f64 * t.work;
    let heat = log.heat / units;
    let values = [
        s.tick() as f64 * t.dt,
        a as f64,
        c as f64,
        work,
        heat,
        b.optical / units,
        rise,
        (2. * b.kinetic / b.mass).sqrt(),
        b.strain / units,
        b.hardening / units,
        b.bond_storage / units,
        shear,
        rest,
        elastic,
        area,
        p,
        local[0][0],
        local[0][1],
        local[1][0],
        local[1][1],
        unbound,
        (order / n).sqrt(),
        empty / n,
        ever_empty / n,
        repaired / n,
        free[0],
        free[1],
        free[2],
        free[3],
        peaks[0],
        peaks[1],
        b.min_area_ratio,
        b.generated.plastic_shear / units,
        b.generated.compaction / units,
        b.generated.decompaction / units,
        b.generated.rearrangement / units,
        b.exchange.net() / units,
        b.accounted_energy() / units - work - heat,
        b.momentum[0] / units,
        b.momentum[1] / units,
        b.angular_momentum / (scale * units),
        b.total_entropy_change() / units,
    ];
    values
        .iter()
        .map(f64::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn map<const N: usize>(t: Setup, s: &ElasticSheet<N>, out: &mut impl Write) -> Result<()> {
    let links: Vec<_> = s.bond_cells().collect();
    for (i, (e, f)) in s.deformation_elements().zip(s.flow_elements()).enumerate() {
        let [x, y] = e.cell;
        let [[xx, xy], [_, yy]] = e.rest_metric;
        let (plus, minus, free) = links
            .get(i / 2)
            .map_or((0., 0., 0.), |m| (m.bound[0], m.bound[1], m.unbound()));
        writeln!(
            out,
            "{},{x},{y},{},{},{},{},{},{xx},{xy},{yy},{},{plus},{minus},{free}",
            s.tick() as f64 * t.dt,
            i % 2,
            e.shear,
            e.rest_shear,
            e.area_ratio,
            e.rest_area_ratio,
            f.temperature_rise
        )?;
    }
    Ok(())
}

fn profiles([x, y]: [usize; 2], scale: f64) -> [f64; 3] {
    [None, Some(0), Some(1)].map(|side| beam(x as f64 / scale, y as f64 / scale, side))
}

// All masks are applied only to extra, immobile specimens. The original
// thermal and structural dynamics continue unmodified between readings.
fn specimen<const N: usize>(t: Setup, s: &ElasticSheet<N>, name: &str) -> Result<FrozenOptics<3>> {
    let scale = t.scale as f64;
    let measured = matches!(name, "cold" | "shape");
    Ok(FrozenOptics::launch_with_bonds(
        s,
        |[x, y], lab| if measured { lab } else { [x as f64, y as f64] },
        |_, m, j| {
            if measured {
                m.density() / j
            } else {
                m.density()
            }
        },
        |cell| {
            let region = zone(cell.cell, t.scale);
            if match name {
                "cold" | "links" => true,
                "entry" => region == 2,
                "interior" => region < 2,
                "exit" => region == 3,
                "no_entry" => region != 2,
                _ => false,
            } {
                cell.bound
            } else {
                [0.5; 2]
            }
        },
        PROBE_WORK * scale * scale,
        |p, _| profiles(p, scale),
    )?)
}

fn probe<const N: usize>(
    p: &Protocol,
    s: &ElasticSheet<N>,
    line: &str,
    mode: Output,
    out: &mut impl Write,
) -> Result<()> {
    let t = p.setup;
    let scale = t.scale as f64;
    let mut rows = |name: &str, readings: [readout::Reading; 3]| -> Result<()> {
        for (r, input) in readings.into_iter().zip(INPUTS) {
            write!(out, "{line},{name},{input}")?;
            r.row(out)?;
        }
        Ok(())
    };
    if matches!(mode, Output::Live | Output::Controls) {
        let probes = LightProbes::launch_profiles(
            s,
            [LightDrag::FULL; 3],
            PROBE_WORK * scale * scale,
            |node| profiles(node, scale),
        )?;
        rows(
            "live",
            readout::measure(t, &mut (s.clone(), probes), p.join)?,
        )?;
    }
    if mode == Output::Controls || mode == Output::Cold {
        for name in SPECIMENS {
            rows(
                name,
                readout::measure(t, &mut specimen(t, s, name)?, p.join)?,
            )?;
            if mode == Output::Cold {
                break;
            }
        }
    }
    Ok(())
}

// Signed energy entering the half-space to the right of each cut.
// Bin a diagonal at its midpoint. A contribution exactly on the
// centreline is split equally when computing the two half totals.
fn flux<const N: usize>(t: Setup, s: &ElasticSheet<N>, out: &mut impl Write) -> Result<()> {
    let scale = t.scale;
    let end = t.ticks(readout::READ_TIME)?;
    let area = PROBE_WORK * (scale * scale) as f64;
    let width = 24 * scale;
    let height = 28 * scale + 1;
    for name in ["cold", "shape", "links", "interior", "virgin"] {
        let mut copy = specimen(t, s, name)?;
        let mut energy = vec![[0.; 3]; width * height];
        for k in 0..=end {
            if k > 0 {
                copy.advance()?;
            }
            let weight = s.time_step() / area * if k == 0 || k == end { 0.5 } else { 1. };
            let mut add = |x, y, values: [f64; 3]| {
                let slot: &mut [f64; 3] = &mut energy[x * height + y];
                for (v, f) in slot.iter_mut().zip(values) {
                    *v += weight * f;
                }
            };
            for r in copy.flux_elements() {
                add(r.cell[0], 2 * r.corner[1], r.horizontal);
            }
            for r in copy.bond_fluxes() {
                add(r.from[0], r.from[1] + r.to[1], r.power);
            }
        }
        for (i, v) in energy.into_iter().enumerate() {
            if !(i / height + 1).is_multiple_of(scale) {
                continue;
            }
            let x = (i / height + 1) / scale;
            let y = (i % height) as f64 / (2 * scale) as f64;
            writeln!(
                out,
                "{},{name},{x},{y},{},{},{}",
                s.tick() as f64 * t.dt,
                v[0],
                v[1],
                v[2]
            )?;
        }
    }
    Ok(())
}

fn run<const N: usize>(
    p: &Protocol,
    independent: bool,
    mode: Output,
    out: &mut impl Write,
) -> Result<()> {
    match mode {
        Output::State => writeln!(out, "{STATE}")?,
        Output::Map => writeln!(out, "{MAP}")?,
        Output::Flux => writeln!(out, "time,background,cut,y,broad,a,b")?,
        _ => writeln!(out, "{STATE},{}", readout::PROBES)?,
    }
    evolve::<N>(p, independent, |s, log| match mode {
        Output::Map => map(p.setup, s, out),
        Output::Flux => flux(p.setup, s, out),
        Output::State => Ok(writeln!(out, "{}", state(p.setup, s, log))?),
        _ => probe(p, s, &state(p.setup, s, log), mode, out),
    })
}

fn main() -> Result<()> {
    let mut args = Vec::new();
    let mut selection = None;
    let mut independent = false;
    for flag in std::env::args().skip(1) {
        let output = match flag.as_str() {
            "--state" => Output::State,
            "--cold" => Output::Cold,
            "--controls" => Output::Controls,
            "--map" => Output::Map,
            "--flux" => Output::Flux,
            "--independent" => {
                independent = true;
                continue;
            }
            "--help" => {
                println!("anneal_lab {} [--independent] [--state | --cold | --controls | --map | --flux]",anneal::HELP);
                println!("Each --a N or --b N takes N full periods. --read snapshots the current time. The final state is always sampled.");
                return Ok(());
            }
            _ => {
                args.push(flag);
                continue;
            }
        };
        if selection.replace(output).is_some() {
            return Err("choose one observation mode".into());
        }
    }
    let p = Protocol::parse(args.into_iter())?;
    let mode = selection.unwrap_or(Output::Live);
    let mut out = io::BufWriter::new(io::stdout().lock());
    if independent {
        run::<12>(&p, true, mode, &mut out)?;
    } else {
        run::<2>(&p, false, mode, &mut out)?;
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<Protocol> {
        Protocol::parse(s.split_whitespace().map(str::to_string))
    }

    #[test]
    fn train_length_includes_one_period_after_the_last_pulse() -> Result<()> {
        let p = parse("--a 2 --read --b 1 --idle 4 --every 8")?;
        assert_eq!(
            p.steps,
            vec![
                Step::Flash(0),
                Step::Wait(100),
                Step::Read,
                Step::Flash(0),
                Step::Wait(100),
                Step::Read,
                Step::Flash(1),
                Step::Wait(100),
                Step::Read,
                Step::Wait(50),
                Step::Read,
            ]
        );
        for invalid in [
            "--idle 0.01",
            "--a 0",
            "--b 513",
            "--every 0",
            "--repair 4 --locked",
            "--no-bonds --optical 0.7",
            "--heat -1",
            "--idle 7200 --a 1",
            "--activation NaN",
            "--no-anneal --shear-memory 1",
            "--no-compression --area-memory 1",
            "--join 33",
        ] {
            assert!(parse(invalid).is_err(), "{invalid}");
        }
        Ok(())
    }

    #[test]
    fn observing_and_tracking_links_cannot_rewrite_a_history() -> Result<()> {
        let run = |args: &str| -> Result<String> {
            let p = parse(args)?;
            let mut last = String::new();
            evolve::<2>(&p, false, |s, l| {
                last = state(p.setup, s, l);
                Ok(())
            })?;
            assert_eq!(last.split(',').count(), STATE.split(',').count());
            Ok(last)
        };
        let steps = "--a 1 --b 1 --period 0.4 --heat-a 0.1 --idle 0.24";
        assert_eq!(run(steps)?, run(&format!("{steps} --every 0.08"))?);
        let protocol = parse("--a 2 --b 1 --period 0.4")?;
        assert!(evolve::<2>(&protocol, true, |_, _| Ok(())).is_err());
        Ok(())
    }

    #[test]
    fn counterfactuals_coincide_before_the_first_pulse() -> Result<()> {
        let t = parse("")?;
        let sheet = t.medium::<2>()?;
        let mut compare = None;
        for name in SPECIMENS {
            let mut f = specimen(t.setup, &sheet, name)?;
            f.advance()?;
            let point = f.at([2., 2.]).unwrap();
            if let Some(initial) = compare {
                assert_eq!(point, initial);
            }
            compare = Some(point);
        }
        Ok(())
    }
}
