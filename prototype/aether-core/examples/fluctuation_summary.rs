//! Summarize one thermal_fluctuations CSV per condition. One first
//! observation per independently seeded trajectory enters each interval.
//! Use --paths for one detection trace per seed and continuous segment.
//! Compile with rustc alone. See ../docs/notes/THERMAL_FLUCTUATIONS.md.

use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, BufRead, BufReader, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, Default, Debug)]
struct Reading {
    sent: bool,
    pause: f64,
    // Two independent detectors. Bits 0 and 1 record A and B.
    hit: u8,
    error: f64,
    input: f64,
    bath: f64,
    thermal: f64,
    low: f64,
    high: f64,
    proposals: u64,
    rejected: u64,
    exhausted: u64,
}

#[derive(Debug, Default)]
struct Alternation {
    // Indices relative to this slice. Convert to one-based rounds in the CSV.
    first: Option<usize>,
    first_break: Option<usize>,
    tail: usize,
    longest: usize,
}

fn alternation(rows: &[Reading]) -> Alternation {
    let mut result = Alternation::default();
    let mut last = 0;
    for (i, r) in rows.iter().enumerate() {
        let single = r.sent && matches!(r.hit, 1 | 2);
        if result.first.is_some() && (!single || r.pause > 0. || last == r.hit) {
            result.first_break.get_or_insert(i);
        }
        if single {
            result.first.get_or_insert(i);
            result.tail = if r.pause > 0. || last == r.hit {
                1
            } else {
                result.tail + 1
            };
            result.longest = result.longest.max(result.tail);
        } else {
            result.tail = 0;
        }
        last = r.hit;
    }
    result
}

const PATH_HEADER: &str = concat!(
    "name,seed,start,end,pause,first_single_round,first_break,",
    "longest_alternation,alternating_tail,trace,final_thermal,tail32_net_over_work,max_error_change"
);

#[derive(Default)]
struct Ensemble {
    options: String,
    trajectories: BTreeMap<u64, Vec<Reading>>,
}

