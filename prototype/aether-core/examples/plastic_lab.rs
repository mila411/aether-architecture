//! Does a stream of light change the path of another pulse even after
//! cooling? Synthetic transverse inputs only. See ../docs/notes/PLASTICITY.md.
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/plastic.rs"]
mod plastic;
#[path = "thermal/readout.rs"]
mod readout;
use readout::{Reading, PROBES, READ_TIME};

use aether_optics::{Dissipation, ElasticSheet, FrozenOptics, LightDrag, LightProbes, Material};
use medium::{EDGE, PROBE_WORK};
use plastic::{beam, Result, Setup, Sheet};
use std::io::{self, Write};

const INPUTS: [&str; 3] = ["broad", "a", "b"];
const STATE: &str = "shots,wait,optical,max_temperature,wind,kinetic,strain,shape,rest,elastic,area,compact,\
peak_rest,peak_compact,changed_share,min_j,shear_work,compact_work,bath,balance_error,px,py,angular,entropy";
#[derive(Clone, Copy, PartialEq)]
enum Output {
    Read,
    Controls,
    Map,
    Exchange,
    Isolate,
    Ablate,
    Flux,
    Widths,
    History,
}

struct Plan {
    setup: Setup,
    waits: Vec<usize>,
    output: Output,
    sample: usize,
}

impl Plan {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut setup = Setup::default();
        let mut waits = Vec::new();
        let mut sample = None;
        let mut output = None;
        while let Some(k) = args.next() {
            let mode = match k.as_str() {
                "--controls" => Output::Controls,
                "--map" => Output::Map,
                "--isolate" => Output::Isolate,
                "--ablate" => Output::Ablate,
                "--flux" => Output::Flux,
                "--widths" => Output::Widths,
                "--exchange" => Output::Exchange,
                "--history" => {
                    sample = Some(args.next().ok_or("missing sample interval")?.parse()?);
                    Output::History
                }
                _ => {
                    setup.option(&k, &mut args, &mut waits)?;
                    continue;
                }
            };
            if output.replace(mode).is_some() {
                return Err("choose only one output mode".into());
            }
        }
        let waits = setup.schedule(waits)?;
        let sample = setup.ticks(sample.unwrap_or(1.6))?;
        if sample == 0 || (output == Some(Output::History) && waits.len() != 1) {
            return Err("history needs a positive interval and a single final wait".into());
        }
        Ok(Self {
            setup,
            waits,
            output: output.unwrap_or(Output::Read),
            sample,
        })
    }
}

// All RMS distortions use equal reference areas, so the denominator
// and the set of material points stay fixed across histories.
fn state(setup: Setup, sheet: &Sheet, shots: usize, wait: f64) -> String {
    let b = sheet.balance();
    let s = setup.scale as f64;
    let units = s * s;
    let mut sum = [0.; 5];
    let (mut peak_rest, mut peak_compact) = (0_f64, 0_f64);
    let mut hot = 0.;
    let elements = sheet.deformation_elements();
    let count = elements.len() as f64;
    for e in elements {
        let compact = 1. - e.rest_area_ratio;
        let fields = [
            e.shear,
            e.rest_shear,
            e.elastic_shear,
            1. - e.area_ratio,
            compact,
        ];
        for (a, v) in sum.iter_mut().zip(fields) {
            *a += v * v;
        }
        peak_rest = peak_rest.max(e.rest_shear);
        peak_compact = peak_compact.max(compact);
        if e.rest_shear > 1e-4 || compact > 1e-4 {
            hot += 1.;
        }
    }
    let mut temperature = 0_f64;
    let [w, h] = sheet.dimensions();
    for y in 0..h {
        for x in 0..w {
            temperature =
                temperature.max(sheet.thermal_node(x, y).unwrap().temperature_rise().abs());
        }
    }
    let [shape, rest, elastic, area, compact] = sum.map(|v| (v / count).sqrt());
    let values = [
        wait,
        b.optical / units,
        temperature,
        (2. * b.kinetic / b.mass).sqrt(),
        b.kinetic / units,
        b.strain / units,
        shape,
        rest,
        elastic,
        area,
        compact,
        peak_rest,
        peak_compact,
        hot / count,
        b.min_area_ratio,
        b.generated.plastic_shear / units,
        b.generated.compaction / units,
        b.exchange.net() / units,
        b.accounted_energy() / units - shots as f64 * setup.work,
        b.momentum[0] / units,
        b.momentum[1] / units,
        b.angular_momentum / (s * units),
        b.total_entropy_change() / units,
    ];
    let mut line = shots.to_string();
    for value in values {
        use std::fmt::Write;
        write!(line, ",{value}").unwrap();
    }
    line
}

