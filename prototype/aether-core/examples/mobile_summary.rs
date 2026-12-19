//! Verify and compare mobile experiments offline. No solver or transport.
#[allow(dead_code)]
#[path = "thermal/records.rs"]
mod records;
use records::{Result, Table};
use std::io::{self, Write};

const HELP: &str = "mobile_summary motion|birth|layout FILE.csv ...";
const MOTION: &str = "case,time,dx,dy,vx,vy,launch_px,abs_x,emit_x,drag_x,light_loss,absorbed,slip,stored,released,work,left_at_8,right_at_8,max_error,max_p_error,max_angular_error";
const BIRTH: &str = "case,delay,job,age,window,ttl_ms,work,threshold,new_total,resident_total,new_usable,resident_usable,new_live,resident_live,new_wait,resident_wait,new_age,resident_age,prior_absorbed,new_optical,resident_optical,max_error,emitted,departed,joined,prior_heat,new_start_x,resident_start_x,new_end_x,resident_end_x,new_peak,resident_peak,new_cleared,resident_cleared";
const LAYOUT: &str = "case,reads,launches,results,missed,duplicates,work,fraction,idle,initial_gap,a,b,va,vb,gap,shift,delta_gap,abs_x,emit_x,drag_x,emitted,cold_a,cold_b,placed_a,placed_b,probe_a,probe_b,cold,placed,probe,max_error,max_p_error,max_angular_error";

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-10 * (1. + a.abs())
}

#[derive(Clone, Copy)]
struct Row<'a>(&'a Table, &'a [String]);
impl<'a> Row<'a> {
    fn text(self, key: &str) -> Result<&'a str> {
        Ok(&self.1[self.0.column(key)?])
    }
    fn n(self, key: &str) -> Result<f64> {
        Ok(self.text(key)?.parse()?)
    }
    fn heat(self) -> Result<()> {
        let q = self.n("absorbed")?;
        let slip = self.n("slip")?;
        if q < 0. || slip < 0. || !close(q + slip, self.n("stored")? + self.n("released")?) {
            return Err("unbalanced heat exchange".into());
        }
        Ok(())
    }
    fn received(self, window: f64, field: &str) -> Result<bool> {
        let at = self.n("decoded")?;
        let total = self.n("total")?;
        let usable = self.n("usable")?;
        let live = self.n(field)?;
        let threshold = self.n("threshold")?;
        if (at != -1. && !(0.0..=window).contains(&at))
            || (at >= 0.) != (live > threshold)
            || threshold < 0.
            || live < 0.
            || live > usable
            || usable > total + 1e-12
        {
            return Err("invalid receiver decision".into());
        }
        Ok(at >= 0.)
    }
}

#[derive(Default)]
struct Errors {
    energy: f64,
    momentum: f64,
    angular: f64,
}
impl Errors {
    fn add(&mut self, r: Row<'_>) -> Result<()> {
        self.energy = self.energy.max(r.n("error")?.abs());
        self.momentum = self.momentum.max(r.n("px_error")?.hypot(r.n("py_error")?));
        self.angular = self.angular.max(r.n("angular_error")?.abs());
        Ok(())
    }
    fn finish(self, out: &mut impl Write) -> Result<()> {
        Ok(writeln!(
            out,
            ",{},{},{}",
            self.energy, self.momentum, self.angular
        )?)
    }
}