impl Ensemble {
    fn read(reader: impl BufRead) -> Result<Self> {
        let mut result = Self::default();
        let mut lines = reader.lines();
        let first = lines.next().ok_or("missing CSV header")??;
        let header: Vec<_> = first.split(',').collect();
        let column = |key: &str| {
            header
                .iter()
                .position(|&v| v == key)
                .ok_or_else(|| format!("missing {key}"))
        };
        let mut fresh_round = 0;
        let mut invert_round = 0;
        for line in lines {
            let line = line?;
            let fields: Vec<_> = line.split(',').collect();
            if fields.len() != header.len() {
                return Err("wrong CSV width".into());
            }
            let get = |key: &str| -> Result<&str> { Ok(fields[column(key)?]) };
            let number = |key: &str| -> Result<f64> {
                let v = get(key)?.parse::<f64>()?;
                if !v.is_finite() {
                    return Err(format!("non-finite {key}").into());
                }
                Ok(v)
            };
            let bit = |key: &str| -> Result<u8> {
                match get(key)? {
                    "0" => Ok(0),
                    "1" => Ok(1),
                    _ => Err(format!("invalid {key}").into()),
                }
            };
            // Reconstruct the exact protocol from typed fields, never
            // from arbitrary command text in an input file.
            let work = number("response_work")?;
            let scale = get("scale")?.parse::<usize>()?;
            let (k, threshold, dt, warmup) = (
                number("k")?,
                number("threshold")?,
                number("dt")?,
                number("warmup")?,
            );
            if !matches!(scale, 1 | 2)
                || k < 0.
                || work < 0.
                || (work == 0. && bit("primed")? == 1)
                || threshold < 0.01
                || !(0.0..=36000.).contains(&warmup)
            {
                return Err("invalid experiment settings".into());
            }
            let refine = (0..=3)
                .find(|&i| 0.08 / scale as f64 / (1 << i) as f64 == dt)
                .ok_or("unsupported step")?;
            fresh_round = get("fresh_round")?.parse::<usize>()?;
            let mut args = format!("--k {k} --threshold {threshold} --work {work}");
            if fresh_round > 0 {
                args.push_str(&format!(" --fresh {fresh_round}"));
            }
            invert_round = get("invert_round")?.parse::<usize>()?;
            if invert_round > 0 {
                args.push_str(&format!(" --invert {invert_round}"));
            }
            if scale == 2 {
                args.push_str(" --grid");
            }
            args.push_str(&" --refine".repeat(refine));
            if warmup > 0. {
                args.push_str(&format!(" --warmup {warmup}"));
            }
            for (key, flag) in [
                ("right", " --right"),
                ("passive", " --passive"),
                ("primed", " --primed"),
                ("two_stage", " --two-stage"),
            ] {
                if bit(key)? == 1 {
                    args.push_str(flag);
                }
            }
            if result.options.is_empty() {
                result.options = args;
            } else if result.options != args {
                return Err("different conditions in one file".into());
            }
            let seed = get("seed")?.parse::<u64>()?;
            let path = result.trajectories.entry(seed).or_default();
            if get("round")?.parse::<usize>()? != path.len() + 1 {
                return Err("missing, duplicate or disordered round".into());
            }
            let r = Reading {
                sent: bit("probe")? == 1,
                pause: number("pause")?,
                hit: bit("accepted_A")? + 2 * bit("accepted_B")?,
                error: number("energy_error")?,
                input: number("input")?,
                bath: number("to_bath")? - number("from_bath")?,
                thermal: number("thermal")?,
                low: number("min_T")?,
                high: number("max_T")?,
                proposals: get("proposals")?.parse()?,
                rejected: get("rejected")?.parse()?,
                exhausted: get("exhausted")?.parse()?,
            };
            // Early archives predate the gain diagnostic. Leave those
            // entries empty instead of deriving a gain from the output.
            if invert_round > 0 || !get("probe_gain")?.is_empty() {
                let gain = number("probe_gain")?;
                if (gain != 0.) != r.sent || (gain < 0.) != (path.len() + 1 == invert_round) {
                    return Err("probe gain does not match emission".into());
                }
            }
            let prior = if r.pause > 0. || work == 0. {
                0
            } else if let Some(previous) = path.last() {
                previous.hit
            } else {
                2 * bit("primed")?
            };
            let crossed =
                |key: &str| -> Result<u8> { Ok(u8::from(number(key)? > number("threshold")?)) };
            if prior != bit("prior_A")? + 2 * bit("prior_B")?
                || r.hit != crossed("level_A")? + 2 * crossed("level_B")?
                || !(0.0..=36000.).contains(&r.pause)
                || (path.is_empty() && r.pause > 0.)
                || !r.bath.is_finite()
                || r.input < 0.
                || path.last().is_some_and(|p| {
                    r.input < p.input
                        || r.proposals < p.proposals
                        || r.rejected < p.rejected
                        || r.exhausted < p.exhausted
                })
                || r.low <= 0.
                || r.high < r.low
                || r.exhausted > r.rejected
                || r.rejected > r.proposals
            {
                return Err(
                    "invalid feedback, crossing, energy, temperature or proposal counts".into(),
                );
            }
            path.push(r);
        }
        let (&start, first) = result
            .trajectories
            .first_key_value()
            .ok_or("no measurements")?;
        if result
            .trajectories
            .keys()
            .enumerate()
            .any(|(i, seed)| seed - start != i as u64)
        {
            return Err("non-contiguous seed range".into());
        }
        if result.trajectories.values().any(|rows| {
            rows.len() != first.len()
                || rows
                    .iter()
                    .zip(first)
                    .any(|(a, b)| (a.sent, a.pause) != (b.sent, b.pause))
        }) {
            return Err("inconsistent trial lengths or probe schedules".into());
        }
        if fresh_round > 0 && (fresh_round > first.len() || first.iter().any(|r| !r.sent)) {
            return Err("invalid fresh probe".into());
        }
        if invert_round > first.len() {
            return Err("missing inverted probe".into());
        }
        let mut pauses = first.iter().enumerate().filter(|(_, r)| r.pause > 0.);
        if let Some((i, r)) = pauses.next() {
            if pauses.next().is_some() {
                return Err("multiple pauses".into());
            }
            result
                .options
                .push_str(&format!(" --pause {i} {}", r.pause));
        }
        if first.iter().all(|r| !r.sent) && !result.options.contains("--primed") {
            result.options.push_str(" --blank");
        } else if let Some(i) = first.iter().position(|r| !r.sent) {
            if first[i + 1..].iter().any(|r| !r.sent) {
                return Err("multiple missing probes".into());
            }
            result.options.push_str(&format!(" --omit {}", i + 1));
        }
        Ok(result)
    }