fn history(plan: &Plan, out: &mut impl Write) -> Result<()> {
    let t = plan.setup;
    let mut sheet = t.sheet()?;
    let period = t.ticks(t.period)?;
    let last = t.shots.saturating_sub(1) * period;
    let end = last + plan.waits[0];
    let mut shots = 0;
    writeln!(out, "{STATE}")?;
    for k in 0..=end {
        if k > 0 {
            sheet.advance()?;
        }
        let write = k.is_multiple_of(period) && shots < t.shots;
        if write {
            t.write(&mut sheet, shots)?;
            shots += 1;
        }
        if write || k.is_multiple_of(plan.sample) || k == end {
            let wait = (k as f64 - last as f64) * t.dt;
            writeln!(out, "{}", state(t, &sheet, shots, wait))?;
        }
    }
    Ok(())
}

fn map(sheet: &Sheet, t: Setup, wait: f64, out: &mut impl Write) -> Result<()> {
    let s = t.scale as f64;
    for (index, (e, v)) in sheet
        .deformation_elements()
        .zip(sheet.flow_elements())
        .enumerate()
    {
        let [x, y] = e.cell;
        let [[xx, xy], [_, yy]] = e.rest_metric;
        writeln!(
            out,
            "{wait},{x},{y},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            index % 2,
            v.center[0] / s,
            v.center[1] / s,
            e.shear,
            e.rest_shear,
            e.elastic_shear,
            e.area_ratio,
            e.rest_area_ratio,
            xx,
            xy,
            yy,
            v.temperature_rise,
            v.velocity[0],
            v.velocity[1]
        )?;
    }
    Ok(())
}

// Simultaneous weak fields do not heat, reshape or write the background.
// Receivers at fixed laboratory points measure exposure. The actual
// absorption strip follows the material and is partitioned separately.
fn read(t: Setup, sheet: Sheet, lab: bool) -> Result<[Reading; 3]> {
    let s = t.scale as f64;
    let work = PROBE_WORK * s * s;
    let light = LightProbes::launch_profiles(&sheet, [LightDrag::FULL; 3], work, |[i, j]| {
        let [x, y] = if lab {
            sheet.node_position(i, j).unwrap()
        } else {
            [i as f64, j as f64]
        };
        [None, Some(0), Some(1)].map(|side| beam(x / s, y / s, side))
    })?;
    readout::measure(t, &mut (sheet, light), 0)
}

// Counterfactual, not a step of the model. Pull current mass per unit
// area back to square labels on an initially regular, cold, motionless
// grid. Keep the original absorption strip and optical friction. No
// memory, material velocity, temperature change or deformed elements.
fn replay(t: Setup, original: &Sheet, region: &str) -> Result<Sheet> {
    let s = t.scale as f64;
    let [w, h] = original.dimensions();
    let mut cells = original.deformation_elements();
    let mut map = Vec::with_capacity((w - 1) * (h - 1));
    for _ in 0..(w - 1) * (h - 1) {
        let first = cells.next().unwrap();
        let second = cells.next().unwrap();
        let x = first.cell[0] / t.scale;
        let active = match region {
            "flat" => false,
            "density" => true,
            "entry" => x < 6,
            "middle" => (6..EDGE).contains(&x),
            "exit" => x >= EDGE,
            _ => return Err("unknown replay region".into()),
        };
        let rho = if active {
            2. / (first.area_ratio + second.area_ratio)
        } else {
            1.
        };
        map.push(Material::new(rho, 1.)?);
    }
    let mut sheet =
        ElasticSheet::from_fn(w, h, t.lambda_ratio, t.dt * s, |x, y| map[y * (w - 1) + x])?
            .with_dissipation_fn(|x, _| Dissipation {
                absorption_rate: 0.6 * (x / t.scale + 1).saturating_sub(EDGE) as f64 / s,
                optical_viscosity: 0.10 * s,
                optical_relaxation_time: t.relaxation * s,
                ..Default::default()
            })?;
    if let Some(time) = t.transverse {
        sheet = sheet.with_transverse_flow(time * s)?;
    }
    Ok(sheet.with_two_stage_integrator()?)
}

