//! Reduce one or more CSV files from thermal_equilibrium, without rerunning
//! the solver or loading any other crate. The drive, cutoff, rest and restart stay separate.
//! rustc --edition=2021 aether-core/examples/thermal_summary.rs -o summary
//! ./summary drive.csv mirror.csv

use std::{
    error::Error,
    fs::File,
    io::{self, BufRead, BufReader, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Copy, Debug, Default)]
struct Sample {
    // Hotspot B, measured at a fixed point. Modulus and viscosity belong to
    // the surrounding element, so they can recover at different times.
    time: f64,
    clock: f64,
    temperature: [f64; 3],
    // Largest absolute temperature difference over every material node.
    sheet_deviation: f64,
    properties: [f64; 3],
    input: f64,
    export: f64,
    received: [bool; 2],
    level: [f64; 2],
    residual: f64,
    error: f64,
}

#[derive(Default)]
struct Record {
    drive: Vec<Sample>,
    cut: Option<Sample>,
    idle: Vec<Sample>,
    restart: Vec<Sample>,
}

// The producer emits an unquoted, numeric CSV with no user strings.
fn read(reader: impl BufRead) -> Result<Record> {
    let mut lines = reader.lines();
    let header = lines.next().ok_or("missing header")??;
    let names: Vec<_> = header.split(',').collect();
    let mut run = Record::default();
    for line in lines {
        let line = line?;
        let values: Vec<_> = line.split(',').collect();
        if values.len() != names.len() {
            return Err("incomplete sample".into());
        }
        let field = |key: &str| -> Result<&str> {
            let i = names
                .iter()
                .position(|&s| s == key)
                .ok_or_else(|| format!("missing {key}"))?;
            Ok(values[i])
        };
        let num = |name: &str| -> Result<f64> {
            let x = field(name)?.parse::<f64>()?;
            if !x.is_finite() {
                return Err(format!("invalid {name}").into());
            }
            Ok(x)
        };
        let (min, max) = (num("min_rise")?, num("max_rise")?);
        if min > max || min <= -1. {
            return Err("invalid sheet temperature range".into());
        }
        let mut row = Sample {
            time: num("quiet_time")?,
            clock: num("time")?,
            temperature: [num("mean_rise")?, num("rise_A")?, num("rise_B")?],
            sheet_deviation: min.abs().max(max.abs()),
            properties: [num("density_B")?, num("modulus_B")?, num("viscosity_B")?],
            input: num("input")?,
            export: num("export")?,
            error: num("energy_error")?.abs(),
            ..Default::default()
        };
        let phase = field("phase")?;
        if row.clock <= 0. || (phase != "idle" && row.time != 0.) {
            return Err("invalid sample time".into());
        }
        if phase == "cut" {
            if run.drive.is_empty()
                || run.cut.is_some()
                || !run.idle.is_empty()
                || field("step")? != "0"
                || !field("accepted_count")?.is_empty()
                || run.drive.last().is_none_or(|s| s.clock != row.clock)
                || row.input <= 0.
            {
                return Err("unexpected final burst".into());
            }
            run.cut = Some(row);
            continue;
        }
        if phase != "idle" {
            row.received = [field("accepted_A")?.parse()?, field("accepted_B")?.parse()?];
            row.level = [num("level_A")?, num("level_B")?];
            let residual = [num("residual_A")?, num("residual_B")?];
            if row.level.iter().chain(&residual).any(|&x| x < 0.) {
                return Err("negative detector magnitude".into());
            }
            row.residual = residual[0].max(residual[1]);
            if row.received.iter().filter(|&&v| v).count()
                != field("accepted_count")?.parse::<usize>()?
                || row.input < 0.
            {
                return Err("inconsistent detection or work".into());
            }
        } else if !field("accepted_count")?.is_empty() || row.input != 0. || row.time <= 0. {
            return Err("idle sample contains a job or invalid time".into());
        }
        if phase == "idle"
            && run
                .drive
                .last()
                .is_none_or(|s| (row.clock - s.clock - row.time).abs() > 1e-6)
        {
            return Err("inconsistent cooldown time".into());
        }
        let group = match phase {
            "drive" if run.cut.is_none() && run.idle.is_empty() && run.restart.is_empty() => {
                &mut run.drive
            }
            "idle" if !run.drive.is_empty() && run.restart.is_empty() => &mut run.idle,
            "restart" if !run.idle.is_empty() => &mut run.restart,
            _ => return Err("unknown or out-of-order phase".into()),
        };
        if field("step")?.parse::<usize>()? != group.len() + 1
            || group.last().is_some_and(|s| s.clock >= row.clock)
        {
            return Err("missing or unordered samples".into());
        }
        group.push(row);
    }
    if run.drive.is_empty() {
        return Err("missing drive phase".into());
    }
    if run.cut.is_some() && run.idle.is_empty() {
        return Err("missing cooldown".into());
    }
    // Detect incomplete or concatenated traces before inferring the lag.
    let first = run.drive[0].clock;
    let period = run.drive.get(1).map_or(first, |s| s.clock - first);
    if !(6. - 1e-6..=360. + 1e-6).contains(&period)
        || (first - period.max(36.)).abs() > 1e-6
        || run
            .drive
            .windows(2)
            .any(|p| (p[1].clock - p[0].clock - period).abs() > 1e-6)
    {
        return Err("inconsistent drive period".into());
    }
    if let Some(end) = run.idle.last() {
        for (k, restart) in run.restart.iter().enumerate() {
            let offset = restart.clock - end.clock - first;
            // One drive sample may leave the sub-window period unknown.
            if (k == 0 && offset.abs() > 1e-6)
                || (run.drive.len() > 1 && (offset - k as f64 * period).abs() > 1e-6)
            {
                return Err("inconsistent restart period".into());
            }
        }
    }
    Ok(run)
}