    fn open(name: &str) -> Result<Self> {
        Self::read(BufReader::new(File::open(name)?))
    }

    // Split only at actual pauses. A missing probe is part of a trace
    // and interrupts a streak, even if residual light crossed a threshold.
    fn paths(&self, name: &str, out: &mut dyn Write) -> Result<()> {
        for (seed, rows) in &self.trajectories {
            let mut start = 0;
            for end in 1..=rows.len() {
                if end < rows.len() && rows[end].pause == 0. {
                    continue;
                }
                let segment = &rows[start..end];
                let a = alternation(segment);
                let round =
                    |i: Option<usize>| i.map(|i| (start + 1 + i).to_string()).unwrap_or_default();
                let trace: String = segment
                    .iter()
                    .map(|r| {
                        let letters = if r.sent { b".AB*" } else { b"nabd" };
                        letters[r.hit as usize] as char
                    })
                    .collect();
                let last = rows[end - 1];
                // Subtract two observed endpoints within the same segment.
                // Never attribute a preceding pause or warmup to the drive.
                let ratio = if segment.len() > 32 {
                    let base = rows[end - 33];
                    let work = last.input - base.input;
                    (work > 0.).then(|| (last.bath - base.bath) / work)
                } else {
                    None
                };
                let change = segment
                    .windows(2)
                    .map(|p| (p[1].error - p[0].error).abs())
                    .reduce(f64::max);
                let number = |v: Option<f64>| v.map(|v| v.to_string()).unwrap_or_default();
                writeln!(
                    out,
                    "{name},{seed},{},{end},{},{},{},{},{},{trace},{},{},{}",
                    start + 1,
                    segment[0].pause,
                    round(a.first),
                    round(a.first_break),
                    a.longest,
                    a.tail,
                    last.thermal,
                    number(ratio),
                    number(change)
                )?;
                start = end;
            }
        }
        Ok(())
    }

