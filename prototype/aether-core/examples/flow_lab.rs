//! Communication-driven wind. See ../docs/notes/FLOW.md. No boosts or mechanical
//! impulses. Every active source adds work to the transverse field only.
#[path = "thermal/flow.rs"]
mod flow;
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/probes.rs"]
mod probes;

use flow::{Result, Sheet, Train};
use std::io::{self, Write};

const USAGE: &str =
    "flow_lab [--shape spot|split|alternate|line|cw|ccw|ring] [--shots N] [--period T] \
[--work W] [--eta V] [--surface H] [--passive] [--noise K --seed S] [--grid] [--refine] \
[--relax TIME] [--no-expansion] [--idle TIME] [--sample INTERVAL] [--regions | --track]\n\
  --track follows the center for whole four-flash periods (--shots 4, 8, ...)\n\
  --shape ccw or cw fires one of four sources in turn, ring splits work equally\n\
  --probe [--wait TIME ...] [--native] [--mirror] records delayed test pulses\n\
  --exchange [--wait TIME ...] [--attached] [--mirror] swaps transmitter and receiver\n\
  --rounds N [--control none|half|full] [--threshold L] [--cold] [--mirror] runs local feedback";

#[derive(Clone, Copy)]
enum Observation {
    Sheet,
    Regions,
    Track,
}

enum Experiment {
    Motion {
        idle: usize,
        every: usize,
        measure: Observation,
    },
    Probes {
        waits: Vec<usize>,
        kind: probes::Test,
    },
    Responses(probes::Local),
}

struct Options {
    train: Train,
    experiment: Experiment,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut t = Train::default();
        let (mut idle, mut sample) = (None, None);
        let (mut probe, mut waits, mut native) = (false, Vec::new(), false);
        let (mut rounds, mut control, mut threshold, mut cold) = (None, None, None, false);
        let mut train_options = false;
        let (mut regions, mut track) = (false, false);
        let (mut exchange, mut attached) = (false, false);
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("missing value for {flag}"))
            };
            match flag.as_str() {
                "--idle" => idle = Some(value()?.parse()?),
                "--sample" => sample = Some(value()?.parse()?),
                "--probe" => probe = true,
                "--exchange" => exchange = true,
                "--attached" => attached = true,
                "--regions" => regions = true,
                "--track" => track = true,
                "--wait" => waits.push(value()?.parse()?),
                "--native" => native = true,
                "--rounds" => rounds = Some(value()?.parse()?),
                "--control" => control = Some(value()?),
                "--threshold" => threshold = Some(value()?.parse()?),
                "--cold" => cold = true,
                _ => {
                    train_options |= matches!(flag.as_str(), "--shape" | "--shots" | "--period");
                    t.parse_option(&flag, &mut args)?;
                }
            }
        }
        t.validate()?;
        let delayed = probe || exchange;
        if (rounds.is_some() && (train_options || delayed))
            || (probe && exchange)
            || (track && regions)
            || (attached && !exchange)
            || (native && !probe)
            || (rounds.is_none() && (control.is_some() || threshold.is_some() || cold))
            || (!delayed && !waits.is_empty())
            || ((delayed || rounds.is_some())
                && (idle.is_some() || sample.is_some() || regions || track))
            || (!delayed && rounds.is_none() && t.mirror)
        {
            return Err("incompatible experiment options, see --help".into());
        }
        let experiment = if let Some(n) = rounds {
            if t.scale > 2 && threshold.is_none() {
                return Err("specify the threshold for this grid".into());
            }
            let level = threshold.unwrap_or(if t.scale == 1 { 0.18 } else { 0.16815162 });
            Experiment::Responses(probes::Local::new(
                n,
                control.as_deref().unwrap_or("full"),
                level,
                cold,
            )?)
        } else if delayed {
            if waits.is_empty() {
                waits.push(4.);
            }
            let waits = waits
                .into_iter()
                .map(|v| t.ticks(v))
                .collect::<Result<Vec<_>>>()?;
            if waits.windows(2).any(|p| p[0] >= p[1]) {
                return Err("delays must be increasing".into());
            }
            let kind = if exchange {
                probes::Test::Exchange { attached }
            } else {
                probes::Test::Pulse { native }
            };
            Experiment::Probes { waits, kind }
        } else {
            let every = t.ticks(sample.unwrap_or(0.4))?;
            let idle = t.ticks(idle.unwrap_or(if track { t.period } else { 8. }))?;
            if every == 0 || t.ticks(t.period)? % every != 0 || idle % every != 0 {
                return Err("sampling must divide both period and idle time".into());
            }
            let measure = if track {
                let period = t.ticks(t.period)?;
                if t.shots % 4 != 0
                    || idle < period
                    || (idle - period) % (4 * period) != 0
                    || period / every < 4
                {
                    return Err("tracking needs 4n shots, at least 4 samples per shot and idle (1+4k) periods".into());
                }
                Observation::Track
            } else if regions {
                Observation::Regions
            } else {
                Observation::Sheet
            };
            Experiment::Motion {
                idle,
                every,
                measure,
            }
        };
        Ok(Self {
            train: t,
            experiment,
        })
    }

    fn run(self, out: &mut dyn Write) -> Result<()> {
        match self.experiment {
            Experiment::Motion {
                idle,
                every,
                measure,
            } => motion(self.train, idle, every, measure, out),
            Experiment::Probes { waits, kind } => probes::delays(self.train, &waits, kind, out),
            Experiment::Responses(feedback) => feedback.run(self.train, out),
        }
    }
}

