//! Offline measurements. No part of the solver imports this file.
#[allow(dead_code)]
#[path = "thermal/records.rs"]
mod records;
use records::{number, Result, Table};
use std::io::{self, Write};

const HELP: &str = "phase_summary cell|link|pairs FILE.csv ...";
const CELLS: &str =
    "case,mix,dt,hold,up_from,up_to,down_from,down_to,at_base_up,at_base_down,max_residual";
const LINKS:&str="case,threshold,reads,pulses,stop_after,stopped,misses,duplicates,exclusive_before,first_delay,all_after,keep_lo,keep_hi,first_lo,next_hi,horizon_hi,max_residual";
const PAIRS:&str="case,background,input,leg,level,power,target,mean_p,span,ordered,net19,net19_band,absorbed_band,absorbed_total,exposure,change_vs_up";

fn residual(t: &Table) -> Result<f64> {
    let col = t.column("energy_error")?;
    Ok(t.rows
        .iter()
        .map(|r| number(&r[col]).abs())
        .fold(0., f64::max))
}

fn cell(t: &Table, out: &mut impl Write) -> Result<()> {
    let leg = t.column("leg")?;
    let temp = t.column("target")?;
    let p = t.column("disorder")?;
    let first = &t.rows[0];
    let mut bounds = [None, None];
    let mut central = [None, None];
    let mut last = None;
    for row in &t.rows {
        let i = match row[leg].as_str() {
            "up" => 0,
            "down" => 1,
            _ => return Err("expected temperature sweep".into()),
        };
        let u = number(&row[p]);
        let target = number(&row[temp]);
        if !(0.0..=1.).contains(&u) {
            return Err("invalid disorder".into());
        }
        if target == 1.08 {
            central[i] = Some(u);
        }
        if (i == 0 && u >= 0.5) || (i == 1 && u <= 0.5) {
            bounds[i].get_or_insert((last.ok_or("missing initial branch")?, target));
        }
        last = Some(target);
    }
    let (a, b) = bounds[0].ok_or("no upward crossing")?;
    let (c, d) = bounds[1].ok_or("no downward crossing")?;
    writeln!(
        out,
        "{},{},{},{},{a},{b},{c},{d},{},{},{}",
        t.name,
        first[t.column("mix")?],
        first[t.column("dt")?],
        first[t.column("hold")?],
        central[0].ok_or("missing reference")?,
        central[1].ok_or("missing reference")?,
        residual(t)?
    )?;
    Ok(())
}

fn bit(word: &str) -> Result<bool> {
    match word {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err("expected binary flag".into()),
    }
}

fn label(bits: [bool; 2]) -> char {
    ['-', 'A', 'B', '*'][usize::from(bits[0]) + 2 * usize::from(bits[1])]
}

#[derive(Clone, Copy, Debug, Default)]
struct Round {
    on: [bool; 2],
    hit: [bool; 2],
    pulse: [bool; 2],
    dose: [f64; 2],
    delay: [f64; 2],
}

fn read_rounds(t: &Table) -> Result<(f64, Vec<Round>)> {
    let round = t.column("round")?;
    let time = t.column("time")?;
    let who = t.column("station")?;
    let on = t.column("online")?;
    let pulse = t.column("pulse")?;
    let level = t.column("threshold")?;
    let usable = t.column("usable")?;
    let received = t.column("decoded")?;
    let threshold = number(&t.rows[0][level]);
    if t.rows.len() != 10 || threshold < 0. {
        return Err("expected five complete request pairs".into());
    }
    let mut rounds = Vec::new();
    let mut online = [true; 2];
    for (n, pair) in t.rows.chunks_exact(2).enumerate() {
        let mut r = Round::default();
        for (i, row) in pair.iter().enumerate() {
            r.on[i] = bit(&row[on])?;
            r.pulse[i] = bit(&row[pulse])?;
            r.dose[i] = number(&row[usable]);
            r.delay[i] = number(&row[received]);
            r.hit[i] = r.delay[i] >= 0.;
            if number(&row[round]) != (n + 1) as f64
                || row[who] != ["A", "B"][i]
                || number(&row[time]) != 32. * n as f64
                || number(&row[level]) != threshold
                || r.delay[i] > 32.
                || (!r.hit[i] && r.delay[i] != -1.)
                || (r.on[i] && (!online[i] || r.dose[i] < 0.))
                || (!r.on[i] && (r.dose[i] != -1. || r.pulse[i] || n == 0))
                || r.hit[i] != (r.dose[i] > threshold)
            {
                return Err("inconsistent exposure, stop or frame record".into());
            }
        }
        if !r.on[0] && !r.on[1] {
            return Err("expected one or more live stations".into());
        }
        online = r.on;
        rounds.push(r);
    }
    Ok((threshold, rounds))
}

