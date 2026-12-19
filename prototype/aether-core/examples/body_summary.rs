//! Rebuild the paired comparisons from the unrounded measurements.
//! This program does not run the solver and never selects a receiver.
#[allow(dead_code)]
#[path = "thermal/records.rs"]
mod records;
use records::{number, Result, Table};
use std::io::{self, Write};

const HELP: &str = "body_summary link|probe|trace FILE.csv ...";
const LINK:&str="case,background,after,fault_site,fraction,reads,replies,results,missed_reads,duplicate_reads,missed_results,duplicate_results,exclusive_before,unique_after,first_decode,first_result,next_absorbed,next_usable,keep_lo,keep_hi,removed,max_error";
const PROBE:&str="case,idle,halt_body_loss,halt_strip,gone_strip,delta_strip,halt_center,gone_center,halt_flank,gone_flank,halt_dose,gone_dose,halt_peak_time,gone_peak_time,halt_static14,gone_static14,halt_static19,gone_static19,removed,max_error";
const TRACE:&str="case,background,time,body_present,body_rise,absorbed,supplied,released,body_heat,host_rise,ring_rise,area,modulus,viscosity,disorder,thermal,mechanical,optical,bath,input_work,removed,error,thermoelastic,phase_entropy,removed_heat,removed_kinetic,removed_optical";
const PERIOD: f64 = 32.;

fn flag(s: &str) -> Result<bool> {
    match s {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err("invalid indicator".into()),
    }
}

fn pattern(pair: [bool; 2]) -> char {
    match pair {
        [true, false] => 'A',
        [false, true] => 'B',
        [true, true] => '*',
        [false, false] => '-',
    }
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-10 * (1. + a.abs())
}

