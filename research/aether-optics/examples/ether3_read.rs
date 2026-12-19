//! Small, offline reductions of the archived unquoted CSV tables.
//! Read a two-mesh birth survey, optical traces or a pair of illumination
//! experiments on standard input. See --help for the baseline table.
//! A readback trace contains a separate measurement without the second pulse.
//! A partial group must never silently count as a negative observation.
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Read},
};

type Result<T> = std::result::Result<T, &'static str>;
type Row<'a> = BTreeMap<&'a str, &'a str>;

fn parse(s: &str) -> Result<Vec<Row<'_>>> {
    let mut lines = s.lines();
    let header: Vec<_> = lines
        .next()
        .ok_or("expected a header")?
        .split(',')
        .collect();
    if header.iter().collect::<BTreeSet<_>>().len() != header.len() || header.contains(&"") {
        return Err("invalid header");
    }
    lines
        .map(|line| {
            let parts = line.split(',');
            if parts.clone().count() != header.len() {
                return Err("inconsistent row width");
            }
            Ok(header.iter().copied().zip(parts).collect())
        })
        .collect()
}

fn col<'a>(row: &Row<'a>, name: &str) -> Result<&'a str> {
    row.get(name).copied().ok_or("missing column")
}
fn number(row: &Row<'_>, name: &str) -> Result<f64> {
    col(row, name)?
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or("missing or nonfinite number")
}
fn integer(row: &Row<'_>, name: &str) -> Result<usize> {
    col(row, name)?.parse().map_err(|_| "bad count")
}

// Only count snapshots where both splits and both mesh sizes agree.
// A nonzero wrapping number makes Euclidean linking indeterminate.
fn signature(r: &Row<'_>) -> Result<Option<(usize, i32, usize, usize)>> {
    if col(r, "agreement")? != "yes" || integer(r, "wrapping")? != 0 {
        return Ok(None);
    }
    for k in ["loops", "wrapping", "link", "abs_link", "fox3"] {
        if col(r, k)? != col(r, &format!("alt_{k}"))? {
            return Err("inconsistent agreement flag");
        }
    }
    Ok(Some((
        integer(r, "loops")?,
        col(r, "link")?.parse().map_err(|_| "bad signed link")?,
        integer(r, "abs_link")?,
        integer(r, "fox3")?,
    )))
}

// Weaker, distinct question. Even if the two decompositions disagree
// about the count or linking, do both find at least one closed curve?
fn present(r: &Row<'_>) -> Result<Option<bool>> {
    match col(r, "agreement")? {
        "unresolved" => return Ok(None),
        "yes" | "no" => {}
        _ => return Err("unknown agreement flag"),
    }
    if integer(r, "wrapping")? != 0 || integer(r, "alt_wrapping")? != 0 {
        return Ok(None);
    }
    let a = integer(r, "loops")? > 0;
    let b = integer(r, "alt_loops")? > 0;
    Ok((a == b).then_some(a))
}

