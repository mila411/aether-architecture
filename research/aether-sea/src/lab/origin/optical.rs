//! The only objects crossing the process boundary are six light values.
//! The reader imports neither simulation state nor a clock.
use super::{num, Check};
use aether_sea::origin::{Exposure, Reading, Watch};
use std::io::{self, BufRead, Read, Write};

const COLUMNS: &str = "out_pilot,out_probe,out_red,in_pilot,in_probe,in_red";
const LIMIT: u64 = 65536;
pub(super) const FLOOR: f64 = 1e-5;
pub(super) const HEARTBEAT: f64 = 0.001;
pub(super) const PATIENCE: usize = 3;

pub(in crate::lab) fn emit(data: impl IntoIterator<Item = Exposure>) {
    println!("{COLUMNS}");
    for e in data {
        let [a, b, c] = e.sent;
        let [x, y, z] = e.received;
        println!("{a},{b},{c},{x},{y},{z}");
    }
}

fn parse(line: &str) -> Check<Exposure> {
    let mut fields = line.split(',');
    let mut read = || -> Check<f64> { Ok(fields.next().ok_or("short optical row")?.parse()?) };
    let e = Exposure {
        sent: [read()?, read()?, read()?],
        received: [read()?, read()?, read()?],
    };
    if fields.next().is_some() {
        return Err("extra optical field".into());
    }
    Ok(e)
}

/// Two concatenated optical streams. The repeated header is the sole
/// delimiter. No provenance, contact count or hidden phase is accepted.
pub(in crate::lab) fn pair() -> Check<[Vec<Exposure>; 2]> {
    let mut data = String::new();
    io::stdin()
        .lock()
        .take(2 * LIMIT + 1)
        .read_to_string(&mut data)?;
    if data.len() as u64 > 2 * LIMIT {
        return Err("optical records too large".into());
    }
    let mut out = [Vec::new(), Vec::new()];
    let mut lines = data.lines();
    if lines.next() != Some(COLUMNS) {
        return Err("expected optical header".into());
    }
    let mut side = 0;
    for line in lines {
        if line == COLUMNS {
            if side != 0 {
                return Err("expected only two records".into());
            }
            side = 1;
        } else {
            out[side].push(parse(line)?);
        }
    }
    if out[0].is_empty() || out[0].len() != out[1].len() {
        return Err("expected two equally long optical records".into());
    }
    Ok(out)
}

fn consume(streaming: bool, mut on_light: impl FnMut(usize, Exposure) -> Check) -> Check {
    let mut input = io::stdin().lock().take(LIMIT + 1);
    let mut text = String::new();
    let mut n = 0usize;
    while input.read_line(&mut text)? != 0 {
        if input.limit() == 0 {
            return Err("optical record too large".into());
        }
        let line = text.trim_end_matches(['\n', '\r']);
        if n == 0 {
            if line != COLUMNS {
                return Err("expected only the six optical columns from origin trace".into());
            }
        } else {
            on_light(n, parse(line)?)?;
        }
        text.clear();
        if streaming {
            // Bound one exposure, not the lifetime of the observer.
            input.set_limit(LIMIT + 1);
        }
        n = n.checked_add(1).ok_or("optical counter exhausted")?;
    }
    if n < 2 {
        return Err("empty optical record".into());
    }
    Ok(())
}

pub(super) fn hear(floor: Option<&str>) -> Check {
    let floor = floor.map(str::parse).transpose()?.unwrap_or(FLOOR);
    let mut data = Vec::new();
    consume(false, |_, e| {
        data.push(e);
        Ok(())
    })?;
    let reading = Reading::listen(&data, floor)?;
    let range = reading.range();
    println!("intervals,floor,first,half_lo,half_hi,red");
    println!(
        "{},{floor},{},{},{},{:.12e}",
        reading.intervals,
        num(reading.first),
        num(range.map(|v| v[0])),
        num(range.map(|v| v[1])),
        reading.integrated
    );
    Ok(())
}

pub(super) fn watch(args: &[&str]) -> Check {
    let floor = args
        .first()
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(HEARTBEAT);
    let patience = args
        .get(1)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(PATIENCE);
    let mut watch = Watch::new(floor, patience)?;
    let mut out = io::stdout().lock();
    consume(true, |k, e| {
        let write = watch.see(e)?;
        if k == 1 {
            writeln!(out, "mark,heard,armed,write")?;
        }
        writeln!(
            out,
            "{k},{},{},{write}",
            e.received[2] >= floor,
            watch.armed()
        )?;
        out.flush()?;
        Ok(())
    })
}