fn link(t: &Table, out: &mut impl Write) -> Result<()> {
    let bg = t.column("background")?;
    let site = t.column("station")?;
    let stop = t.column("fault_site")?;
    let online = t.column("online")?;
    let present = t.column("present")?;
    let after = t.column("after")?;
    let index = t.column("round")?;
    let threshold = t.column("fraction")?;
    let is_request = t.column("request")?;
    let usable = t.column("usable")?;
    let absorbed = t.column("absorbed")?;
    let decoded = t.column("decoded")?;
    let emitted = t.column("pulse")?;
    let reply = t.column("reply")?;
    let returned = t.column("returned")?;
    let loss = t.column("removed")?;
    let error = t.column("error")?;
    let heat = t.column("body_heat")?;
    let optical = t.column("body_absorbed")?;
    let supplied = t.column("supplied")?;
    let released = t.column("released")?;
    let rank = t.column("rank")?;

    let n = t.rows[0][after].parse::<usize>()?;
    if !(1..5).contains(&n) {
        return Err("invalid failure time".into());
    }
    let first = usize::from(!flag(&t.rows[0][stop])?);
    let survivor = 1 - first;
    let fraction = number(&t.rows[0][threshold]);
    let mut seen = Vec::new();
    for rows in t.groups("background")? {
        let kind = rows[0][bg].as_str();
        if rows.len() != 12 || !matches!(kind, "control" | "halt" | "gone") || seen.contains(&kind)
        {
            return Err("invalid branch".into());
        }
        seen.push(kind);
        for (a, b) in rows.iter().zip(&t.rows).take(2 * n) {
            if a.iter()
                .zip(b)
                .enumerate()
                .any(|(i, (x, y))| i != bg && x != y)
            {
                return Err("the histories before failure differ".into());
            }
        }
        let (mut reads, mut replies, mut results) = (String::new(), String::new(), String::new());
        let (mut lo, mut hi) = (0_f64, f64::INFINITY);
        let (mut first_decode, mut first_result) = (-1., -1.);
        let mut previous = [false; 2];
        let mut max_error = 0_f64;
        let mut modes = 0;
        for (round, pair) in rows.chunks_exact(2).enumerate() {
            let mut hits = [false; 2];
            let mut sent = [false; 2];
            let mut received = [false; 2];
            modes += usize::from(round < 5);
            for (i, r) in pair.iter().enumerate() {
                let live = flag(&r[online])?;
                let here = flag(&r[present])?;
                let interrupted = round >= n && first == i;
                if r[site] != ["A", "B"][i]
                    || r[index].parse::<usize>()? != round + 1
                    || flag(&r[is_request])? != (round < 5)
                    || flag(&r[stop])? != (i == first)
                    || live == (interrupted && kind != "control")
                    || here == (interrupted && kind == "gone")
                    || r[after].parse::<usize>()? != n
                    || number(&r[threshold]) != fraction
                {
                    return Err("inconsistent station, time or failure label".into());
                }
                if !same(
                    number(&r[heat]),
                    number(&r[optical]) + number(&r[supplied]) - number(&r[released]),
                ) {
                    return Err("inconsistent body heat balance".into());
                }
                let f = number(&r[usable]);
                let total = number(&r[absorbed]);
                let at = number(&r[decoded]);
                let back = number(&r[returned]);
                hits[i] = at >= 0.;
                sent[i] = flag(&r[reply])?;
                received[i] = back >= 0.;
                let pulse = flag(&r[emitted])?;
                modes += usize::from(pulse);
                if hits[i] != (f > fraction)
                    || (f >= 0.) != (round < 5 && live)
                    || f > total + 1e-12
                    || total < 0.
                    || (!here && total != 0.)
                    // The last reply may have been launched on the cut
                    // itself. An offline site can never launch a later one.
                    || (pulse && !live && round != n)
                    || (round > 0 && pulse != sent[i])
                    || (sent[i] && (!pulse || !previous[i]))
                    || (received[i] && (!sent[i] || !(PERIOD..=2. * PERIOD).contains(&back)))
                    || at > PERIOD
                    || (!hits[i] && at != -1.)
                    || (!received[i] && back != -1.)
                {
                    return Err("invalid gate, queue, timing or result".into());
                }
                if hits[i] {
                    hi = hi.min(f);
                } else {
                    lo = lo.max(f);
                }
                if i == survivor {
                    if hits[i] && round >= n && first_decode < 0. {
                        first_decode = (round - n) as f64 * PERIOD + at;
                    }
                    if received[i] && round > n && first_result < 0. {
                        first_result = (round - 1 - n) as f64 * PERIOD + back;
                    }
                }
                max_error = max_error.max(number(&r[error]).abs());
            }
            if pair.iter().any(|r| number(&r[rank]) != modes as f64) {
                return Err("wrong mode count".into());
            }
            if round < 5 {
                reads.push(pattern(hits));
            }
            if round > 0 {
                replies.push(pattern(sent));
                results.push(pattern(received));
            }
            previous = hits;
        }
        let before = reads[..n].chars().all(|v| v == ['A', 'B'][first]);
        let unique = reads[n..].chars().all(|v| v == ['A', 'B'][survivor]);
        let counts = |s: &str, x: char| s.matches(x).count();
        let next = &rows[2 * n + survivor];
        let max = if hi.is_infinite() { -1. } else { hi };
        writeln!(out,"{},{kind},{n},{},{fraction},{reads},{replies},{results},{},{},{},{},{},{},{first_decode},{first_result},{},{},{lo},{max},{},{max_error}",
            t.name,["A","B"][first],counts(&reads,'-'),counts(&reads,'*'),counts(&results,'-'),counts(&results,'*'),
            usize::from(before),usize::from(unique),next[absorbed],next[usable],next[loss])?;
    }
    Ok(())
}