// Freeze the measured geometry, or only selected parts of it. In
// all shape-only controls mass follows the NEW area to keep ρ constant.
// The tapered masks form complementary pairs, with no cut in position.
const SPECIMENS: [&str; 13] = [
    "regular",
    "cold",
    "mass",
    "shape",
    "entrance",
    "beyond",
    "rim",
    "inside",
    "middle",
    "mass_entry",
    "mass_middle",
    "mass_exit",
    "path",
];
// A complementary question. Restore one region in a deformed
// specimen and leave the rest of the measured history intact.
const ABLATIONS: [&str; 8] = [
    "cold",
    "entry_full",
    "no_entry",
    "no_path",
    "no_middle_mass",
    "no_entry_shape",
    "no_entry_mass",
    "no_rim_shape",
];
const CONTROL_INPUTS: [&str; 4] = ["broad", "fixed", "fixed_a", "fixed_b"];

fn specimen(t: Setup, sheet: &Sheet, name: &str) -> Result<FrozenOptics<4>> {
    let s = t.scale as f64;
    Ok(FrozenOptics::launch(
        sheet,
        |[i, j], [x, y]| {
            let (a, b) = (i as f64 / s, j as f64 / s);
            let interior = (a.min(24. - a).min(b.min(14. - b)) / 3.).clamp(0., 1.);
            let entry = ((8. - a) / 3.).clamp(0., 1.);
            let center = (1. - entry) * ((19. - a) / 3.).clamp(0., 1.) * interior;
            let weight = match name {
                "regular" | "mass" | "mass_entry" | "mass_middle" | "mass_exit" => 0.,
                "entrance" | "entry_full" => entry,
                "beyond" | "no_entry" | "no_entry_shape" => 1. - entry,
                "rim" => 1. - interior,
                "inside" | "no_rim_shape" => interior,
                "middle" | "path" => center,
                "no_path" => 1. - center,
                "shape" | "cold" | "no_middle_mass" | "no_entry_mass" => 1.,
                _ => unreachable!(),
            };
            [
                i as f64 + weight * (x - i as f64),
                j as f64 + weight * (y - j as f64),
            ]
        },
        |[x, _], material, j| {
            let x = x / t.scale;
            if matches!(name, "cold" | "mass" | "no_rim_shape" | "no_entry_shape")
                || (matches!(name, "mass_entry" | "entry_full") && x < 6)
                || (matches!(name, "no_entry" | "no_entry_mass") && x >= 6)
                || (matches!(name, "no_path" | "no_middle_mass") && !(6..EDGE).contains(&x))
                || (matches!(name, "mass_middle" | "path") && (6..EDGE).contains(&x))
                || (name == "mass_exit" && x >= EDGE)
            {
                material.density() / j
            } else {
                material.density()
            }
        },
        PROBE_WORK * s * s,
        |[i, j], [x, y]| {
            [
                beam(i as f64 / s, j as f64 / s, None),
                beam(x / s, y / s, None),
                beam(x / s, y / s, Some(0)),
                beam(x / s, y / s, Some(1)),
            ]
        },
    )?)
}

fn isolate(
    t: Setup,
    sheet: &Sheet,
    prefix: &str,
    out: &mut impl Write,
    names: &[&str],
) -> Result<()> {
    for &name in names {
        let mut copy = specimen(t, sheet, name)?;
        for (r, input) in readout::measure(t, &mut copy, 0)?
            .into_iter()
            .zip(CONTROL_INPUTS)
        {
            write!(out, "{prefix},{name},{input}")?;
            r.row(out)?;
        }
    }
    Ok(())
}