fn births(rows: &[Row<'_>]) -> Result<String> {
    let mut groups = BTreeMap::new();
    for r in rows {
        let key = (
            col(r, "case")?,
            col(r, "beta")?,
            col(r, "strength")?,
            integer(r, "seed")?,
        );
        let sides = groups.entry(key).or_insert_with(|| [[None; 25]; 2]);
        let k = match integer(r, "side")? {
            48 => 0,
            72 => 1,
            _ => return Err("expected the two survey meshes"),
        };
        let t = number(r, "time")? * 4.;
        if !(0.0..=24.).contains(&t) || t.fract() != 0. {
            return Err("unexpected sample time");
        }
        if sides[k][t as usize].replace(r).is_some() {
            return Err("duplicate snapshot");
        }
    }
    let mut out = String::from(
        "case,beta,strength,seed,matched,disputed,with_loops,with_links,with_fox3,link_times,present_all,disputed_presence\n",
    );
    for ((case, beta, strength, seed), [a, b]) in groups {
        let (mut matched, mut loops, mut coloured) = (0, 0, 0);
        let mut links = Vec::new();
        let (mut present_all, mut disputed_presence) = (0, 0);
        for (tick, (a, b)) in a.iter().zip(b).enumerate() {
            let a = a.ok_or("missing coarse snapshot")?;
            let b = b.ok_or("missing fine snapshot")?;
            let left = signature(a)?;
            let right = signature(b)?;
            match (present(a)?, present(b)?) {
                (Some(true), Some(true)) => present_all += 1,
                (Some(false), Some(false)) => {}
                _ => disputed_presence += 1,
            }
            if tick == 0 && (left != Some((0, 0, 0, 0)) || left != right) {
                return Err("expected a regular initial field");
            }
            if let Some((n, _, abs, fox)) = left.filter(|_| left == right) {
                matched += 1;
                if n > 0 {
                    loops += 1;
                }
                if abs > 0 {
                    links.push((tick as f64 / 4.).to_string());
                }
                if fox > 0 {
                    coloured += 1;
                }
            }
        }
        out.push_str(&format!(
            "{case},{beta},{strength},{seed},{matched},{},{loops},{},{coloured},{},{present_all},{disputed_presence}\n",
            25 - matched,
            links.len(),
            links.join(" ")
        ));
    }
    Ok(out)
}

fn relative(a: &[f64], b: &[f64]) -> Result<f64> {
    if a.len() != b.len() {
        return Err("unequal trace lengths");
    }
    let norm = a.iter().map(|v| v * v).sum::<f64>();
    let diff = a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>();
    let value = (diff / norm).sqrt();
    value
        .is_finite()
        .then_some(value)
        .ok_or("invalid reference trace")
}

fn optical(rows: &[Row<'_>]) -> Result<String> {
    let mut groups = BTreeMap::new();
    for r in rows {
        let key = (
            integer(r, "side")?,
            integer(r, "launch")?,
            col(r, "coupling")?,
            col(r, "epsilon")?,
            integer(r, "ticks")?,
        );
        let traces = groups.entry(key).or_insert_with(BTreeMap::new);
        let trace = traces.entry(col(r, "case")?).or_insert_with(Vec::new);
        if key.4 == 0 || (number(r, "elapsed")? - trace.len() as f64 / key.4 as f64).abs() > 1e-9 {
            return Err("missing or out of order time");
        }
        trace.push([number(r, "plus")?, number(r, "minus")?, number(r, "mid")?]);
    }
    let memory = matches!(
        col(rows.first().ok_or("no data")?, "case")?,
        "all" | "angular"
    );
    let mut out = if memory {
        String::from("side,width,launch,coupling,epsilon,angular,other_side,mid\n")
    } else {
        String::from(
            "side,width,launch,coupling,epsilon,reverse,mid,mirror,erased,conjugate,uniform\n",
        )
    };
    for ((n, t, g, e, ticks), traces) in groups {
        // All optical trials use dt = h/4.
        let width = 4. * n as f64 / ticks as f64;
        if ticks
            .checked_mul(9)
            .and_then(|v| v.checked_add(1))
            .is_none()
            || traces.values().any(|v| v.len() != 9 * ticks + 1)
        {
            return Err("incomplete signal");
        }
        let trace = |name: &str, k: usize| -> Result<Vec<f64>> {
            Ok(traces
                .get(name)
                .ok_or("missing trace")?
                .iter()
                .map(|v| v[k])
                .collect())
        };
        if memory {
            let contrast = |k| relative(&trace("all", k)?, &trace("angular", k)?);
            out.push_str(&format!(
                "{n},{width},{t},{g},{e},{:.9e},{:.9e},{:.9e}\n",
                contrast(0)?,
                contrast(1)?,
                contrast(2)?
            ));
            continue;
        }
        let delta = |k, name: &str, l| -> Result<String> {
            Ok(format!(
                "{:.9e}",
                relative(&trace("linked", k)?, &trace(name, l)?)?
            ))
        };
        let optional = |name: &str| -> Result<String> {
            if traces.contains_key(name) {
                delta(0, name, 0)
            } else {
                Ok(String::new())
            }
        };
        out.push_str(&format!(
            "{n},{width},{t},{g},{e},{},{},{},{},{},{}\n",
            delta(0, "reversed", 0)?,
            delta(2, "reversed", 2)?,
            delta(0, "reversed", 1)?,
            delta(0, "erased", 0)?,
            optional("conjugate")?,
            optional("uniform")?
        ));
    }
    Ok(out)
}

fn readback(rows: &[Row<'_>]) -> Result<String> {
    let mut groups = BTreeMap::new();
    for r in rows {
        let key = (
            integer(r, "side")?,
            col(r, "width")?,
            integer(r, "ticks")?,
            col(r, "coupling")?,
            col(r, "epsilon")?,
            col(r, "probe")?,
        );
        let data = groups.entry(key).or_insert_with(Vec::new);
        if key.2 == 0 || (number(r, "elapsed")? - data.len() as f64 / key.2 as f64).abs() > 1e-9 {
            return Err("missing or out of order time");
        }
        data.push([
            number(r, "reference")?,
            number(r, "full")?,
            number(r, "planar")?,
            number(r, "no_probe")?,
        ]);
    }
    let mut out =
        String::from("side,width,ticks,coupling,epsilon,probe,full,planar,peak_without_probe\n");
    for ((n, w, ticks, g, e, p), data) in groups {
        if ticks.checked_mul(8).and_then(|x| x.checked_add(1)) != Some(data.len()) {
            return Err("incomplete readback");
        }
        let series = |idx: usize| data.iter().map(|d| d[idx]).collect::<Vec<_>>();
        let base = series(0);
        let full = relative(&base, &series(1))?;
        let planar = relative(&base, &series(2))?;
        let peak = data.iter().map(|d| d[3].abs()).fold(0., f64::max);
        out.push_str(&format!(
            "{n},{w},{ticks},{g},{e},{p},{full:.9e},{planar:.9e},{peak:.9e}\n"
        ));
    }
    Ok(out)
}

fn illumination(rows: &[Row<'_>], baseline: &[Row<'_>]) -> Result<String> {
    // The uniform calculation uses a small periodic tile. The side
    // and width columns identify the illuminated volume to compare.
    fn key<'a>(r: &Row<'a>) -> Result<(usize, &'a str, usize)> {
        Ok((integer(r, "side")?, col(r, "width")?, integer(r, "ticks")?))
    }
    fn next(r: &Row<'_>, len: usize) -> Result<()> {
        if len > 16 || number(r, "time")? != len as f64 / 2. {
            return Err("expected samples every half unit from 0 through 8");
        }
        Ok(())
    }
    let mut density = BTreeMap::new();
    for r in baseline {
        let trace = density.entry(key(r)?).or_insert_with(Vec::new);
        next(r, trace.len())?;
        trace.push(number(r, "density")?);
    }
    let mut trials = BTreeMap::new();
    for r in rows {
        let index = match col(r, "parity")? {
            "even" => 0,
            "odd" => 1,
            _ => return Err("unknown optical parity"),
        };
        let group = (
            key(r)?,
            col(r, "background")?,
            col(r, "coupling")?,
            col(r, "epsilon")?,
        );
        let pair = trials
            .entry(group)
            .or_insert_with(|| [Vec::new(), Vec::new()]);
        next(r, pair[index].len())?;
        pair[index].push(r);
    }
    let mut out=String::from("side,width,ticks,background,coupling,epsilon,parity,spin_l2_final,spin_floor,centre_change,max_transfer_error,peak_signal,energy_drift_over_input\n");
    for ((mesh, bg, g, e), pair) in trials {
        let (n, w, ticks) = mesh;
        let base = density.get(&mesh).ok_or("missing background calibration")?;
        if base.len() != 17 || pair.iter().any(|trace| trace.len() != 17) {
            return Err("incomplete illumination or calibration");
        }
        for (a, b) in pair[0].iter().zip(&pair[1]) {
            if number(a, "spin_l2")? != number(b, "spin_l2")? {
                return Err("inconsistent pair contrast");
            }
        }
        let input = number(pair[0][0], "light")?;
        if input <= 0. || input != number(pair[1][0], "light")? {
            return Err("expected equal positive inputs");
        }
        let factor = match bg {
            "rotating" => number(pair[0][0], "width")?.powi(3),
            "rest" => 0.,
            _ => return Err("unknown background"),
        };
        for trace in pair {
            let parity = col(trace[0], "parity")?;
            let start = number(trace[0], "centre_spin")?;
            let energy = |i: usize| -> Result<f64> {
                Ok(number(trace[i], "internal")? + number(trace[i], "light")? - factor * base[i])
            };
            let initial = energy(0)?;
            let (mut error, mut peak, mut drift) = (0_f64, 0_f64, 0_f64);
            let mut floor = f64::INFINITY;
            for (i, r) in trace.iter().enumerate() {
                let incoming =
                    number(r, "transfer_x")? + number(r, "transfer_y")? + number(r, "transfer_z")?;
                error = error.max((number(r, "centre_spin")? - start - incoming).abs());
                peak = peak.max(number(r, "peak_signal")?);
                drift = drift.max((energy(i)? - initial).abs() / input);
                floor = floor.min(number(r, "spin_lower_bound")?);
            }
            let change = number(trace[16], "centre_spin")? - start;
            let contrast = number(trace[16], "spin_l2")?;
            if ![factor, initial, error, drift, change]
                .iter()
                .all(|f| f.is_finite())
            {
                return Err("nonfinite illumination result");
            }
            out.push_str(&format!("{n},{w},{ticks},{bg},{g},{e},{parity},{contrast:.9e},{floor:.9e},{change:.9e},{error:.9e},{peak:.9e},{drift:.9e}\n"));
        }
    }
    Ok(out)
}

const HELP: &str = "Usage: ether3_read [--baseline FILE] < TABLE.csv
Read a two-mesh birth survey (birth, offset, radial) or an optical
record (light, memory, readback). For illumination and spin transport:
  ether3_read --baseline docs/records/ether3_baseline.csv < docs/records/ether3_flash.csv";

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let baseline = match args.next() {
        None => None,
        Some(arg) if arg == "--help" || arg == "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        Some(arg) if arg == "--baseline" => {
            let path = args.next().ok_or(HELP)?;
            if args.next().is_some() {
                return Err(HELP);
            }
            Some(std::fs::read_to_string(path).map_err(|_| "cannot read background calibration")?)
        }
        _ => return Err(HELP),
    };
    let mut s = String::new();
    io::stdin()
        .read_to_string(&mut s)
        .map_err(|_| "cannot read measurements")?;
    let rows = parse(&s)?;
    let first = rows.first().ok_or("no data")?;
    if let Some(data) = baseline {
        print!("{}", illumination(&rows, &parse(&data)?)?);
    } else if first.contains_key("transfer_x") {
        return Err(HELP);
    } else if first.contains_key("no_probe") {
        print!("{}", readback(&rows)?);
    } else if first.contains_key("incident") {
        print!("{}", optical(&rows)?);
    } else if matches!(
        col(first, "case")?,
        "packet" | "compensated" | "inward" | "outward"
    ) {
        print!("{}", births(&rows)?);
    } else {
        return Err("expected a two-mesh birth survey or an optical trace table");
    }
    Ok(())
}