    fn summarize(&self, name: &str, out: &mut dyn Write) -> Result<()> {
        let (&seed, path) = self
            .trajectories
            .first_key_value()
            .ok_or("empty ensemble")?;
        let trials = self.trajectories.len();
        let mut started = 0;
        let mut first = [0; 4];
        let mut restart = [0; 4];
        let mut total = [0; 4];
        let (mut ever, mut by_four, mut alternating, mut longest) = (0, 0, 0, 0);
        let (mut blank, mut phantom) = (0, 0);
        let (mut low, mut high, mut max_error, mut abs_sum) = (f64::INFINITY, 0_f64, 0_f64, 0.);
        let (mut attempts, mut rejected, mut exhausted) = (0_u128, 0_u128, 0_u128);
        for rows in self.trajectories.values() {
            let a = alternation(rows);
            longest = longest.max(a.longest);
            for (i, r) in rows.iter().enumerate() {
                if r.sent {
                    total[r.hit as usize] += 1;
                    if i == 0 {
                        first[r.hit as usize] += 1;
                    }
                    if r.pause > 0. {
                        restart[r.hit as usize] += 1;
                    }
                } else {
                    blank += 1;
                    phantom += usize::from(r.hit != 0);
                }
                max_error = max_error.max(r.error.abs());
                abs_sum += r.error.abs();
                low = low.min(r.low);
                high = high.max(r.high);
            }
            ever += usize::from(a.first.is_some());
            by_four += usize::from(a.first.is_some_and(|i| i < 4));
            alternating += usize::from(a.tail == rows.len() && rows.len() > 1);
            started += usize::from(
                rows.len() >= 4
                    && a.first.is_some_and(|i| {
                        i < 4
                            && a.first_break.is_none()
                            && rows[..i].iter().all(|r| r.sent && r.hit == 0)
                            && rows.iter().all(|r| r.pause == 0.)
                    }),
            );
            let last = rows.last().ok_or("empty trial")?;
            attempts += u128::from(last.proposals);
            rejected += u128::from(last.rejected);
            exhausted += u128::from(last.exhausted);
        }
        let rounds = path.len();
        let mean_error = abs_sum / (trials * rounds) as f64;
        write!(out, "{name},{seed},{trials},{rounds}")?;
        for counts in [first, restart, total] {
            for n in counts {
                write!(out, ",{n}")?;
            }
        }
        if first.iter().sum::<usize>() > 1 {
            let (p, a, b) = wilson(first[1] + first[2], trials);
            write!(out, ",{p:.6},{a:.6},{b:.6}")?;
        } else {
            write!(out, ",,,")?;
        }
        write!(
            out,
            ",{by_four},{ever},{alternating},{started},{longest},{blank},{phantom},{low},{high}"
        )?;
        write!(
            out,
            ",{mean_error},{max_error},{attempts},{rejected},{exhausted}"
        )?;
        writeln!(
            out,
            ",{} --seed {seed} --trials {trials} --rounds {rounds}",
            self.options
        )?;
        Ok(())
    }
}

// Wilson score limits at 95%. A multi-round trajectory contributes only
// one first outcome, regardless of its subsequent autocorrelation.
fn wilson(success: usize, n: usize) -> (f64, f64, f64) {
    let z = 1.959_963_984_540_054;
    let n = n as f64;
    let p = success as f64 / n;
    let center = p + z * z / (2. * n);
    let half = z * ((p * (1. - p) + z * z / (4. * n)) / n).sqrt();
    let denom = 1. + z * z / n;
    (
        p,
        ((center - half) / denom).max(0.),
        ((center + half) / denom).min(1.),
    )
}

// Pair matching seeds at round one. Use the smaller ensemble first.
// For a dark control the difference in residuals subtracts the probe work.
fn paired(a: &Ensemble, b: &Ensemble, out: &mut dyn Write) -> Result<()> {
    let (mut same, mut sum, mut worst) = (0, 0., 0_f64);
    for (seed, rows) in &a.trajectories {
        let left = rows[0];
        let right = b.trajectories.get(seed).ok_or("unmatched seed")?[0];
        same += usize::from(left.hit == right.hit);
        let difference = (left.error - right.error).abs();
        sum += difference;
        worst = worst.max(difference);
    }
    let n = a.trajectories.len();
    writeln!(
        out,
        "pairs,same_outcome,mean_abs_error_difference,max_abs_error_difference"
    )?;
    writeln!(out, "{n},{same},{},{worst}", sum / n as f64)?;
    Ok(())
}