// Signed power, not a squared local signal. Average all s vertical
// cuts in one physical column. Split the centre line equally. Vertical
// power across the centre is positive from A towards B.
fn flux(t: Setup, sheet: &Sheet, wait: f64, out: &mut impl Write) -> Result<()> {
    let scale = t.scale;
    let s = scale as f64;
    let end = t.ticks(READ_TIME)?;
    for name in [
        "regular",
        "cold",
        "shape",
        "entrance",
        "beyond",
        "mass",
        "mass_middle",
        "path",
    ] {
        let mut pulses = specimen(t, sheet, name)?;
        let mut columns = [[[0.; 5]; 4]; 24];
        for k in 0..=end {
            if k > 0 {
                pulses.advance()?;
            }
            let time = t.dt * s * if k == 0 || k == end { 0.5 } else { 1. };
            let factor = time / (PROBE_WORK * s * s);
            for f in pulses.flux_elements() {
                let [x, y] = f.cell;
                let [i, j] = f.corner;
                let mid = 7 * scale;
                for (row, power) in columns[x / scale].iter_mut().zip(f.horizontal) {
                    let net = factor * power / s;
                    if j == mid {
                        row[0] += 0.5 * net;
                        row[1] += 0.5 * net;
                    } else {
                        row[usize::from(j > mid)] += net;
                    }
                    for (n, center) in [4, 10].into_iter().enumerate() {
                        let d = j.abs_diff(center * scale);
                        if d < 2 * scale {
                            row[n + 2] += net;
                        }
                        if d == 2 * scale {
                            row[n + 2] += 0.5 * net;
                        }
                    }
                }
                if y == mid - 1 || y == mid {
                    // Two adjacent transverse cuts represent the half
                    // weights of the midline. Share boundary nodes at
                    // integer x equally between the adjacent columns.
                    let mut add = |col: usize, w: f64| {
                        for (row, power) in columns[col].iter_mut().zip(f.vertical) {
                            row[4] += w * 0.5 * factor * power;
                        }
                    };
                    if i > 0 && i < 24 * scale && i.is_multiple_of(scale) {
                        add(i / scale - 1, 0.5);
                        add(i / scale, 0.5);
                    } else {
                        add(x / scale, 1.);
                    }
                }
            }
        }
        for (x, rows) in columns.into_iter().enumerate() {
            for (input, [a, b, near_a, near_b, cross]) in CONTROL_INPUTS.into_iter().zip(rows) {
                writeln!(
                    out,
                    "{wait},{name},{input},{x},{a},{b},{near_a},{near_b},{cross}"
                )?;
            }
        }
    }
    Ok(())
}

// Positive weights separate displacement of the beam from broadening.
// At each integer material section integrate the kinetic energy per unit
// reference length. At X = EDGE also measure the final absorbed energy
// across the entire strip. Retain every row, including the outer nodes.
fn widths(t: Setup, sheet: &Sheet, wait: f64, out: &mut impl Write) -> Result<()> {
    let scale = t.scale;
    let s = scale as f64;
    let work = PROBE_WORK * s * s;
    let end = t.ticks(READ_TIME)?;
    let rows = 14 * scale + 1;
    for name in ["regular", "cold", "entrance", "mass_middle", "path"] {
        let mut light = specimen(t, sheet, name)?;
        let mut samples = vec![[[0.; 2]; EDGE - 6 + 1]; rows];
        let mut absorbed = vec![[0.; 2]; rows];
        for step in 0..=end {
            if step > 0 {
                light.advance()?;
            }
            let dt = t.dt * if step == 0 || step == end { 0.5 } else { 1. };
            // Section width is 1/s in physical units. The absorber
            // already spans all x, but its rate is in lattice time.
            let weight = dt * s / work;
            for (y, (line, total)) in samples.iter_mut().zip(&mut absorbed).enumerate() {
                for (i, slot) in line.iter_mut().enumerate() {
                    let [_, _, a, b] = light
                        .node_kinetic((i + 6) * scale, y)
                        .ok_or("missing section")?;
                    slot[0] += weight * a;
                    slot[1] += weight * b;
                }
                for x in EDGE * scale..=24 * scale {
                    let [_, _, a, b] = light.absorption_power(x, y).ok_or("missing absorber")?;
                    total[0] += weight * a;
                    total[1] += weight * b;
                }
            }
        }
        for x in 6..=EDGE {
            for (y, line) in samples.iter().enumerate() {
                for (j, label) in ["fixed_a", "fixed_b"].iter().enumerate() {
                    let e = if x == EDGE { absorbed[y][j] } else { 0. };
                    writeln!(
                        out,
                        "{wait},{name},{label},{x},{},{},{e}",
                        y as f64 / s,
                        line[x - 6][j]
                    )?;
                }
            }
        }
    }
    Ok(())
}