const PATCHES: [([usize; 2], [usize; 2]); 4] = [
    ([7, 1], [10, 4]),
    ([10, 1], [13, 4]),
    ([7, 4], [10, 7]),
    ([10, 4], [13, 7]),
];

fn sample(
    sheet: &Sheet,
    t: Train,
    input: f64,
    time: f64,
    idle: f64,
    out: &mut dyn Write,
) -> Result<()> {
    let s = t.scale as f64;
    let units = s * s;
    let b = sheet.balance();
    let (mut area, mut curl, mut spin, mut divergence, mut fastest) = (0., 0., 0., 0., 0_f64);
    for triangle in sheet.flow_elements() {
        let a = triangle.area;
        let g = triangle.gradient;
        area += a;
        curl += a * g.vorticity().powi(2);
        spin += a * g.swirling_strength().powi(2);
        divergence += a * g.divergence().powi(2);
        fastest = fastest.max(triangle.velocity[0].hypot(triangle.velocity[1]));
    }
    let [vx, vy] = sheet
        .at([8.5 * s, 2.5 * s])
        .ok_or("wind station left sheet")?
        .velocity;
    let rms = |sum: f64| (sum / area).sqrt() * s;
    let [px, py] = b.momentum.map(|x| x / units);
    write!(
        out,
        "{time:.8},{idle:.8},{input},{},{fastest},{},{},{},{vx},{vy},{px},{py},{},{},{},{},{},{},{},{},{}",
        (2. * b.kinetic / b.mass).sqrt(),
        rms(curl),
        rms(spin),
        rms(divergence),
        b.angular_momentum / (units * s),
        b.kinetic / units,
        b.strain / units,
        b.optical / units,
        b.thermal / units,
        b.thermoelastic / units,
        b.exchange.net() / units,
        b.accounted_energy() / units - input,
        b.min_area_ratio
    )?;
    for (lo, hi) in PATCHES {
        let scaled = |p: [usize; 2]| p.map(|i| i * t.scale);
        let p = sheet
            .flow_patch(scaled(lo), scaled(hi))
            .ok_or("patch outside mesh")?;
        write!(
            out,
            ",{},{},{},{}",
            p.area / units,
            p.circulation() / s,
            p.gradient.swirling_strength() * s,
            p.angle.ok_or("indeterminate patch orientation")?
        )?;
    }
    writeln!(out)?;
    Ok(())
}

