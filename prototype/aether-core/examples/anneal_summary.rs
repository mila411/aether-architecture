//! Analysis of the four annealing experiments. No simulator,
//! message store or transducer is accessible to these comparisons.
#[path = "thermal/records.rs"]
mod records;
use records::{mesh_scale, number, span, Result, Table};
use std::io::{self, Write};

const HELP:&str="anneal_summary cells|readings|cycles FILE.csv ...\nanneal_summary windows ABA FILE.csv ...\nanneal_summary pairs|paths|cuts A.csv B.csv\nanneal_summary orientations T1 T2 T3 A.csv B.csv";
type Rows = [Vec<String>];

fn cells(t: &Table, out: &mut impl Write) -> Result<()> {
    let group = ["material", "seed", "heat"].map(|s| t.column(s));
    let [a, b, c] = group;
    let (kind, seed, heat, elapsed) = (a?, b?, c?, t.column("elapsed")?);
    let (measured, predicted, error) = (
        t.column("local_free")?,
        t.column("predicted_free")?,
        t.column("balance_error")?,
    );
    for block in t
        .rows
        .chunk_by(|a, b| [kind, seed, heat].iter().all(|&i| a[i] == b[i]))
    {
        let first = &block[0];
        let last = block.last().unwrap();
        if number(&first[elapsed]) != 0.
            || block
                .windows(2)
                .any(|p| number(&p[0][elapsed]) >= number(&p[1][elapsed]))
        {
            return Err("expected a time series starting at zero".into());
        }
        write!(
            out,
            "{},{},{},{},{}",
            t.name, first[kind], first[seed], first[heat], last[elapsed]
        )?;
        for field in ["rest", "compact", "free"] {
            let k = t.column(field)?;
            let initial = number(&first[k]);
            let mut half = -1.;
            if initial > 0. {
                for pair in block.windows(2) {
                    let x = number(&pair[0][k]);
                    let y = number(&pair[1][k]);
                    if x > initial * 0.5 && y <= initial * 0.5 {
                        let u = number(&pair[0][elapsed]);
                        half = u + (number(&pair[1][elapsed]) - u) * (x - 0.5 * initial) / (x - y);
                        break;
                    }
                }
            }
            write!(out, ",{initial},{},{half}", last[k])?;
        }
        let deviation = block
            .iter()
            .map(|r| (number(&r[measured]) - number(&r[predicted])).abs())
            .fold(0_f64, f64::max);
        let balance = block
            .iter()
            .map(|r| number(&r[error]).abs())
            .fold(0_f64, f64::max);
        writeln!(out, ",{deviation},{balance}")?;
    }
    Ok(())
}

fn readings(t: &Table, out: &mut impl Write) -> Result<()> {
    let input = t.column("input")?;
    let bg = t.column("background")?;
    let time = t.column("time")?;
    let a = t.column("half_a")?;
    let b = t.column("half_b")?;
    let mut count = 0;
    for line in &t.rows {
        if line[input] != "broad" {
            continue;
        }
        let (x, y) = (number(&line[a]), number(&line[b]));
        if !(x >= 0. && y >= 0. && x + y > 0.) {
            return Err("invalid received work".into());
        }
        write!(
            out,
            "{},{},{},{x},{y},{},{}",
            t.name,
            line[time],
            line[bg],
            x + y,
            100. * x / (x + y)
        )?;
        for field in [
            "peak_a",
            "peak_b",
            "free_a",
            "free_b",
            "rest",
            "compact",
            "temperature",
            "optical",
            "balance_error",
        ] {
            write!(out, ",{}", line[t.column(field)?])?;
        }
        writeln!(out)?;
        count += 1;
    }
    if count == 0 {
        return Err("missing broad pulse".into());
    }
    Ok(())
}

