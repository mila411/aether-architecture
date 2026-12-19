//! A quick laboratory summary of the saved measurements. No simulation
//! code, fitted constants or network access. Accepts the unquoted CSV
//! emitted by matter_lab pair {control,horizon,rim,modes,gauge,wave,stability}.
use std::collections::BTreeMap;
use std::io::{self, Read, Write};

type Row<'a> = BTreeMap<&'a str, &'a str>;
type Result<T> = std::result::Result<T, &'static str>;

fn number(r: &Row<'_>, key: &str) -> Result<f64> {
    r.get(key)
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|x| x.is_finite())
        .ok_or("missing or non-finite measurement")
}

fn initial_energy(rows: &[Row<'_>]) -> Result<f64> {
    let value = number(&rows[0], "energy")?;
    if number(&rows[0], "time")? != 0. || value <= 0. {
        return Err("expected initial energy at time zero");
    }
    Ok(value)
}

fn horizon(id: &str, rows: &[Row<'_>]) -> Result<String> {
    let e0 = initial_energy(rows)?;
    let mut bins = String::new();
    for [lo, hi] in [
        [96, 224],
        [224, 320],
        [320, 640],
        [640, 1024],
        [1024, 2048],
        [2048, 4096],
    ] {
        let mut n = 0.;
        let (mut q, mut sum, mut sum2) = (0., 0., 0.);
        let mut fraction = None;
        for r in rows {
            let t = number(r, "time")?;
            if t == hi as f64 {
                fraction = Some(number(r, "energy_r10")? / e0);
            }
            if t < lo as f64
                || t >= hi as f64
                || r.get("censored") != Some(&"false")
                || r.get("extremum") != Some(&"true")
            {
                continue;
            }
            n += 1.;
            q += number(r, "q_right_r10")?.abs();
            let length = number(r, "spin_length_r10")?;
            sum += length;
            sum2 += length * length;
        }
        // A partial bin is never printed as a complete interval.
        if let Some(e) = fraction.filter(|_| n > 0.) {
            let mean = sum / n;
            let sd = (sum2 / n - mean * mean).max(0.).sqrt();
            bins.push_str(&format!(
                "{id},{lo},{hi},{n},{:.6},{mean:.6},{sd:.6},{e:.6}\n",
                q / n
            ));
        }
    }
    Ok(bins)
}

fn rim(id: &str, rows: &[Row<'_>]) -> Result<String> {
    let e0 = initial_energy(rows)?;
    let (mut count, mut last, mut local, mut split, mut error) = (0., 0., 0., 0., 0_f64);
    for r in rows {
        let t = number(r, "time")?;
        let flips = number(r, "swaps")?;
        count += flips;
        if flips > 0. {
            last = t;
        }
        if number(r, "max_spin_r10")? >= 0.1 {
            local = t;
        }
        if number(r, "split_samples")? > 0. {
            split = t;
        }
        let booked = number(r, "energy")? + number(r, "work_out")?;
        error = error.max((booked / e0 - 1.).abs());
    }
    let r = rows.last().unwrap();
    Ok(format!(
        "{id},{},{count},{last},{local},{split},{:.7},{error:.7}\n",
        number(r, "time")?,
        number(r, "energy_r10")? / e0
    ))
}

fn modes(id: &str, rows: &[Row<'_>]) -> Result<String> {
    let (mut n, mut err, mut worst) = (0, 0., 0_f64);
    let mut totals = [0.; 3];
    for r in rows {
        for (sum, key) in totals
            .iter_mut()
            .zip(["swaps", "swaps_half", "swaps_tenth"])
        {
            *sum += number(r, key)?;
        }
        // Exclude the first window (formation), and weak windows. Use
        // the same amplitude criterion as the rim measurement.
        if number(r, "time")? <= 512. || number(r, "peak_q_r10")? < 1. {
            continue;
        }
        let beat = (number(r, "f_x")? - number(r, "f_y")?).abs();
        let deviation = (beat - number(r, "f_q")?).abs();
        err += deviation;
        worst = worst.max(deviation);
        n += 1;
    }
    let errors = if n > 0 {
        format!("{:.8},{worst:.8}", err / n as f64)
    } else {
        ",".to_string()
    };
    let [a, b, c] = totals;
    Ok(format!("{id},{n},{errors},{a},{b},{c}\n"))
}

fn marks(id: &str, rows: &[Row<'_>]) -> Result<String> {
    let (mut back, mut lost, mut cutoff, mut short, mut outbound) = (0, 0, 0, 0, 0);
    let (mut lo, mut hi) = (f64::INFINITY, 0_f64);
    for r in rows {
        if r.get("out_turns").is_some_and(|s| !s.is_empty()) {
            number(r, "out_turns")?;
            outbound += 1;
        }
        match r.get("result").copied() {
            Some("returned") => {
                let t = number(r, "return_turns")?;
                lo = lo.min(t);
                hi = hi.max(t);
                back += 1;
            }
            Some("lost" | "no_trigger" | "no_reply") => lost += 1,
            Some("cutoff") => cutoff += 1,
            Some("short") => short += 1,
            Some("absent") => (),
            _ => return Err("unknown launch result"),
        }
    }
    let range = if back == 0 {
        ",".into()
    } else {
        format!("{lo:.7},{hi:.7}")
    };
    let out = if rows[0].contains_key("out_turns") {
        outbound.to_string()
    } else {
        String::new()
    };
    Ok(format!(
        "{id},{},{out},{back},{lost},{cutoff},{short},{range}\n",
        back + lost + cutoff
    ))
}

// Also count raw sign changes. In dispersing fields these can be more
// frequent than in a localized field even when the amplitude is tiny.
fn control(id: &str, rows: &[Row<'_>]) -> Result<String> {
    let mut result = String::new();
    for prefix in ["", "independent_"] {
        let key = format!("{prefix}q_right_r10");
        let mut signs = [0.; 3];
        let mut changes = [0; 3];
        for r in rows {
            let q = number(r, &key)?;
            for (i, limit) in [0., 0.1, 1.].into_iter().enumerate() {
                if q != 0. && q.abs() >= limit {
                    changes[i] += usize::from(signs[i] * q < 0.);
                    signs[i] = q;
                }
            }
        }
        let label = if prefix.is_empty() {
            "together"
        } else {
            "independent"
        };
        let last = rows.last().unwrap();
        let fraction = number(
            last,
            if prefix.is_empty() {
                "energy_fraction_r10"
            } else {
                "independent_fraction_r10"
            },
        )?;
        let [any, weak, strong] = changes;
        result.push_str(&format!(
            "{id},{label},{any},{weak},{strong},{fraction:.8}\n"
        ));
    }
    Ok(result)
}

fn stability(id: &str, rows: &[Row<'_>]) -> Result<String> {
    let (mut sign, mut count) = (0., 0);
    for r in rows {
        let x = number(r, "oriented_length")?;
        if x.abs() > 2. && number(r, "q_negative")? < -4. && number(r, "q_positive")? > 4. {
            if sign * x < 0. {
                count += 1;
            }
            sign = x.signum();
        }
    }
    Ok(format!("{id},{count}\n"))
}

type Report = fn(&str, &[Row<'_>]) -> Result<String>;

fn summarize(text: &str) -> Result<String> {
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or("missing header")?
        .split(',')
        .collect::<Vec<_>>();
    let (group, suffix, output): (&str, &str, Report) = if header.contains(&"f_x") {
        (
            "",
            "windows,mean_abs_error,max_abs_error,swaps_1,swaps_05,swaps_01",
            modes,
        )
    } else if header.contains(&"work_out") {
        (",rim","end,swaps,last_swap_bin,last_mark_bin,last_split_bin,energy_fraction_r10,max_budget_error",rim)
    } else if header.contains(&"independent_q_right_r10") {
        (
            ",beta",
            "history,raw_changes,swaps_01,swaps_1,final_fraction_r10",
            control,
        )
    } else if header.contains(&"q_right_r10") {
        (
            "",
            "from,until,complete,mean_abs_q,mean_length,sd_length,energy_fraction_at_end",
            horizon,
        )
    } else if header.contains(&"oriented_length") {
        (",phase_degrees,bias,axis_degrees", "exchanges", stability)
    } else if header.contains(&"return_turns") {
        let keys = if header.contains(&"trigger") {
            ",case,mark,end,threshold,coupling,tip,trigger"
        } else {
            ",case,mark,end,threshold"
        };
        (
            keys,
            "launched,outbound,returned,interrupted,cutoff,short_windows,min_turns,max_turns",
            marks,
        )
    } else {
        return Err("expected pair control, horizon, rim, modes, gauge, wave or stability CSV");
    };
    let keys = format!("cells_per_unit,steps_per_unit,span{group}");
    let mut groups = BTreeMap::<String, Vec<Row>>::new();
    for line in lines {
        let fields = line.split(',').collect::<Vec<_>>();
        if fields.len() != header.len() {
            return Err("wrong number of fields");
        }
        let row = header.iter().copied().zip(fields).collect::<Row>();
        if row.len() != header.len() {
            return Err("duplicate header");
        }
        let id = keys
            .split(',')
            .map(|k| row.get(k).copied().ok_or("missing group column"))
            .collect::<Result<Vec<_>>>()?
            .join(",");
        groups.entry(id).or_default().push(row);
    }
    if groups.is_empty() {
        return Err("no measurements");
    }
    let mut summary = format!("{keys},{suffix}\n");
    for (id, rows) in groups {
        summary.push_str(&output(&id, &rows)?);
    }
    Ok(summary)
}

fn main() -> Result<()> {
    let mut text = String::new();
    io::stdin()
        .read_to_string(&mut text)
        .map_err(|_| "cannot read CSV")?;
    let output = summarize(&text)?;
    match io::stdout().lock().write_all(output.as_bytes()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(_) => Err("cannot write summary"),
    }
}

#[test]
fn malformed_or_missing_turns_are_never_zero_length() {
    let header = "cells_per_unit,steps_per_unit,span,case,mark,end,threshold,result,return_turns";
    let read = |s: &str| summarize(&format!("{header}\n2,8,128,far,peak,224,0.1,{s}"));
    assert!(read("cutoff,").unwrap().ends_with(",1,,0,0,1,0,,\n"));
    assert!(read("returned,").is_err());
    assert!(read("returned,NaN").is_err());
    assert!(read("lost").is_err());
}

#[test]
fn incomplete_swings_are_excluded_from_the_average() {
    let csv = "cells_per_unit,steps_per_unit,span,time,censored,extremum,q_right_r10,spin_length_r10,energy,energy_r10\n\
        2,8,128,0,true,false,10,10,30,29\n\
        2,8,128,100,false,true,-8,6,,\n\
        2,8,128,112,false,false,2,4,,\n\
        2,8,128,160,true,true,3,1,,\n\
        2,8,128,224,true,false,2,4,30,15\n";
    let summary = summarize(csv).unwrap();
    assert_eq!(
        summary.lines().nth(1),
        Some("2,8,128,96,224,1,8.000000,6.000000,0.000000,0.500000")
    );
}