const HEADER: &str = concat!(
    "name,first_seed,trials,rounds,first_none,first_A,first_B,first_both,",
    "restart_none,restart_A,restart_B,restart_both,none,A,B,both,",
    "first_single,lower_95,upper_95,single_by_four,ever_single,fully_alternating,started_and_alternated,longest_alternation,",
    "silent_windows,silent_hits,min_T,max_T,mean_abs_error,max_abs_error,proposals,rejected,exhausted,arguments"
);

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    if args.first().is_some_and(|a| a == "--pair") && args.len() == 3 {
        paired(
            &Ensemble::open(&args[1])?,
            &Ensemble::open(&args[2])?,
            &mut out,
        )?;
    } else {
        let traces = args.first().is_some_and(|a| a == "--paths");
        let files = &args[usize::from(traces)..];
        if files.is_empty() || files[0].starts_with("--") {
            return Err(
                "fluctuation_summary [--paths] FILE.csv ... | --pair SMALL.csv LARGE.csv".into(),
            );
        }
        writeln!(out, "{}", if traces { PATH_HEADER } else { HEADER })?;
        for file in files {
            let label = Path::new(&file)
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| !s.contains([',', '\n', '\r']))
                .ok_or("invalid CSV filename")?;
            let data = Ensemble::open(file)?;
            if traces {
                data.paths(label, &mut out)?;
            } else {
                data.summarize(label, &mut out)?;
            }
        }
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(hit: u8) -> Reading {
        Reading {
            sent: true,
            hit,
            low: 0.9,
            high: 1.1,
            ..Default::default()
        }
    }

    #[test]
    fn first_probe_intervals_exclude_repeats_blanks_and_restarts() {
        let mut data = Ensemble::default();
        for (i, hit) in [0, 1, 2, 3].into_iter().enumerate() {
            data.trajectories.insert(
                i as u64,
                vec![
                    r(hit),
                    r(2),
                    Reading { pause: 8., ..r(1) },
                    Reading {
                        sent: false,
                        ..r(2)
                    },
                ],
            );
        }
        let mut out = Vec::new();
        data.summarize("case", &mut out).unwrap();
        let line = String::from_utf8(out).unwrap();
        let fields: Vec<_> = line.trim().split(',').collect();
        assert_eq!(fields.len(), HEADER.split(',').count());
        let get = |name| fields[HEADER.split(',').position(|col| col == name).unwrap()];
        assert_eq!(get("first_single"), "0.500000");
        assert_eq!(get("lower_95"), "0.150039");
        assert_eq!(get("upper_95"), "0.849961");
        assert_eq!(get("restart_A"), "4");
        assert_eq!(get("silent_hits"), "4");
        assert_eq!(get("fully_alternating"), "0");
        assert_eq!(get("longest_alternation"), "2");
        assert_eq!(get("ever_single"), "4");
    }

    #[test]
    fn count_clean_starts_separately_from_intermittent_hits() {
        let mut data = Ensemble::default();
        for (i, seq) in [
            [1, 2, 1, 2, 1],
            [0, 0, 0, 2, 1],
            [0, 0, 0, 0, 1],
            [0, 1, 1, 2, 1],
            [3, 2, 1, 2, 1],
            [0, 1, 2, 0, 1],
        ]
        .into_iter()
        .enumerate()
        {
            data.trajectories
                .insert(i as u64, seq.into_iter().map(r).collect());
        }
        let mut out = Vec::new();
        data.summarize("activation", &mut out).unwrap();
        let line = String::from_utf8(out).unwrap();
        let row: BTreeMap<_, _> = HEADER.split(',').zip(line.trim().split(',')).collect();
        assert_eq!(row["started_and_alternated"], "2");
        assert_eq!(row["fully_alternating"], "1");
        assert_eq!(row["ever_single"], "6");
        assert_eq!(row["single_by_four"], "5");
    }

    #[test]
    fn traces_preserve_initial_duplicates_breaks_pauses_and_omitted_probes() {
        let mut e = Ensemble::default();
        e.trajectories.insert(
            12,
            vec![
                r(0),
                r(3),
                r(3),
                r(1),
                r(2),
                r(2),
                r(1),
                Reading {
                    pause: 720.,
                    ..r(2)
                },
                r(1),
                Reading {
                    sent: false,
                    ..r(0)
                },
                Reading {
                    sent: false,
                    ..r(3)
                },
                r(2),
                r(1),
                r(2),
            ],
        );
        let mut out = Vec::new();
        e.paths("case", &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(
            text,
            "case,12,1,7,0,4,6,2,2,.**ABBA,0,,0\ncase,12,8,14,720,8,10,3,3,BAndBAB,0,,0\n"
        );
        for line in text.lines() {
            assert_eq!(line.split(',').count(), PATH_HEADER.split(',').count());
        }
    }

    #[test]
    fn tail_heat_ratio_uses_two_endpoints_and_does_not_span_a_pause() {
        let mut e = Ensemble::default();
        e.trajectories.insert(
            1,
            (0..65)
                .map(|i| Reading {
                    input: 2. * i as f64,
                    bath: if i < 32 { 0. } else { 500. + i as f64 },
                    pause: if i == 32 { 720. } else { 0. },
                    ..r(1 + (i % 2) as u8)
                })
                .collect(),
        );
        let mut out = Vec::new();
        e.paths("case", &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        let rows: Vec<BTreeMap<_, _>> = text
            .lines()
            .map(|line| PATH_HEADER.split(',').zip(line.split(',')).collect())
            .collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["tail32_net_over_work"], "");
        assert_eq!(rows[1]["tail32_net_over_work"], "0.5");
        assert_eq!(rows[1]["first_single_round"], "33");
        assert_eq!(rows[1]["first_break"], "");
        assert_eq!(rows[1]["alternating_tail"], "33");
    }

    #[test]
    fn catch_partial_or_inconsistent_measurements() {
        let head="k,right,passive,scale,dt,threshold,warmup,primed,two_stage,seed,round,probe,pause,accepted_A,accepted_B,energy_error,min_T,max_T,proposals,rejected,exhausted,prior_A,prior_B,level_A,level_B,response_work,input,to_bath,from_bath,thermal,invert_round,probe_gain,fresh_round";
        let first =
            "1e-4,0,0,1,0.08,0.18,0,0,1,42,1,1,0,1,0,2e-6,0.9,1.1,1000,2,1,0,0,0.19,0.18,0.24,0.00017,0.001,0.002,0.01,0,0.007,0";
        let next =
            "1e-4,0,0,1,0.08,0.18,0,0,1,42,2,1,0,0,1,3e-6,0.9,1.1,2000,3,1,1,0,0.14,0.19,0.24,0.24034,0.01,0.02,0.1,0,0.007,0";
        let read = |s: &str| Ensemble::read(s.as_bytes());
        let sample = format!("{head}\n{first}\n{next}\n");
        let without_bursts = sample
            .replace(",0.24,", ",0,")
            .replace(",0.24034", ",0.00034");
        assert!(read(&without_bursts).is_err());
        assert!(read(&without_bursts.replace(",3,1,1,0,0.14", ",3,1,0,0,0.14")).is_ok());
        let with_fresh = |i| {
            format!(
                "{head}\n{}{i}\n{}{i}\n",
                &first[..first.len() - 1],
                &next[..next.len() - 1]
            )
        };
        assert!(read(&with_fresh(2)).unwrap().options.contains("--fresh 2"));
        assert!(read(&with_fresh(3)).is_err());
        let inverted = sample
            .replace("0,0.007,0", "2,0.007,0")
            .replace("0.1,2,0.007,0", "0.1,2,-0.007,0");
        assert!(read(&inverted).unwrap().options.contains("--invert 2"));
        assert!(read(&sample.replace("0.007", "")).is_ok());
        assert!(read(&inverted.replace("-0.007", "0.007")).is_err());
        let data = read(&sample).unwrap();
        let mut out = Vec::new();
        data.summarize("a", &mut out).unwrap();
        assert!(String::from_utf8(out).unwrap().trim().ends_with(
            "--k 0.0001 --threshold 0.18 --work 0.24 --two-stage --seed 42 --trials 1 --rounds 2"
        ));
        for bad in [
            format!("{head}\n{next}"),
            format!("{sample}{first}"),
            sample.replace("0.14", "0.2"),
            sample.replace("2e-6", "NaN"),
            sample.replace("0.9", "-0.1"),
            sample.replace("3,1,1,0", "3,1,0,1"),
            sample.replace("2000,3,1", "2000,3,5"),
            sample.replace("2000,3,1", "900,3,1"),
            sample.replace("0.24034", "0.0001"),
            sample.replace("42,2", "42,3"),
        ] {
            assert!(read(&bad).is_err(), "{bad}");
        }
    }
}