// Keep any common bias, including the asymmetry of the triangular mesh,
// separate from the part which reverses when the two sources exchange roles.
// Work columns are fractions of the incident work, not conditional shares.
fn pairs(a: &Table, b: &Table, out: &mut impl Write) -> Result<()> {
    if a.header != b.header || a.rows.len() != b.rows.len() {
        return Err("unequal observations".into());
    }
    let (time, bg, input) = (
        a.column("time")?,
        a.column("background")?,
        a.column("input")?,
    );
    let (sa, sb) = (a.column("shots_a")?, a.column("shots_b")?);
    let (wa, wb) = (a.column("half_a")?, a.column("half_b")?);
    let (ma, mb) = (a.column("free_a")?, a.column("free_b")?);
    let same = [
        time,
        bg,
        input,
        a.column("input_work")?,
        a.column("input_heat")?,
    ];
    let mut count = 0;
    for (p, q) in a.rows.iter().zip(&b.rows) {
        if same.iter().any(|&k| p[k] != q[k]) || p[sa] != q[sb] || p[sb] != q[sa] {
            return Err("mismatched observation or pulse history".into());
        }
        if p[input] != "broad" {
            continue;
        }
        let [x, y, u, v] = [
            number(&p[wa]),
            number(&p[wb]),
            number(&q[wa]),
            number(&q[wb]),
        ];
        if [x, y, u, v].iter().any(|&z| z < 0.) || x + y == 0. || u + v == 0. {
            return Err("invalid received work".into());
        }
        let left = 100. * x / (x + y);
        let right = 100. * u / (u + v);
        writeln!(
            out,
            "{},{},{},{},{left},{right},{},{},{},{},{},{}",
            a.name,
            b.name,
            p[time],
            p[bg],
            (left - right) * 0.5,
            (left + right) * 0.5 - 50.,
            (x + v) * 0.5,
            (y + u) * 0.5,
            (number(&p[ma]) + number(&q[mb])) * 0.5,
            (number(&p[mb]) + number(&q[ma])) * 0.5
        )?;
        count += 1;
    }
    if count == 0 {
        return Err("missing broad pulse".into());
    }
    Ok(())
}

fn code([a, b]: [bool; 2]) -> char {
    match (a, b) {
        (true, false) => 'A',
        (false, true) => 'B',
        (true, true) => '*',
        (false, false) => '-',
    }
}

// The two local loads are held until a round boundary. A threshold
// reproducing all previous hits therefore preserves the entire input to
// the next round. An absent upper limit is represented by -1.
fn cycles(t: &Table, out: &mut impl Write) -> Result<()> {
    let round = t.column("round")?;
    let side = t.column("station")?;
    let gate = t.column("dose_threshold")?;
    let work = t.column("load")?;
    let dose = t.column("usable_dose")?;
    let when = t.column("dose_decoded")?;
    let threshold = number(&t.rows[0][gate]);
    let (mut loads, mut hits) = (String::new(), String::new());
    let mut previous = [false; 2];
    let mut lo = 0_f64;
    let mut hi = f64::INFINITY;
    for (r, pair) in t.rows.chunks(2).enumerate() {
        if pair.len() != 2 || pair[0][side] != "A" || pair[1][side] != "B" {
            return Err("missing or unordered receiver".into());
        }
        let mut active = [false; 2];
        let mut read = [false; 2];
        for (i, line) in pair.iter().enumerate() {
            if line[round].parse::<usize>()? != r + 1
                || number(&line[gate]) != threshold
                || !matches!(line[work].as_str(), "0" | "1")
            {
                return Err("invalid local response sequence".into());
            }
            active[i] = line[work] == "1";
            if r > 0 && active[i] && !previous[i] {
                return Err("load without a preceding local decode".into());
            }
            read[i] = number(&line[when]) >= 0.;
            let value = number(&line[dose]);
            if (value > threshold) != read[i] {
                return Err("observed field and independent decode disagree".into());
            }
            if read[i] {
                hi = hi.min(value);
            } else {
                lo = lo.max(value);
            }
        }
        loads.push(code(active));
        hits.push(code(read));
        previous = read;
    }
    let upper = if hi.is_finite() { hi } else { -1. };
    writeln!(out, "{},{threshold},{loads},{hits},{lo},{upper}", t.name)?;
    Ok(())
}

