//! One peer's reply, read after sending our own decision. Four reference
//! messages are ordered by (own bit, peer bit): 00, 01, 10, 11.
use super::trace::{single_header, Trace};
use super::{parse, Result};

use std::io::{self, BufRead};

fn dot(x: &Trace, y: &Trace) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

/// Fit an unknown gain on the part common to the two messages. The
/// remaining signed component distinguishes the two reference replies.
pub fn decode(cal: &[Trace], own: bool, y: &Trace) -> Result<Option<f64>> {
    if cal.len() != 4 {
        return Err("expected four reference replies");
    }
    let a = &cal[2 * usize::from(own)];
    let b = &cal[2 * usize::from(own) + 1];
    let mid = std::array::from_fn(|i| 0.5 * (b[i] + a[i]));
    let d = std::array::from_fn(|i| 0.5 * (b[i] - a[i]));
    let m = dot(&mid, &mid);
    let k = if m > 0. { dot(&mid, &d) / m } else { 0. };
    let basis = std::array::from_fn(|i| d[i] - k * mid[i]);
    let norm = dot(&basis, &basis);
    if norm <= 1e-24 * m {
        return Err("no independent reply in calibration");
    }
    let projection = dot(y, &basis);
    if projection.abs() <= 64. * f64::EPSILON * (norm * dot(y, y)).sqrt() {
        return Ok(None);
    }
    Ok(Some(projection / norm))
}

pub fn parse_letter(row: &str) -> Result<(bool, Trace)> {
    let (first, s) = row.split_once(',').ok_or("missing trace")?;
    let own = match first {
        "0" => false,
        "1" => true,
        _ => return Err("invalid own bit"),
    };
    Ok((own, parse(s, 0.)?))
}

/// For either own bit, the two controls arrive in peer order 0 then 1.
/// The two observers need not have the same order of their own decisions.
pub fn reference(rows: impl Iterator<Item = Result<(bool, Trace)>>) -> Result<Vec<Trace>> {
    let mut refs = [Vec::new(), Vec::new()];
    for row in rows.take(4) {
        let (own, receipt) = row?;
        refs[usize::from(own)].push(receipt);
    }
    if refs.iter().any(|r| r.len() != 2) {
        return Err("incomplete reply controls");
    }
    Ok(refs.concat())
}

pub fn run() -> Result {
    let mut stream = io::stdin().lock().lines();
    let heading = stream
        .next()
        .ok_or("missing header")?
        .map_err(|_| "read error")?;
    if heading != format!("sent,{}", single_header()) {
        return Err("expected own message and local trace");
    }
    let mut letters = stream.map(|s| parse_letter(&s.map_err(|_| "read error")?));
    let cal = reference(letters.by_ref())?;
    println!("peer_signal,peer_bit,agree");
    for letter in letters {
        let (own, y) = letter?;
        if let Some(x) = decode(&cal, own, &y)? {
            println!(
                "{x:.12e},{},{}",
                u8::from(x > 0.),
                u8::from((x > 0.) == own)
            );
        } else {
            println!(",,");
        }
    }
    Ok(())
}