#[derive(Default, Clone, Copy)]
struct Region {
    area: f64,
    temperature: f64,
    max_temperature: f64,
    vx: f64,
    vy: f64,
    speed2: f64,
    circulation: f64,
    curl2: f64,
    spin2: f64,
    rotating: f64,
}

// Follow equal reference areas around A and B. Integrate on the *current*
// geometry. Whole-sheet speed in the companion output uses lumped mass.
fn regional(
    sheet: &Sheet,
    t: Train,
    input: f64,
    time: f64,
    idle: f64,
    out: &mut dyn Write,
) -> Result<()> {
    let s = t.scale as f64;
    let mut regions = [Region {
        max_temperature: f64::NEG_INFINITY,
        ..Default::default()
    }; 3];
    for e in sheet.flow_elements() {
        let [x, y] = e.cell.map(|c| c / t.scale);
        let index = match (x, y) {
            (7..=12, 1..=6) => 0,
            (7..=12, 7..=12) => 1,
            _ => 2,
        };
        let r = &mut regions[index];
        let a = e.area / (s * s);
        let spin = e.gradient.swirling_strength() * s;
        let curl = e.gradient.vorticity() * s;
        let temp = 1. + e.temperature_rise;
        r.area += a;
        r.temperature += a * temp;
        r.max_temperature = r.max_temperature.max(temp);
        r.vx += a * e.velocity[0];
        r.vy += a * e.velocity[1];
        r.speed2 += a * e.mean_square_speed;
        r.circulation += a * curl;
        r.curl2 += a * curl * curl;
        r.spin2 += a * spin * spin;
        if spin > 0. {
            r.rotating += a;
        }
    }
    for (region, r) in ["A", "B", "outside"].into_iter().zip(regions) {
        let a = r.area;
        writeln!(
            out,
            "{time:.8},{idle:.8},{input},{region},{a},{},{},{},{},{},{},{},{},{}",
            r.temperature / a,
            r.max_temperature,
            r.vx / a,
            r.vy / a,
            (r.speed2 / a).sqrt(),
            r.circulation,
            (r.curl2 / a).sqrt(),
            (r.spin2 / a).sqrt(),
            r.rotating / a
        )?;
    }
    Ok(())
}

// A marker can trace a tiny orbit in displacement space even if a larger
// patch only rocks back and forth. Retain both measurements and the
// whole-sheet balances. All quantities refer to the original length unit.
fn track(
    sheet: &Sheet,
    t: Train,
    input: f64,
    time: f64,
    idle: f64,
    out: &mut dyn Write,
) -> Result<()> {
    let n = t.scale;
    let s = n as f64;
    let [x, y] = sheet
        .node_position(10 * n, 7 * n)
        .ok_or("missing central marker")?;
    let patch = sheet
        .flow_patch([8 * n, 5 * n], [12 * n, 9 * n])
        .ok_or("missing contour")?;
    let b = sheet.balance();
    let units = s * s;
    let [px, py] = b.momentum.map(|p| p / units);
    writeln!(
        out,
        "{time:.8},{idle:.8},{},{input},{},{},{},{},{},{},{},{px},{py},{},{},{}",
        t.period,
        x / s - 10.,
        y / s - 7.,
        patch.area / units,
        patch.circulation() / s,
        patch.gradient.swirling_strength() * s,
        patch.angle.ok_or("indeterminate contour orientation")?,
        (2. * b.kinetic / b.mass).sqrt(),
        b.angular_momentum / (units * s),
        b.accounted_energy() / units - input,
        b.min_area_ratio
    )?;
    Ok(())
}