// Strict local gate L > threshold. A common threshold selects exactly
// the sequence iff every unwanted maximum is below every wanted maximum.
fn windows(t: &Table, expected: &str, out: &mut impl Write) -> Result<()> {
    if expected.is_empty() || !expected.chars().all(|c| matches!(c, 'A' | 'B')) {
        return Err("expected a sequence such as ABA".into());
    }
    let (join, station, n) = (
        t.column("join")?,
        t.column("station")?,
        t.column("request")?,
    );
    let mut joins = Vec::new();
    for row in &t.rows {
        let id = row[n].parse::<usize>()?;
        if !(1..=expected.len()).contains(&id) || !matches!(row[station].as_str(), "A" | "B") {
            return Err("unexpected station or request number".into());
        }
        if !joins.contains(&row[join]) {
            joins.push(row[join].clone());
        }
    }
    for j in joins {
        for (metric, when, gate) in [
            ("peak", "peak_decoded", "threshold"),
            ("usable_dose", "dose_decoded", "dose_threshold"),
        ] {
            let k = t.column(metric)?;
            let d = t.column(when)?;
            let limit = t.column(gate)?;
            let value = number(&t.rows[0][limit]);
            let (mut lo, mut hi) = (0_f64, f64::INFINITY);
            let mut result = String::new();
            for (i, desired) in expected.chars().enumerate() {
                let mut active = [false; 2];
                for (side, tag) in ['A', 'B'].into_iter().enumerate() {
                    let mut matching = t.rows.iter().filter(|r| {
                        r[join] == j && r[n] == (i + 1).to_string() && r[station] == tag.to_string()
                    });
                    let r = matching.next().ok_or("incomplete station pair")?;
                    if matching.next().is_some() || number(&r[limit]) != value {
                        return Err("duplicated station or mixed thresholds".into());
                    }
                    let level = number(&r[k]);
                    if tag == desired {
                        hi = hi.min(level);
                    } else {
                        lo = lo.max(level);
                    }
                    active[side] = number(&r[d]) >= 0.;
                }
                result.push(code(active));
            }
            writeln!(
                out,
                "{},{expected},{j},{metric},{value},{result},{lo},{hi},{}",
                t.name,
                (hi - lo).max(0.)
            )?;
        }
    }
    Ok(())
}

// The sign of bound[0] - bound[1] selects the stiffer diagonal.
// Reflection exchanges the diagonals. A positive margin requires both
// switches in both runs, with opposite signs at each matched coordinate.
fn reversal([a, b, c]: [f64; 3], [u, v, w]: [f64; 3]) -> f64 {
    let pattern = [a, -b, c, -u, v, -w];
    let positive = pattern.into_iter().fold(f64::INFINITY, f64::min);
    let negative = -pattern.into_iter().fold(f64::NEG_INFINITY, f64::max);
    positive.max(negative)
}

fn snapshots(t: &Table, times: [f64; 3]) -> Result<([&Rows; 3], usize)> {
    let time = t.column("time")?;
    let mut frames: [&Rows; 3] = [&[]; 3];
    let mut s = 0;
    for block in t.groups("time")? {
        let Some(k) = times.iter().position(|&v| v == number(&block[0][time])) else {
            continue;
        };
        let size = mesh_scale(t, block, "area_ratio")?;
        if !frames[k].is_empty() || (s != 0 && s != size) {
            return Err("duplicate or incompatible map".into());
        }
        s = size;
        frames[k] = block;
    }
    if frames.iter().any(|f| f.is_empty()) {
        return Err("missing observation".into());
    }
    Ok((frames, s))
}

fn orientations(a: &Table, b: &Table, times: [f64; 3], out: &mut impl Write) -> Result<()> {
    let (left, s) = snapshots(a, times)?;
    let (right, z) = snapshots(b, times)?;
    if a.header != b.header || z != s || !(times[0] < times[1] && times[1] < times[2]) {
        return Err("incompatible orientation maps or times".into());
    }
    let (plus, minus, free) = (a.column("plus")?, a.column("minus")?, a.column("free")?);
    let read = |frames: [&Rows; 3], x: usize, y: usize| -> Result<([f64; 3], [f64; 3])> {
        let (mut d, mut m) = ([0.; 3], [0.; 3]);
        for (i, block) in frames.into_iter().enumerate() {
            let k = 2 * (24 * s * y + x);
            let [p, q, r] = [plus, minus, free].map(|j| number(&block[k][j]));
            if [p, q, r].into_iter().any(|v| !(0.0..=1.).contains(&v))
                || (p + q + r - 1.).abs() > 1e-12
                || [plus, minus, free]
                    .iter()
                    .any(|&j| block[k][j] != block[k + 1][j])
            {
                return Err("missing or inconsistent bond populations".into());
            }
            d[i] = p - q;
            m[i] = r;
        }
        Ok((d, m))
    };
    let [ta, tb, tc] = times;
    for y in 0..14 * s {
        for x in 0..24 * s {
            let (d, m) = read(left, x, y)?;
            let (e, n) = read(right, x, 14 * s - y - 1)?;
            write!(out, "{},{},{ta},{tb},{tc},{s},{x},{y}", a.name, b.name)?;
            for v in d.into_iter().chain(e).chain(m).chain(n) {
                write!(out, ",{v}")?;
            }
            writeln!(out, ",{}", reversal(d, e))?;
        }
    }
    Ok(())
}