#[derive(Debug, Default, PartialEq)]
struct Jobs {
    a: usize,
    b: usize,
    both: usize,
    miss: usize,
    first_failure: Option<usize>,
    alternating: usize,
    max_lead: usize,
}

fn jobs(samples: &[Sample]) -> Jobs {
    let mut j = Jobs::default();
    let mut last = None;
    for (k, row) in samples.iter().enumerate() {
        match row.received {
            [true, false] => j.a += 1,
            [false, true] => j.b += 1,
            [true, true] => j.both += 1,
            _ => j.miss += 1,
        }
        j.max_lead = j.max_lead.max(j.a.abs_diff(j.b));
        if row.received[0] == row.received[1] {
            j.first_failure.get_or_insert(k + 1);
        } else if k == j.alternating && last != Some(row.received) {
            j.alternating += 1;
        }
        last = Some(row.received);
    }
    j
}

// Conditional on the measured trajectory, every threshold in
// [highest rejected, lowest accepted) preserves the entire decision history.
fn limits(samples: &[Sample]) -> (Option<f64>, Option<f64>) {
    let (mut low, mut high) = (None, None);
    for s in samples {
        for (v, accepted) in s.level.into_iter().zip(s.received) {
            if accepted {
                high = Some(f64::min(high.unwrap_or(v), v));
            } else {
                low = Some(f64::max(low.unwrap_or(v), v));
            }
        }
    }
    (low, high)
}

// A whole number of cycles, at least two cycles and eight observations.
fn window_size(cycle: usize) -> usize {
    cycle * 8_usize.div_ceil(cycle).max(2)
}

// Compare a pair of response intervals, allowing alternate sides to
// receive blocks of jobs when the next launch precedes the decision.
// The energy test alone could also hold while the workers remain silent.
fn tail(drive: &[Sample]) -> Option<(usize, f64, f64, bool)> {
    // The last lag-1 records of a pipelined run have fewer fresh probes.
    // Keep them for delivery counts and exclude them from the plateau.
    if drive.len() < 2 {
        return None;
    }
    let period = drive[1].clock - drive[0].clock;
    if period < 6. - 1e-6 {
        return None;
    }
    let drain = ((drive[0].clock / period - 1e-9).ceil() as usize).saturating_sub(1);
    let drive = &drive[..drive.len().saturating_sub(drain)];
    let cycle = 2 * (drain + 1);
    let window = window_size(cycle);
    if drive.len() < window + cycle {
        return None;
    }
    let mut input = 0.;
    let mut export = 0.;
    let mut drift = 0_f64;
    for k in drive.len() - window..drive.len() {
        let row = drive[k];
        input += row.input;
        export += row.export;
        for (a, b) in row
            .temperature
            .into_iter()
            .zip(drive[k - cycle].temperature)
        {
            drift = drift.max((a - b).abs());
        }
    }
    if input <= 0. {
        return None;
    }
    let ratio = export / input;
    Some((
        cycle,
        ratio,
        drift,
        (ratio - 1.).abs() <= 0.01 && drift <= 1e-4,
    ))
}

// First window end after which every complete window stays thermally
// settled and shares jobs equally with no misses or duplicates. A final
// incomplete overlap still counts towards the separate delivery totals.
fn shared_since(drive: &[Sample]) -> Option<usize> {
    let (cycle, _, _, _) = tail(drive)?;
    let drain = cycle / 2 - 1;
    let window = window_size(cycle);
    let mut first = None;
    for end in (window + cycle..=drive.len() - drain).rev() {
        if !matches!(tail(&drive[..end + drain]), Some((_, _, _, true))) {
            break;
        }
        let j = jobs(&drive[end - window..end]);
        if j.miss != 0 || j.both != 0 || j.a != j.b {
            break;
        }
        first = Some(end);
    }
    first
}