// Exchange entire transducers, including their mass weights, on the
// same history. Indices 0,1 are the left pair and 2,3 the right pair.
fn exchange(t: Setup, mut sheet: Sheet, wait: f64, out: &mut impl Write) -> Result<()> {
    let s = t.scale as f64;
    let profile = |[x, y]: [usize; 2]| {
        let (x, y) = (x as f64 / s, y as f64 / s);
        [
            beam(x, y, Some(0)),
            beam(x, y, Some(1)),
            beam(20. - x, y, Some(0)),
            beam(20. - x, y, Some(1)),
        ]
    };
    let mut light = LightProbes::launch_profiles(&sheet, [LightDrag::FULL; 4], 0.5, profile)?;
    let mut norm = [0.; 4];
    let mut nodes = Vec::new();
    let [w, h] = sheet.dimensions();
    for y in 0..h {
        for x in 0..w {
            let weights = profile([x, y]);
            if weights == [0.; 4] {
                continue;
            }
            let mass = sheet.node_mass(x, y).ok_or("missing transducer mass")?;
            for (n, q) in norm.iter_mut().zip(weights) {
                *n += mass * q * q;
            }
            nodes.push((x, y, weights.map(|q| mass * q)));
        }
    }
    let norm = norm.map(f64::sqrt);
    for k in 1..=t.ticks(READ_TIME)? {
        light.advance(&mut sheet)?;
        let mut response = [[0.; 4]; 4];
        for &(x, y, w) in &nodes {
            let rates = light
                .node_rate(&sheet, x, y)
                .ok_or("missing reciprocal sample")?;
            for (i, row) in response.iter_mut().enumerate() {
                for (r, v) in row.iter_mut().zip(rates) {
                    *r += w[i] * v;
                }
            }
        }
        write!(out, "{wait},{}", k as f64 * t.dt)?;
        for (left, right) in [(0, 2), (0, 3), (1, 2), (1, 3)] {
            write!(
                out,
                ",{},{}",
                response[right][left] / norm[right],
                response[left][right] / norm[left]
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--help") {
        println!(
            "plastic_lab {} [--controls | --map | --isolate | --ablate | --flux | --widths | --exchange | --history INTERVAL]",
            plastic::SETTINGS
        );
        return Ok(());
    }
    let plan = Plan::parse(std::env::args().skip(1))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let t = plan.setup;
    if plan.output == Output::History {
        history(&plan, &mut out)?;
    } else {
        if plan.output == Output::Map {
            writeln!(out,"wait,x,y,triangle,lab_x,lab_y,shape,rest,elastic,j,rest_j,xx,xy,yy,temperature,vx,vy")?;
        } else if plan.output == Output::Widths {
            writeln!(out, "wait,background,input,x,y,kinetic,absorbed")?;
        } else if plan.output == Output::Flux {
            writeln!(
                out,
                "wait,background,input,x,half_a,half_b,band_a,band_b,to_b"
            )?;
        } else if plan.output == Output::Exchange {
            writeln!(out, "wait,time,aa,aa_rev,ab,ab_rev,ba,ba_rev,bb,bb_rev")?;
        } else {
            writeln!(out, "{STATE},{PROBES}")?;
        }
        t.run(&plan.waits, |sheet, k| {
            let wait = k as f64 * t.dt;
            if plan.output == Output::Map {
                return map(sheet, t, wait, &mut out);
            }
            if plan.output == Output::Widths {
                return widths(t, sheet, wait, &mut out);
            }
            if plan.output == Output::Flux {
                return flux(t, sheet, wait, &mut out);
            }
            if plan.output == Output::Exchange {
                return exchange(t, sheet.clone(), wait, &mut out);
            }
            let prefix = state(t, sheet, t.shots, wait);
            if plan.output == Output::Isolate {
                return isolate(t, sheet, &prefix, &mut out, &SPECIMENS);
            }
            if plan.output == Output::Ablate {
                return isolate(t, sheet, &prefix, &mut out, &ABLATIONS);
            }
            let mut record = |name: &str, background: Sheet, lab: bool| -> Result<()> {
                for (r, label) in read(t, background, lab)?.into_iter().zip(INPUTS) {
                    write!(out, "{prefix},{name},{label}")?;
                    r.row(&mut out)?;
                }
                Ok(())
            };
            record("live", sheet.clone(), false)?;
            if plan.output == Output::Controls {
                record("lab", sheet.clone(), true)?;
                for name in ["flat", "density", "entry", "middle", "exit"] {
                    record(name, replay(t, sheet, name)?, false)?;
                }
            }
            Ok(())
        })?;
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beam_cannot_draw_a_route_past_the_input() {
        for scale in [1, 2, 4] {
            for x in 6 * scale..=24 * scale {
                for y in 0..=14 * scale {
                    for side in [None, Some(0), Some(1)] {
                        assert_eq!(
                            beam(x as f64 / scale as f64, y as f64 / scale as f64, side),
                            0.
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn only_whole_ticks_and_compatible_settings_are_accepted() {
        let parse = |s: &str| Plan::parse(s.split_ascii_whitespace().map(str::to_owned));
        let plan = parse("--wait 2 --wait 0 --wait 1 --wait 2 --grid --refine").unwrap();
        assert_eq!(plan.waits, [0, 50, 100]);
        let line = parse("--no-expansion --constant-viscosity").unwrap().setup;
        assert_eq!(line.feedback.expansion, 0.);
        assert_eq!(line.feedback.modulus_slope, 2.);
        assert_eq!(line.feedback.viscosity_slope, 0.);
        for bad in [
            "--map --exchange",
            "--history 0",
            "--history 1.6 --wait 1.6 --wait 4",
            "--elastic --compact",
            "--transverse 2 --relax 0.4",
            "--elastic --tau 3",
            "--onset 0.1",
            "--wait -1",
            "--wait NaN",
            "--work 0",
            "--shots 3 --side ab",
            "--wait 0.01",
            "--period 0",
            "--side nowhere",
            "--side broad --spot",
            "--grid --grid --grid",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn illumination_order_changes_no_work_and_uses_only_the_optical_field() -> Result<()> {
        use plastic::Side;
        for side in [
            Side::A,
            Side::B,
            Side::Broad,
            Side::Alternate,
            Side::Split,
            Side::AB,
            Side::BA,
        ] {
            let t = Setup {
                shots: 4,
                side,
                ..Default::default()
            };
            let mut sheet = t.sheet()?;
            for shot in 0..4 {
                let before = sheet.balance();
                t.write(&mut sheet, shot)?;
                let after = sheet.balance();
                assert!((after.optical - before.optical - t.work).abs() < 1e-13);
                assert_eq!(after.thermal, before.thermal);
                assert_eq!(after.kinetic, before.kinetic);
                assert_eq!(after.strain, before.strain);
                sheet.advance()?;
            }
        }
        Ok(())
    }

    #[test]
    fn symmetric_writing_has_no_information_about_the_receivers() {
        let t = Setup {
            side: plastic::Side::Broad,
            ..Default::default()
        };
        assert_eq!(t.weights(0), [1., 0.]);
        for x in 0..25 {
            for y in 0..15 {
                assert_eq!(t.profile(0, [x, y]), t.profile(0, [x, 0]));
            }
        }
    }

    #[test]
    fn a_dark_control_is_the_same_for_all_masks_including_transverse_flow() -> Result<()> {
        let t = Setup {
            shots: 0,
            transverse: Some(4.),
            lambda_ratio: 2.,
            ..Default::default()
        };
        let sheet = t.sheet()?;
        let point = [3., 4.];
        let mut live = sheet.clone();
        let s = t.scale as f64;
        let mut probes =
            LightProbes::launch(&live, [LightDrag::FULL], PROBE_WORK * s * s, |[x, y]| {
                beam(x as f64 / s, y as f64 / s, None)
            })?;
        probes.advance(&mut live)?;
        let expected = probes.at(&live, point).unwrap().rate[0];
        assert_ne!(expected, 0.);
        for name in SPECIMENS.into_iter().chain(ABLATIONS) {
            let mut test = specimen(t, &sheet, name)?;
            test.advance()?;
            let r = test.at(point).unwrap().rate;
            assert_eq!(r[0], expected, "{name}");
            assert_eq!(r[0], r[1]);
        }
        Ok(())
    }

    #[test]
    fn independent_read_times_cannot_rewrite_history() -> Result<()> {
        let t = Setup {
            compact: true,
            shots: 1,
            ..Default::default()
        };
        let run = |waits: &[usize]| -> Result<_> {
            let mut observations = Vec::new();
            t.run(waits, |s, _| {
                observations.push((s.balance(), s.deformation_elements().collect::<Vec<_>>()));
                let mut copy = s.clone();
                copy.advance()?;
                Ok(())
            })?;
            Ok(observations.pop().unwrap())
        };
        let a = run(&[0, 1, 2, 3])?;
        let b = run(&[3])?;
        assert_eq!(a, b);
        assert!(a.0.generated.plastic_shear > 0.);
        Ok(())
    }
}