fn paths(a: &Table, b: &Table, out: &mut impl Write) -> Result<()> {
    if a.header != b.header || a.rows.len() != b.rows.len() {
        return Err("unequal maps".into());
    }
    let (time, free) = (a.column("time")?, a.column("free")?);
    let mut reads = 0;
    for (p, q) in a.groups("time")?.zip(b.groups("time")?) {
        let s = mesh_scale(a, p, "area_ratio")?;
        if s != mesh_scale(b, q, "area_ratio")? || p[0][time] != q[0][time] {
            return Err("mismatched maps".into());
        }
        reads += p.len();
        let value = |r: &Rows, x: usize, y: usize| number(&r[2 * (24 * s * y + x)][free]);
        let mut old = Vec::new();
        let mut new = Vec::new();
        for y in 2 * s..6 * s {
            for x in 6 * s..19 * s {
                let z = 14 * s - 1 - y;
                let (u, v) = (value(p, x, y), value(q, x, z));
                let (w, t) = (value(p, x, z), value(q, x, y));
                old.push(u.min(v) - w.max(t));
                new.push(w.min(t) - u.max(v));
            }
        }
        // A negative margin is evidence against this strict connectivity
        // test. A positive margin says nothing on its own about flux.
        for (tag, score) in [("first", old), ("other", new)] {
            let (margin, path) = span(13 * s, &score);
            let coords = path
                .iter()
                .map(|i| format!("{}_{}", 6 * s + i % (13 * s), 2 * s + i / (13 * s)))
                .collect::<Vec<_>>()
                .join("/");
            writeln!(
                out,
                "{},{},{},{s},{tag},{margin},{},{coords}",
                a.name,
                b.name,
                p[0][time],
                path.len()
            )?;
        }
    }
    if reads != a.rows.len() {
        return Err("missing map".into());
    }
    Ok(())
}

// Integrate each cut once. Coordinate y includes the diagonal half-rows.
// Both the monitored half and the narrower aperture are fixed material
// regions. The third integral is for a focused incident pulse.
fn section(t: &Table, rows: &Rows, side: usize) -> Result<[f64; 4]> {
    let (y, wide, narrow) = (
        t.column("y")?,
        t.column("broad")?,
        t.column(["a", "b"][side])?,
    );
    let s = [1, 2, 4]
        .into_iter()
        .find(|s| rows.len() == 28 * s + 1)
        .ok_or("incomplete cut")?;
    let mut work = [0.; 4];
    for (i, row) in rows.iter().enumerate() {
        let x = number(&row[y]);
        if x != i as f64 / (2 * s) as f64 {
            return Err("unordered cut".into());
        }
        let half = if x == 7. {
            0.5
        } else if (x < 7.) == (side == 0) {
            1.
        } else {
            0.
        };
        let dy = (x - [4., 10.][side]).abs();
        let aperture = if dy == 2. {
            0.5
        } else if dy < 2. {
            1.
        } else {
            0.
        };
        let broad = number(&row[wide]);
        let focus = number(&row[narrow]);
        work[0] += broad;
        work[1] += broad * half;
        work[2] += broad * aperture;
        work[3] += focus * aperture;
    }
    Ok(work)
}