#[test]
fn partial_or_ambiguous_tables_fail() {
    assert!(parse("case,case\npacket,linked\n").is_err());
    assert!(parse("time,seed\n0\n").is_err());
    let data = parse("case,side,time,seed,beta,strength\npacket,48,0,1,0.5,1\n").unwrap();
    assert!(births(&data).is_err());
    assert!(relative(&[0.], &[0.]).is_err());
    assert_eq!(relative(&[1., -2.], &[-1., 2.]), Ok(2.));
}

#[test]
fn a_disputed_snapshot_does_not_turn_into_a_negative_or_a_link() {
    let mut s=String::from("case,side,beta,strength,seed,time,agreement,loops,wrapping,link,abs_link,fox3,alt_loops,alt_wrapping,alt_link,alt_abs_link,alt_fox3\n");
    for n in [48, 72] {
        for i in 0..25 {
            let t = i as f64 / 4.;
            let data = match (i, n) {
                (1, _) => "yes,2,0,-1,1,0,2,0,-1,1,0",
                (2, 48) => "no,2,0,1,1,0,1,0,0,0,0",
                (3, 72) => "yes,1,0,0,0,0,1,0,0,0,0",
                (4, 48) => "yes,1,0,0,0,0,1,0,0,0,0",
                (4, 72) => "no,1,0,0,0,0,2,0,0,0,0",
                _ => "yes,0,0,0,0,0,0,0,0,0,0",
            };
            s.push_str(&format!("packet,{n},0.5,1,0,{t},{data}\n"));
        }
    }
    let out = births(&parse(&s).unwrap()).unwrap();
    assert_eq!(
        out.lines().nth(1),
        Some("packet,0.5,1,0,22,3,1,1,0,0.25,2,2")
    );
    s.push_str("packet,72,0.5,1,0,6,yes,0,0,0,0,0,0,0,0,0,0\n");
    assert!(births(&parse(&s).unwrap()).is_err());
}