fn motion(t: &Table, out: &mut impl Write) -> Result<()> {
    let start = Row(t, &t.rows[0]);
    let mut prev = None;
    let mut errors = Errors::default();
    let mut doses = [-1.; 2];
    for row in &t.rows {
        let r = Row(t, row);
        let time = r.n("time")?;
        if prev.map_or(time != 0., |old| time <= old) || r.n("work")? != start.n("work")? {
            return Err("invalid time or drive".into());
        }
        prev = Some(time);
        r.heat()?;
        errors.add(r)?;
        for [p, a, e, d] in [
            ["px", "abs_x", "emit_x", "drag_x"],
            ["py", "abs_y", "emit_y", "drag_y"],
        ] {
            if !close(
                r.n(p)? - start.n(p)?,
                r.n(a)? + r.n(d)? + r.n(e)? - start.n(e)?,
            ) {
                return Err("inconsistent body impulse".into());
            }
        }
        if close(time, 8.) {
            doses = [r.n("left_dose")?, r.n("right_dose")?];
        }
    }
    let end = Row(t, t.rows.last().unwrap());
    write!(
        out,
        "{},{},{},{},{},{},{}",
        t.name,
        end.n("time")?,
        end.n("x")? - start.n("x")?,
        end.n("y")? - start.n("y")?,
        end.n("vx")?,
        end.n("vy")?,
        start.n("emit_x")?
    )?;
    for name in [
        "abs_x", "emit_x", "drag_x", "loss", "absorbed", "slip", "stored", "released", "work",
    ] {
        write!(out, ",{}", end.text(name)?)?;
    }
    write!(out, ",{},{}", doses[0], doses[1])?;
    errors.finish(out)
}