// A strict exposure gate accepts D < measured. Until a decode changes,
// the same pulses occur at exactly the same times. At the first change
// that implication ends. A later counterfactual then requires a new run.
fn link(t: &Table, out: &mut impl Write) -> Result<()> {
    let (threshold, r) = read_rounds(t)?;
    let reads: String = r.iter().map(|w| label(w.hit)).collect();
    let pulses: String = r.iter().map(|w| label(w.pulse)).collect();
    let absent = reads.matches('-').count();
    let copies = reads.matches('*').count();
    let mut low: f64 = 0.;
    let mut high = f64::INFINITY;
    for w in &r {
        for i in 0..2 {
            if w.hit[i] {
                high = high.min(w.dose[i]);
            } else {
                low = low.max(w.dose[i]);
            }
        }
    }
    let mut stop = 0;
    let mut stopped = '-';
    let (mut exclusive, mut all) = (false, false);
    let (mut delay, mut floor, mut next, mut horizon) = (-1., -1., -1., -1.);
    if let Some(n) = r.iter().position(|w| w.on != [true; 2]) {
        stop = n;
        let primary = usize::from(r[n].on[0]);
        let spare = 1 - primary;
        stopped = ['A', 'B'][primary];
        exclusive = r[..n].iter().all(|w| w.hit[primary] && !w.hit[spare]);
        all = r[n..].iter().all(|w| w.hit[spare]);
        if exclusive {
            let ceiling = r[..n]
                .iter()
                .map(|w| w.dose[primary])
                .fold(f64::INFINITY, f64::min);
            floor = r[..n].iter().map(|w| w.dose[spare]).fold(0., f64::max);
            next = ceiling.min(r[n].dose[spare]);
            if let Some((i, w)) = r[n..].iter().enumerate().find(|(_, w)| w.hit[spare]) {
                delay = i as f64 * 32. + w.delay[spare];
            } else {
                // No survivor reply has yet changed the medium. The
                // maximum is a valid bound for at least ONE later hit.
                horizon = ceiling.min(r[n..].iter().map(|w| w.dose[spare]).fold(0., f64::max));
            }
        }
    }
    if high.is_infinite() {
        high = -1.;
    }
    writeln!(out,"{},{threshold},{reads},{pulses},{stop},{stopped},{absent},{copies},{},{delay},{},{low},{high},{floor},{next},{horizon},{}",
        t.name,usize::from(exclusive),usize::from(all),residual(t)?)?;
    Ok(())
}

fn pairs(t: &Table, out: &mut impl Write) -> Result<()> {
    let leg = t.column("leg")?;
    let k = t.column("level")?;
    let bg = t.column("background")?;
    let input = t.column("input")?;
    let power = t.column("power")?;
    let target = t.column("target")?;
    let mean = t.column("mean_p")?;
    let net = t.column("net19")?;
    let a = t.column("half_a")?;
    let b = t.column("half_b")?;
    for row in &t.rows {
        let side = &row[input];
        if side == "broad" || row[leg] == "rest" {
            continue;
        }
        if !matches!(side.as_str(), "a" | "b") {
            return Err("unknown input".into());
        }
        let col = |prefix: &str| t.column(&format!("{prefix}_{side}"));
        let band = col("band")?;
        let up = t
            .rows
            .iter()
            .find(|other| {
                other[leg] == "up"
                    && other[k] == row[k]
                    && other[bg] == row[bg]
                    && other[input] == row[input]
            })
            .ok_or("no reference on upward sweep")?;
        let delta = number(&row[band]) - number(&up[band]);
        writeln!(
            out,
            "{},{},{side},{},{},{},{},{},{},{},{},{},{},{},{},{delta}",
            t.name,
            row[bg],
            row[leg],
            row[k],
            row[power],
            row[target],
            row[mean],
            row[col("span")?],
            row[col("ordered")?],
            row[net],
            row[col("net19")?],
            row[band],
            number(&row[a]) + number(&row[b]),
            row[col("x19")?]
        )?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().ok_or(HELP)?;
    let header = match mode.as_str() {
        "cell" => CELLS,
        "link" => LINKS,
        "pairs" => PAIRS,
        "--help" => {
            println!("{HELP}");
            return Ok(());
        }
        _ => return Err(HELP.into()),
    };
    if args.len() == 0 {
        return Err(HELP.into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{header}")?;
    for path in args {
        let t = Table::read(&path)?;
        match mode.as_str() {
            "cell" => cell(&t, &mut out)?,
            "link" => link(&t, &mut out)?,
            _ => pairs(&t, &mut out)?,
        }
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace() -> String {
        let mut s =
            String::from("round,time,station,online,pulse,threshold,usable,decoded,energy_error\n");
        for i in 1..=5 {
            let time = (i - 1) * 32;
            let (on, level, read) = if i <= 2 { (1, 9, 10) } else { (0, -1, -1) };
            s.push_str(&format!(
                "{i},{time},A,{on},{on},7,{level},{read},0\n{i},{time},B,1,0,7,{},-1,0\n",
                i + 2
            ));
        }
        s
    }

    #[test]
    fn strict_gate_and_silent_suffix_bound() -> Result<()> {
        let t = Table::parse("trace", &trace())?;
        let mut buf = Vec::new();
        link(&t, &mut buf)?;
        assert_eq!(
            String::from_utf8(buf)?,
            "trace,7,AA---,AA---,2,A,3,0,1,-1,0,7,9,4,5,7,0\n"
        );
        Ok(())
    }

    #[test]
    fn a_stopped_service_cannot_light_or_supply_a_measurement() -> Result<()> {
        for replacement in ["A,0,1,7,-1", "A,0,0,7,0", "A,1,0,7,-1"] {
            let t = Table::parse("bad", &trace().replacen("A,0,0,7,-1", replacement, 1))?;
            assert!(read_rounds(&t).is_err());
        }
        Ok(())
    }
}