fn motion(
    t: Train,
    idle: usize,
    every: usize,
    measure: Observation,
    out: &mut dyn Write,
) -> Result<()> {
    let mut sheet = t.sheet()?;
    let period = t.ticks(t.period)?;
    let end = (t.shots - 1) * period;
    if matches!(measure, Observation::Track) {
        writeln!(
            out,
            concat!(
                "time,since_last,period,input,dx,dy,area,gamma,swirl,angle,",
                "rms_speed,px,py,angular,error,min_j"
            )
        )?;
    } else if matches!(measure, Observation::Regions) {
        writeln!(
            out,
            concat!(
                "time,since_last,input,region,area,temperature,max_temperature,vx,vy,",
                "area_rms_speed,gamma,rms_curl,rms_swirl,rotating_fraction"
            )
        )?;
    } else {
        write!(
            out,
            concat!(
                "time,since_last,input,rms_speed,max_centroid_speed,rms_curl,rms_swirl,",
                "rms_divergence,vx,vy,px,py,angular,kinetic,strain,optical,thermal,",
                "thermoelastic,net_bath,error,min_j"
            )
        )?;
        for name in ["ll", "lr", "ul", "ur"] {
            write!(out, ",area_{name},gamma_{name},swirl_{name},angle_{name}")?;
        }
        writeln!(out)?;
    }
    let record = match measure {
        Observation::Sheet => sample,
        Observation::Regions => regional,
        Observation::Track => track,
    };
    let mut input = 0.;
    for tick in 0..=end + idle {
        if tick > 0 {
            sheet.advance()?;
        }
        if tick <= end && tick % period == 0 {
            t.emit(&mut sheet, tick / period)?;
            input += t.work;
        }
        if tick % every == 0 {
            record(
                &sheet,
                t,
                input,
                tick as f64 * t.dt,
                (tick as f64 - end as f64) * t.dt,
                out,
            )?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let options = Options::parse(std::env::args().skip(1))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    options.run(&mut out)?;
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Result<Options> {
        Options::parse(args.split_ascii_whitespace().map(str::to_owned))
    }

    #[test]
    fn reject_conflicting_or_unresolved_experiments() {
        for bad in [
            "--shots 0",
            "--period 0",
            "--work nan",
            "--surface -1",
            "--eta -4",
            "--sample 0.5",
            "--idle 0.1",
            "--period 3600 --shots 4",
            "--probe --wait 4 --wait 4",
            "--probe --wait 0.1",
            "--probe --wait 2 --wait 1",
            "--rounds 0",
            "--rounds 4 --control bad",
            "--cold",
            "--wait 0",
            "--native",
            "--rounds 1 --probe",
            "--probe --regions",
            "--track --probe",
            "--track --regions",
            "--track --shots 6",
            "--track --shots 4 --idle 16",
            "--track --shots 4 --sample 4",
            "--exchange --probe",
            "--exchange --native",
            "--attached",
            "--exchange --rounds 1",
            "--probe --idle 12",
            "--mirror",
            "--rounds 3 --shots 2",
            "--rounds 2 --grid --grid",
            "--grid --grid --grid",
            "--relax -1",
            "--threshold 0.2",
            "--rounds 1 --threshold nan",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn spatial_and_temporal_refinement_preserve_physical_time() {
        for flags in ["--refine --grid", "--grid --refine", "--grid --grid"] {
            let opt = parse(&format!("--probe --wait 0 --wait 4 {flags}")).unwrap();
            let Experiment::Probes { waits, .. } = opt.experiment else {
                panic!("wrong experiment")
            };
            assert_eq!(waits, [0, 200]);
            assert_eq!(opt.train.dt, 0.02);
        }
    }

    #[test]
    fn splitting_changes_the_source_but_preserves_the_work() -> Result<()> {
        for source in ["spot", "split", "alternate", "line", "cw", "ccw", "ring"] {
            let t = parse(&format!("--shape {source}"))?.train;
            let mut s: Sheet = t.sheet()?;
            for i in 0..20 {
                let before = s.balance().energy();
                t.emit(&mut s, i)?;
                assert!((s.balance().energy() - before - t.work).abs() < 1e-12);
            }
            assert_eq!(s.balance().kinetic, 0.);
        }
        Ok(())
    }
}