fn probe(t: &Table, out: &mut impl Write) -> Result<()> {
    let bg = t.column("background")?;
    if t.rows.len() != 2 || t.rows[0][bg] != "halt" || t.rows[1][bg] != "gone" {
        return Err("expected a pair from a single history".into());
    }
    let read = |name: &str| -> Result<[f64; 2]> {
        let k = t.column(name)?;
        Ok([0, 1].map(|i| number(&t.rows[i][k])))
    };
    let [ah, ag] = read("idle")?;
    let [h, g] = read("strip")?;
    let [ch, cg] = read("center")?;
    let [fh, fg] = read("flank")?;
    let [lh, lg] = read("body_loss")?;
    let [rh, rg] = read("removed")?;
    if ah != ag || !same(ch + fh, h) || !same(cg + fg, g) || rh != 0. || lg != 0. || lh < 0. {
        return Err("invalid absorption budget".into());
    }
    if ah == 0. {
        for key in ["host_rise", "ring_rise", "area", "disorder"] {
            let [u, v] = read(key)?;
            if u != v {
                return Err("extraction changed local host state".into());
            }
        }
    }
    let [dh, dg] = read("dose")?;
    let [ph, pg] = read("peak_time")?;
    let [mh, mg] = read("static_cut14")?;
    let [sh, sg] = read("static_cut19")?;
    let [eh, eg] = read("error")?;
    writeln!(out,"{},{ah},{lh},{h},{g},{},{ch},{cg},{fh},{fg},{dh},{dg},{ph},{pg},{mh},{mg},{sh},{sg},{rg},{}",
        t.name,g-h,eh.abs().max(eg.abs()))?;
    Ok(())
}