// First sampled time after the last excursion. An empty result means
// no idle interval, or no observed settling by the end of the interval.
fn settled(stop: &Sample, idle: &[Sample], inside: impl Fn(&Sample) -> bool) -> Option<f64> {
    if idle.is_empty() {
        return None;
    }
    idle.iter()
        .rev()
        .chain(std::iter::once(stop))
        .take_while(|s| inside(s))
        .last()
        .map(|s| s.time)
}

const HEADER: &str = concat!(
    "case,rounds,only_A,only_B,both,miss,first_not_single,alternating_prefix,",
    "cycle,tail_export_per_input,tail_dT_cycle,thermal_settled,final_mean_rise,final_rise_B,max_residual,max_energy_error,",
    "peak_quiet_rise_B,time_B_peak,time_B_90pct,time_B_99pct,time_B_density_0.1pct,time_B_modulus_0.1pct,time_B_viscosity_0.1pct,",
    "restart_only_A,restart_only_B,restart_both,restart_miss,",
    "max_lead,unique_per_time,highest_rejected,lowest_accepted,final_quiet_rise_B,shared_since,",
    "time_all_within_0.001,time_all_within_0.0001",
);

fn write_result(out: &mut dyn Write, name: &str, run: &Record) -> Result<()> {
    let j = jobs(&run.drive);
    let last = run.drive.last().ok_or("no drive phase")?;
    let peak = run.drive.iter().map(|s| s.residual).fold(0_f64, f64::max);
    let err = run
        .drive
        .iter()
        .chain(&run.cut)
        .chain(&run.idle)
        .chain(&run.restart)
        .map(|s| s.error)
        .fold(0_f64, f64::max);
    let quoted = name.replace('"', "\"\"");
    write!(
        out,
        "\"{quoted}\",{},{},{},{},{},{},{},",
        run.drive.len(),
        j.a,
        j.b,
        j.both,
        j.miss,
        j.first_failure.map(|n| n.to_string()).unwrap_or_default(),
        j.alternating
    )?;
    if let Some((cycle, ratio, drift, ok)) = tail(&run.drive) {
        write!(out, "{cycle},{ratio:.10},{drift:.8e},{ok}")?;
    } else {
        write!(out, ",,,")?;
    }
    write!(
        out,
        ",{:.10},{:.10},{peak:.8e},{err:.8e}",
        last.temperature[0], last.temperature[2]
    )?;
    let stop = run.cut.as_ref().unwrap_or(last);
    let hottest = run.idle.iter().fold(stop, |prev, s| {
        if s.temperature[2].abs() > prev.temperature[2].abs() {
            s
        } else {
            prev
        }
    });
    if run.idle.is_empty() {
        write!(out, ",,")?;
    } else {
        write!(out, ",{:.10},{}", hottest.temperature[2], hottest.time)?;
    }
    let mut print =
        |t: Option<f64>| write!(out, ",{}", t.map(|x| x.to_string()).unwrap_or_default());
    for fraction in [0.1, 0.01] {
        let limit = fraction * hottest.temperature[2].abs();
        print(if limit == 0. {
            None
        } else {
            settled(stop, &run.idle, |s| s.temperature[2].abs() <= limit)
        })?;
    }
    for (i, cold) in [1., 1., 0.1].into_iter().enumerate() {
        print(settled(stop, &run.idle, |s| {
            (s.properties[i] / cold - 1.).abs() <= 0.001
        }))?;
    }
    let r = jobs(&run.restart);
    let rate = (j.a + j.b) as f64 / last.clock;
    write!(
        out,
        ",{},{},{},{},{},{rate:.10}",
        r.a, r.b, r.both, r.miss, j.max_lead
    )?;
    let (low, high) = limits(&run.drive);
    for value in [low, high, run.idle.last().map(|s| s.temperature[2])] {
        write!(out, ",")?;
        if let Some(x) = value {
            write!(out, "{x:.12e}")?;
        }
    }
    write!(out, ",")?;
    if let Some(k) = shared_since(&run.drive) {
        write!(out, "{k}")?;
    }
    for limit in [1e-3, 1e-4] {
        write!(out, ",")?;
        if let Some(t) = settled(stop, &run.idle, |s| s.sheet_deviation <= limit) {
            write!(out, "{t}")?;
        }
    }
    writeln!(out)?;
    Ok(())
}