fn cuts(a: &Table, b: &Table, out: &mut impl Write) -> Result<()> {
    if a.header != b.header || a.rows.len() != b.rows.len() {
        return Err("unequal flux tables".into());
    }
    let time = a.column("time")?;
    let cut = a.column("cut")?;
    let bg = a.column("background")?;
    let key =
        |x: &Vec<String>, y: &Vec<String>| x[time] == y[time] && x[cut] == y[cut] && x[bg] == y[bg];
    let mut reads = 0;
    for (p, q) in a.rows.chunk_by(key).zip(b.rows.chunk_by(key)) {
        if !key(&p[0], &q[0]) || p.len() != q.len() {
            return Err("mismatched flux records".into());
        }
        reads += p.len();
        let plane = p[0][cut].parse::<usize>()?;
        if !(7..=19).contains(&plane) {
            continue;
        }
        for (i, tag) in ["first", "other"].into_iter().enumerate() {
            let left = section(a, p, i)?;
            let right = section(b, q, 1 - i)?;
            write!(
                out,
                "{},{},{},{},{plane},{tag}",
                a.name, b.name, p[0][time], p[0][bg]
            )?;
            for (u, v) in left.into_iter().zip(right) {
                write!(out, ",{}", 0.5 * (u + v))?;
            }
            writeln!(out)?;
        }
    }
    if reads != a.rows.len() {
        return Err("missing flux records".into());
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().ok_or(HELP)?;
    if mode == "--help" {
        println!("{HELP}");
        return Ok(());
    }
    let sequence = if mode == "windows" {
        args.next().ok_or(HELP)?
    } else {
        String::new()
    };
    let mut times = [0_f64; 3];
    if mode == "orientations" {
        for tick in &mut times {
            *tick = args.next().ok_or(HELP)?.parse()?;
        }
    }
    let heading=match mode.as_str(){
        "orientations"=>"case_a,case_b,t1,t2,t3,scale,x,y,d1,d2,d3,mirror_d1,mirror_d2,mirror_d3,free1,free2,free3,mirror_free1,mirror_free2,mirror_free3,margin",
        "cycles"=>"case,threshold,loads,decoded,lower_inclusive,upper_exclusive",
        "cells"=>"case,material,seed,heat,end,rest0,rest_end,rest_half,compact0,compact_end,compact_half,free0,free_end,free_half,max_thermal_clock_error,max_balance_error",
        "readings"=>"case,time,background,half_a,half_b,absorbed,share_a_percent,peak_a,peak_b,free_a,free_b,rest,compact,temperature,optical,balance_error",
        "pairs"=>"case_a,case_b,time,background,share_a_ab_percent,share_a_ba_percent,contrast_pp,bias_pp,first_work,other_work,first_unbound,other_unbound",
        "windows"=>"case,expected,join,metric,threshold,decoded,lower_inclusive,upper_exclusive,width",
        "paths"=>"case_a,case_b,time,scale,side,margin,length,path",
        "cuts"=>"case_a,case_b,time,background,cut,side,total,half,aperture,focused_aperture",
        _=>return Err(HELP.into()),
    };
    if args.len() == 0 {
        return Err(HELP.into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{heading}")?;
    while let Some(path) = args.next() {
        let t = Table::read(&path)?;
        match mode.as_str() {
            "cycles" => cycles(&t, &mut out)?,
            "cells" => cells(&t, &mut out)?,
            "readings" => readings(&t, &mut out)?,
            "windows" => windows(&t, &sequence, &mut out)?,
            "pairs" => pairs(&t, &Table::read(&args.next().ok_or(HELP)?)?, &mut out)?,
            "orientations" => orientations(
                &t,
                &Table::read(&args.next().ok_or(HELP)?)?,
                times,
                &mut out,
            )?,
            "paths" => paths(&t, &Table::read(&args.next().ok_or(HELP)?)?, &mut out)?,
            "cuts" => cuts(&t, &Table::read(&args.next().ok_or(HELP)?)?, &mut out)?,
            _ => unreachable!(),
        }
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reorientation_must_reverse_in_the_mirror_too() {
        let left = [0.02, -0.03, 0.08];
        let right = [-0.03, 0.05, -0.01];
        assert_eq!(reversal(left, right), 0.01);
        assert_eq!(reversal(right, left), 0.01);
        assert!(reversal(left, left) < 0.);
        assert!(reversal(left, [-0.04, 0.01, 0.09]) < 0.);
        assert_eq!(reversal(left, [-0.04, 0.01, 0.]), 0.);
    }

    #[test]
    fn reactions_are_local_and_only_follow_a_decode() -> Result<()> {
        let head = "round,station,dose_threshold,load,usable_dose,dose_decoded";
        let rows = "1,A,1,0,2,3\n1,B,1,0,1,-1\n2,A,1,1,2,3\n2,B,1,0,0.5,-1";
        let mut out = Vec::new();
        cycles(&Table::parse("loop", &format!("{head}\n{rows}"))?, &mut out)?;
        assert_eq!(out, b"loop,1,-A,AA,1,2\n");
        let invalid = rows.replace("2,B,1,0", "2,B,1,1");
        assert!(cycles(
            &Table::parse("bad", &format!("{head}\n{invalid}"))?,
            &mut out
        )
        .is_err());
        let miss = "1,A,1,0,0.5,-1\n1,B,1,0,0.8,-1";
        let mut empty = Vec::new();
        cycles(
            &Table::parse("dark", &format!("{head}\n{miss}"))?,
            &mut empty,
        )?;
        assert_eq!(empty, b"dark,1,-,-,0.8,-1\n");
        Ok(())
    }

    #[test]
    fn mirrored_share_rejects_bias_and_keeps_absolute_work() -> Result<()> {
        let head="time,background,input,shots_a,shots_b,input_work,input_heat,half_a,half_b,free_a,free_b";
        let a = Table::parse(
            "a",
            &format!("{head}\n8,cold,broad,1,0,1,0,0.12,0.08,0.2,0.1"),
        )?;
        let b = Table::parse(
            "b",
            &format!("{head}\n8,cold,broad,0,1,1,0,0.08,0.32,0.1,0.2"),
        )?;
        let mut out = Vec::new();
        pairs(&a, &b, &mut out)?;
        let line = std::str::from_utf8(&out)?;
        let values: Vec<_> = line.trim().split(',').skip(4).map(number).collect();
        assert_eq!(values.len(), 8);
        for (x, y) in values
            .iter()
            .zip([60., 20., 20., -10., 0.22, 0.08, 0.2, 0.1])
        {
            assert!((x - y).abs() < 1e-12);
        }
        assert!(pairs(&a, &a, &mut out).is_err());
        Ok(())
    }

    #[test]
    fn selecting_one_receiver_requires_a_nonempty_common_interval() -> Result<()> {
        let header="request,station,join,threshold,dose_threshold,peak,usable_dose,peak_decoded,dose_decoded";
        let rows="1,A,6,0.2,0.5,0.3,0.7,8,12\n1,B,6,0.2,0.5,0.1,0.2,-1,-1\n2,A,6,0.2,0.5,0.2,0.8,-1,12\n2,B,6,0.2,0.5,0.4,0.4,9,-1";
        let table = Table::parse("check", &format!("{header}\n{rows}"))?;
        let mut out = Vec::new();
        windows(&table, "AB", &mut out)?;
        let s = String::from_utf8(out)?;
        assert!(s.contains("peak,0.2,AB,0.2,0.3,"));
        assert!(s.contains("usable_dose,0.5,AA,0.8,0.4,0"));
        assert!(windows(&table, "ABA", &mut Vec::new()).is_err());
        Ok(())
    }

    #[test]
    fn a_nonmonotone_series_reports_its_first_half_crossing() -> Result<()> {
        let t=Table::parse("trial","material,seed,heat,elapsed,rest,compact,free,local_free,predicted_free,balance_error\n\
x,0,0,0,1,0,0,0,0,0\nx,0,0,6,0,0,0,0,0,0\nx,0,0,9,2,0,0,0,0,0")?;
        let mut out = Vec::new();
        cells(&t, &mut out)?;
        assert_eq!(
            String::from_utf8(out)?.trim(),
            "trial,x,0,0,9,1,2,3,0,0,-1,0,0,-1,0,0"
        );
        Ok(())
    }

    #[test]
    fn diagonal_and_corner_power_share_the_same_cut() -> Result<()> {
        let mut lines = String::from("y,broad,a,b\n");
        for i in 0..=28 {
            lines.push_str(&format!("{},1,2,3\n", i as f64 / 2.));
        }
        let t = Table::parse("test", &lines)?;
        assert_eq!(section(&t, &t.rows, 0)?, [29., 14.5, 8., 16.]);
        assert_eq!(section(&t, &t.rows, 1)?, [29., 14.5, 8., 24.]);
        assert!(section(&t, &t.rows[1..], 0).is_err());
        Ok(())
    }
}