#[test]
fn a_mirror_pair_gives_zero_cross_side_residual() {
    let mut s = String::from("side,launch,coupling,epsilon,ticks,case,elapsed,plus,minus,mid\n");
    for (name, values) in [
        ("linked", "1,2,3"),
        ("reversed", "2,1,3"),
        ("erased", "2,2,2"),
    ] {
        for tick in 0..=9 {
            s.push_str(&format!("6,0,0.2,0.01,1,{name},{tick},{values}\n"));
        }
    }
    let out = optical(&parse(&s).unwrap()).unwrap();
    let row = out.lines().nth(1).unwrap().split(',').collect::<Vec<_>>();
    assert_eq!(
        (row[1], row[5], row[6], row[7]),
        ("24", "1.000000000e0", "0.000000000e0", "0.000000000e0")
    );
    let broken = s.replace("linked,3,", "linked,4,");
    assert!(optical(&parse(&broken).unwrap()).is_err());
}

#[test]
fn a_quiet_control_is_measured_separately_from_the_probe() {
    let mut s = String::from(
        "side,width,ticks,coupling,epsilon,probe,elapsed,reference,full,planar,no_probe\n",
    );
    for t in 0..=8 {
        s.push_str(&format!("25,25,1,0.2,1,0.01,{t},2,1,3,-0.01\n"));
    }
    let data = parse(&s).unwrap();
    let out = readback(&data).unwrap();
    let vals = out
        .lines()
        .nth(1)
        .unwrap()
        .split(',')
        .skip(6)
        .map(|x| x.parse::<f64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(vals, [0.5, 0.5, 0.01]);
    assert!(readback(&data[..8]).is_err());
}

#[test]
fn compare_with_the_background_at_the_same_time_and_spacing() {
    let mut base = String::from("side,width,ticks,time,density\n");
    let mut data=String::from("side,width,ticks,time,background,coupling,epsilon,parity,spin_l2,centre_spin,transfer_x,transfer_y,transfer_z,peak_signal,spin_lower_bound,internal,light\n");
    for i in 0..=16 {
        let time = i as f64 / 2.;
        base.push_str(&format!("8,2,4,{time},{i}\n"));
        for parity in ["even", "odd"] {
            data.push_str(&format!(
                "8,2,4,{time},rotating,0.2,1,{parity},0,{i},{i},0,0,0,0,{},1\n",
                8 * i
            ));
        }
    }
    let a = parse(&data).unwrap();
    let b = parse(&base).unwrap();
    let report = illumination(&a, &b).unwrap();
    let rows = parse(&report).unwrap();
    assert_eq!(rows.len(), 2);
    for r in &rows {
        assert_eq!(number(r, "centre_change"), Ok(16.));
        assert_eq!(number(r, "energy_drift_over_input"), Ok(0.));
        assert_eq!(number(r, "max_transfer_error"), Ok(0.));
    }
    assert!(illumination(&a, &b[1..]).is_err());
    assert!(illumination(&a[..a.len() - 1], &b).is_err());
    assert!(illumination(&a, &parse(&base.replace("8,2,4", "8,3,4")).unwrap()).is_err());
}