fn main() -> Result<()> {
    let files: Vec<_> = std::env::args().skip(1).collect();
    if files.is_empty() {
        return Err("usage: thermal_summary RUN.csv [RUN2.csv ...]".into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{HEADER}")?;
    for file in files {
        let name = Path::new(&file)
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("invalid filename")?;
        let run = read(BufReader::new(File::open(&file)?)).map_err(|e| format!("{file}: {e}"))?;
        write_result(&mut out, name, &run)?;
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heat_balance_does_not_imply_a_single_receiver() {
        let mut drive: Vec<_> = (0..16)
            .map(|i| Sample {
                clock: 36. * (i + 1) as f64,
                temperature: [0.1, (i % 2) as f64, 0.2],
                input: 0.25,
                export: 0.25,
                ..Default::default()
            })
            .collect();
        assert_eq!(tail(&drive), Some((2, 1., 0., true)));
        assert_eq!(jobs(&drive).miss, drive.len());
        assert_eq!(shared_since(&drive), None);
        assert!(tail(&drive[..9]).is_none());
        drive[12].temperature[0] += 0.001;
        assert!(!tail(&drive).unwrap().3);
        drive[12].temperature[0] = 0.1;
        drive[14].export = 0.22;
        assert!(!tail(&drive).unwrap().3);
    }

    #[test]
    fn the_in_flight_tail_does_not_count_as_a_sudden_loss_of_input() {
        let mut drive: Vec<_> = (0..24)
            .map(|i| Sample {
                clock: 36. + 12. * i as f64,
                temperature: [0.05, (i % 6) as f64, 0.],
                input: if i < 22 { 0.5 } else { 0. },
                export: 0.5,
                received: [i % 6 < 3, i % 6 >= 3],
                ..Default::default()
            })
            .collect();
        assert_eq!(tail(&drive), Some((6, 1., 0., true)));
        let j = jobs(&drive);
        assert_eq!((j.a, j.b, j.max_lead, j.alternating), (12, 12, 3, 1));
        assert_eq!(shared_since(&drive), Some(18));
        drive[7].received = [false; 2];
        assert_eq!(shared_since(&drive), Some(20));
        drive[20].received = [true; 2];
        assert_eq!(shared_since(&drive), None);
    }

    #[test]
    fn a_late_rebound_delays_recovery() {
        let idle: Vec<_> = [0.15, 0.09, -0.11, 0.05, 0.02]
            .into_iter()
            .enumerate()
            .map(|(i, t)| Sample {
                time: (i + 1) as f64,
                temperature: [0., 0., t],
                ..Default::default()
            })
            .collect();
        let stop = Sample::default();
        let recovery = |x: f64| settled(&stop, &idle, |s| s.temperature[2].abs() <= x);
        assert_eq!(recovery(0.2), Some(0.));
        assert_eq!(recovery(0.1), Some(4.));
        assert_eq!(recovery(0.01), None);
    }

    #[test]
    fn separate_quiet_and_restart_samples_and_reject_broken_traces() -> Result<()> {
        let data = concat!(
            "phase,step,time,quiet_time,mean_rise,rise_A,rise_B,density_B,modulus_B,viscosity_B,",
            "input,export,energy_error,accepted_A,accepted_B,level_A,level_B,residual_A,residual_B,accepted_count,min_rise,max_rise\n",
            "drive,1,36,0,0.1,0.1,0.2,1,1.4,0.12,0.24,0,0,true,false,0.19,0.17,0,0,1,0,0.3\n",
            "cut,0,36,0,0.1,0.1,0.2,1,1.4,0.12,0.24,0,0,,,,,,,,0,0.3\n",
            "idle,1,37,1,0.2,0.2,0.3,1,1.6,0.13,0,0.1,0,,,,,,,,0,0.4\n",
            "idle,2,38,2,0.1,0.1,0.02,1,1.04,0.102,0,0.1,0,,,,,,,,0,0.4\n",
            "restart,1,74,0,0.1,0.1,0.02,1,1.04,0.102,0.001,0.01,0,true,true,0.2,0.2,0,0,2,0,0.3\n"
        );
        let record = read(data.as_bytes())?;
        assert_eq!(limits(&record.drive), (Some(0.17), Some(0.19)));
        assert_eq!(jobs(&record.restart).both, 1);
        let mut line = Vec::new();
        write_result(&mut line, "data", &record)?;
        let line = String::from_utf8(line)?;
        let metrics: Vec<_> = line.trim_end().split(',').collect();
        assert_eq!(metrics.len(), HEADER.split(',').count());
        assert_eq!(&metrics[16..20], ["0.3000000000", "1", "2", ""]);
        for bad in [
            data.replace("true,false", "true,true"),
            data.replace("idle,2,38", "idle,3,38"),
            data.replace("cut,0,36", "cut,0,37"),
            data.replace("0.13,0,", "0.13,1,"),
            data.replace("0.1,0.02", "0.1,NaN"),
            data.replace("restart,1,74", "restart,1,70"),
        ] {
            assert!(read(bad.as_bytes()).is_err());
        }
        Ok(())
    }
}