fn trace(t: &Table, out: &mut impl Write) -> Result<()> {
    if t.header.join(",") != TRACE.strip_prefix("case,").unwrap() {
        return Err("unexpected trace columns".into());
    }
    let (time, bg, flag_col) = (
        t.column("time")?,
        t.column("background")?,
        t.column("body_present")?,
    );
    let (absorbed, supplied, released, stored) = (
        t.column("absorbed")?,
        t.column("supplied")?,
        t.column("released")?,
        t.column("body_heat")?,
    );
    // Reassemble the open-system balance from its independent columns.
    // The cumulative heat transferred out of the body is internal.
    let (removed, carried_heat, carried_k, carried_light) = (
        t.column("removed")?,
        t.column("removed_heat")?,
        t.column("removed_kinetic")?,
        t.column("removed_optical")?,
    );
    let input = t.column("input_work")?;
    let error = t.column("error")?;
    let energy = [
        t.column("thermal")?,
        stored,
        t.column("mechanical")?,
        t.column("optical")?,
        t.column("thermoelastic")?,
        t.column("phase_entropy")?,
        t.column("bath")?,
        removed,
    ];
    let mut labels = Vec::new();
    for rows in t.groups("background")? {
        let kind = rows[0][bg].as_str();
        labels.push(kind);
        let mut prev = -1.;
        for (k, r) in rows.iter().enumerate() {
            let at = number(&r[time]);
            let here = flag(&r[flag_col])?;
            let val = |i: usize| number(&r[i]);
            let accounted: f64 = energy.iter().copied().map(val).sum();
            if at <= prev
                || here == (kind == "gone")
                || !same(
                    val(stored) + val(carried_heat),
                    val(absorbed) + val(supplied) - val(released),
                )
                || !same(
                    val(removed),
                    val(carried_heat) + val(carried_k) + val(carried_light),
                )
                || val(carried_k) < 0.
                || val(carried_light) < 0.
                || (here
                    && [removed, carried_heat, carried_k, carried_light]
                        .into_iter()
                        .any(|i| val(i) != 0.))
                || (!here && val(stored) != 0.)
                || !same(accounted, val(input) + val(error))
            {
                return Err("invalid thermal history".into());
            }
            if [
                0., 4., 8., 12., 16., 20., 24., 28., 32., 36., 40., 48., 56., 64., 96., 128.,
            ]
            .contains(&at)
                || (48.0..=50.5).contains(&at)
                || k + 1 == rows.len()
            {
                writeln!(out, "{},{}", t.name, r.join(","))?;
            }
            prev = at;
        }
    }
    if labels != ["write", "halt", "gone"] {
        return Err("invalid branches".into());
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let kind = args.next().ok_or(HELP)?;
    let header = match kind.as_str() {
        "link" => LINK,
        "probe" => PROBE,
        "trace" => TRACE,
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
    for file in args {
        let t = Table::read(&file)?;
        match kind.as_str() {
            "link" => link(&t, &mut out)?,
            "probe" => probe(&t, &mut out)?,
            _ => trace(&t, &mut out)?,
        }
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lost_reply_belongs_to_the_last_job_before_extraction() -> Result<()> {
        use std::fmt::Write;
        let mut raw=String::from("background,round,station,fault_site,after,online,present,pulse,reply,returned,request,fraction,absorbed,usable,decoded,body_heat,body_absorbed,supplied,released,removed,error,rank\n");
        let mut modes = 0;
        for k in 1..=6 {
            let job = usize::from(k <= 5);
            modes += job + usize::from(matches!(k, 2 | 4 | 5 | 6));
            for name in ["A", "B"] {
                let a = name == "A";
                let here = usize::from(!a || k <= 2);
                let hit = job == 1 && (a == (k <= 2));
                let sent = usize::from(if a { k == 2 } else { k >= 4 });
                let back = if sent == 1 { 38 } else { -1 };
                let f = if hit { 0.04 } else { 0. };
                let u = if here == 0 || job == 0 { -1. } else { f };
                let at = if hit { 14 } else { -1 };
                writeln!(raw,"gone,{k},{name},{},2,{here},{here},{sent},{sent},{back},{job},0.035,{f},{u},{at},0,0,0,0,0,0,{modes}",usize::from(a))?;
            }
        }
        let mut t = Table::parse("test", &raw)?;
        let mut out = Vec::new();
        link(&t, &mut out)?;
        assert!(String::from_utf8(out)?.contains(",AABBB,A-BBB,A-BBB,0,0,1,0,1,1,14,38,"));
        let col = t.column("returned")?;
        t.rows[4][col] = "38".into();
        assert!(link(&t, &mut Vec::new()).is_err());
        Ok(())
    }

    #[test]
    fn carried_heat_and_energy_are_counted_once() -> Result<()> {
        let header = TRACE.strip_prefix("case,").unwrap();
        // At the cut: 0.3 sensible + 0.1 in-plane + 0.2 transverse.
        let active = "32,1,0.75,0.4,0,0.1,0.3,0,0,1,1,0.1,0,0.1,0.2,0.3,0,1,0,0,0.04,0.06,0,0,0";
        let gone = "32,0,0,0.4,0,0.1,0,0,0,1,1,0.1,0,0.1,0.1,0.1,0,1,0.6,0,0.04,0.06,0.3,0.1,0.2";
        let raw = format!("{header}\nwrite,{active}\nhalt,{active}\ngone,{gone}");
        let t = Table::parse("test", &raw)?;
        trace(&t, &mut Vec::new())?;
        for key in [
            "released",
            "removed_heat",
            "removed_kinetic",
            "removed_optical",
            "thermoelastic",
            "phase_entropy",
            "error",
        ] {
            let mut broken = Table::parse("test", &raw)?;
            broken.rows[2][t.column(key)?] = "0.7".into();
            assert!(trace(&broken, &mut Vec::new()).is_err(), "{key}");
        }
        Ok(())
    }

    #[test]
    fn a_disappearance_cannot_reset_the_host_at_the_branch() -> Result<()> {
        let head="background,idle,strip,center,flank,body_loss,removed,host_rise,ring_rise,area,disorder,dose,peak_time,static_cut14,static_cut19,error";
        let left = "halt,0,0.3,0.1,0.2,0.2,0,0.01,0.02,1,0,0.1,10,0.6,0.41,1e-5";
        let right = "gone,0,0.4,0.2,0.2,0,0.02,0.01,0.02,1,0,0.2,10,0.7,0.51,1e-5";
        let mut t = Table::parse("test", &format!("{head}\n{left}\n{right}"))?;
        probe(&t, &mut Vec::new())?;
        let col = t.column("host_rise")?;
        t.rows[1][col] = "0".into();
        assert!(probe(&t, &mut Vec::new()).is_err());
        Ok(())
    }
}