fn birth(t: &Table, out: &mut impl Write) -> Result<()> {
    if !t.rows.len().is_multiple_of(2) {
        return Err("expected paired histories".into());
    }
    let (first, second) = t.rows.split_at(t.rows.len() / 2);
    let mut last = None;
    for (a, b) in first.iter().zip(second) {
        let (new, old) = (Row(t, a), Row(t, b));
        let delay = new.n("delay")?;
        let job = new.text("job")?.parse::<usize>()?;
        let age = new.n("joined")? - new.n("emitted")?;
        let window = new.n("window")?;
        if new.text("history")? != "new"
            || old.text("history")? != "resident"
            || new.n("prior_heat")? != 0.
            || new.n("prior_absorbed")? != 0.
            || new.n("born")? != new.n("joined")?
            || old.n("born")? != 0.
            || age < 0.
            || window <= 0.
            || !(1..=3).contains(&job)
            || last.is_some_and(|p| p >= (delay, job))
        {
            return Err("invalid birth history or order".into());
        }
        last = Some((delay, job));
        for key in [
            "delay",
            "job",
            "emitted",
            "joined",
            "departed",
            "window",
            "threshold",
            "ttl_ms",
        ] {
            if new.n(key)? != old.n(key)? {
                return Err("unmatched histories".into());
            }
        }
        for r in [new, old] {
            let read = r.received(window, "unexpired")?;
            let frame_age = if read { age + r.n("decoded")? } else { -1. };
            if !close(r.n("frame_age")?, frame_age)
                || (read && (frame_age * 1000.).round() >= r.n("ttl_ms")?)
            {
                return Err("invalid frame age".into());
            }
        }
        write!(
            out,
            "{},{delay},{job},{age},{window},{},{},{}",
            t.name,
            new.text("ttl_ms")?,
            new.text("work")?,
            new.text("threshold")?
        )?;
        for key in ["total", "usable", "unexpired", "decoded", "frame_age"] {
            write!(out, ",{},{}", new.text(key)?, old.text(key)?)?;
        }
        write!(
            out,
            ",{},{},{},{}",
            old.text("prior_absorbed")?,
            new.text("entry_optical")?,
            old.text("entry_optical")?,
            new.n("error")?.abs().max(old.n("error")?.abs())
        )?;
        for key in ["emitted", "departed", "joined", "prior_heat"] {
            write!(out, ",{}", old.text(key)?)?;
        }
        for key in ["start_x", "end_x", "peak", "cleared"] {
            write!(out, ",{},{}", new.text(key)?, old.text(key)?)?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn pattern([a, b]: [bool; 2]) -> char {
    match (a, b) {
        (true, true) => '*',
        (true, false) => 'A',
        (false, true) => 'B',
        (false, false) => '-',
    }
}

// Input is paired in station order. Rounds 1..5 carry jobs. A reply
// emitted and observed in round n + 1 belongs to job n.
fn layout(t: &Table, out: &mut impl Write) -> Result<()> {
    let n = t.rows.len() / 2;
    if n < 9 || 2 * n != t.rows.len() {
        return Err("expected five jobs, drain and three probe pairs".into());
    }
    let pair = |i: usize| [Row(t, &t.rows[2 * i]), Row(t, &t.rows[2 * i + 1])];
    let (mut reads, mut launches, mut results) = (String::new(), String::new(), String::new());
    let mut previous = [false; 2];
    let mut errors = Errors::default();
    let mut tests = String::new();
    let mut fractions = Vec::new();
    let first = pair(0);
    let end = pair(n - 4);
    let work = first[0].n("work")?;
    let f = first[0].n("threshold")? / work;
    if work <= 0. || !(0.0..=1.).contains(&f) {
        return Err("invalid experiment settings".into());
    }
    for i in 0..n {
        let (label, round) = match i {
            0..=4 => ("job", i + 1),
            5 => ("drain", 6),
            _ if i == n - 3 => ("probe", 7),
            _ if i == n - 2 => ("cold", 7),
            _ if i == n - 1 => ("placed", 7),
            _ => ("idle", 0),
        };
        let mut read = [false; 2];
        let mut launch = [false; 2];
        let mut returned = [false; 2];
        let rows = pair(i);
        for (site, r) in rows.into_iter().enumerate() {
            if r.text("phase")? != label
                || r.text("station")? != ["A", "B"][site]
                || r.text("round")?.parse::<usize>()? != round
                || r.n("time")? != rows[0].n("time")?
                || (i <= 5 && r.n("time")? != 32. * round as f64)
                || (i < 5 && r.n("work")? != work)
                || !close(r.n("work")? * f, r.n("threshold")?)
            {
                return Err("unexpected label, station, clock or work".into());
            }
            if i > 0 {
                for (start, at_end) in [("start_x", "x"), ("start_y", "y")] {
                    let x = match label {
                        "cold" => first[site].n(start)?,
                        "placed" => end[site].n(at_end)?,
                        _ => pair(i - 1)[site].n(at_end)?,
                    };
                    if r.n(start)? != x {
                        return Err("discontinuous position or wrong cold placement".into());
                    }
                }
            }
            r.heat()?;
            errors.add(r)?;
            read[site] = r.received(32., "usable")?;
            launch[site] = match r.text("launched")? {
                "0" => false,
                "1" => true,
                _ => return Err("invalid emission flag".into()),
            };
            let at = r.n("returned")?;
            returned[site] = at >= 0.;
            if (launch[site] && (!previous[site] || !(1..=5).contains(&i)))
                || (returned[site] && (!launch[site] || !(32.0..=64.).contains(&at)))
                || (!returned[site] && at != -1.)
                || ((label == "idle" || label == "drain") && (read[site] || r.n("work")? != 0.))
            {
                return Err("invalid reply history".into());
            }
        }
        if i < 5 {
            reads.push(pattern(read));
        }
        if (1..=5).contains(&i) {
            launches.push(pattern(launch));
            results.push(pattern(returned));
        }
        previous = read;
    }

    let a = end[0].n("x")?;
    let b = end[1].n("x")?;
    let x = first[0].n("start_x")?;
    let y = first[1].n("start_x")?;
    let idle = end[0].n("time")? - 192.;
    write!(
        out,
        "{},{reads},{launches},{results},{},{},{work},{f},{idle},{},{a},{b},{},{},{},{},{}",
        t.name,
        results.matches('-').count(),
        results.matches('*').count(),
        y - x,
        end[0].n("vx")?,
        end[1].n("vx")?,
        b - a,
        0.5 * (a + b - x - y),
        b - a - (y - x)
    )?;
    for key in ["abs_x", "emit_x", "drag_x", "emitted"] {
        write!(out, ",{}", end[0].n(key)? + end[1].n(key)?)?;
    }
    for i in [n - 2, n - 1, n - 3] {
        let p = pair(i);
        for r in p {
            if r.n("work")? <= 0. || r.n("work")? != pair(n - 2)[0].n("work")? {
                return Err("unmatched probes".into());
            }
            fractions.push(r.n("usable")? / r.n("work")?);
        }
        tests.push(pattern([
            p[0].n("decoded")? >= 0.,
            p[1].n("decoded")? >= 0.,
        ]));
    }
    for v in fractions {
        write!(out, ",{v}")?;
    }
    for c in tests.chars() {
        write!(out, ",{c}")?;
    }
    errors.finish(out)
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().ok_or(HELP)?;
    let (head, labels): (&str, &[&str]) = match mode.as_str() {
        "motion" => (MOTION, &[]),
        "birth" => (BIRTH, &["history"]),
        "layout" => (LAYOUT, &["phase", "station"]),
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
    writeln!(out, "{head}")?;
    for path in args {
        let t = Table::parse_with_labels(
            Table::file_name(&path)?,
            &std::fs::read_to_string(&path)?,
            labels,
        )?;
        match mode.as_str() {
            "motion" => motion(&t, &mut out)?,
            "birth" => birth(&t, &mut out)?,
            _ => layout(&t, &mut out)?,
        }
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_floor_is_strict_and_a_dead_band_cannot_be_counted_as_live() -> Result<()> {
        let t = Table::parse(
            "gate",
            concat!(
                "total,usable,unexpired,threshold,decoded\n",
                "0.7,0.6,0.5,0.5,-1\n",
                "0.7,0.6,0.5,0.5,8\n",
                "0.7,0.6,0.6,0.5,8\n",
                "0.7,0.6,0.8,0.5,8\n"
            ),
        )?;
        let gate = |i: usize| Row(&t, &t.rows[i]).received(32., "unexpired");
        assert!(!gate(0)?);
        assert!(gate(1).is_err());
        assert!(gate(2)?);
        assert!(gate(3).is_err());
        Ok(())
    }

    #[test]
    fn comparison_rejects_an_inherited_dose_and_a_shifted_clock() -> Result<()> {
        let head="history,delay,job,emitted,joined,departed,window,born,ttl_ms,work,threshold,prior_heat,prior_absorbed,total,usable,unexpired,decoded,frame_age,entry_optical,error,start_x,end_x,peak,cleared";
        let a = "new,8,1,0,8,0,32,8,12000,1,0.2,0,0,0.7,0.6,0.4,3,11,0.8,0,12,12,0.1,0";
        let b = "resident,8,1,0,8,0,32,0,12000,1,0.2,0.1,0.1,0.3,0.2,0.1,-1,-1,0.6,0,12,12,0.1,0";
        let mut t =
            Table::parse_with_labels("comparison", &format!("{head}\n{a}\n{b}"), &["history"])?;
        let mut out = Vec::new();
        birth(&t, &mut out)?;
        assert_eq!(
            String::from_utf8(out)?.trim().split(',').count(),
            BIRTH.split(',').count()
        );
        for (key, val) in [
            ("prior_absorbed", "0.1"),
            ("joined", "9"),
            ("frame_age", "13"),
            ("ttl_ms", "11000"),
        ] {
            let c = t.column(key)?;
            let old = std::mem::replace(&mut t.rows[0][c], val.to_string());
            assert!(birth(&t, &mut Vec::new()).is_err());
            t.rows[0][c] = old;
        }
        Ok(())
    }

    #[test]
    fn numeric_input_is_not_a_label_in_layout_records() {
        assert!(Table::parse_with_labels("sample", "phase,input\njob,NaN", &["phase"]).is_err());
        assert!(Table::parse_with_labels("sample", "phase,input\njob,sender", &["phase"]).is_err());
        for (pair, symbol) in [
            ([false, false], '-'),
            ([true, false], 'A'),
            ([false, true], 'B'),
            ([true, true], '*'),
        ] {
            assert_eq!(pattern(pair), symbol);
        }
    }
}
