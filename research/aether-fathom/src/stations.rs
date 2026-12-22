//! Two commands with a narrow interface. The producing side knows where
//! the taps are. The reader accepts just the marks in physical lane order.
use aether_fathom::{bench::*, ruler::*};
use std::io::{self, BufRead, Read};

fn parse(token: &str) -> Result<Option<Mark>, String> {
    if token == "_" {
        return Ok(None);
    }
    let Some(a) = token.get(1..) else {
        return Err("expected an ASCII mark".into());
    };
    let positive = match token.as_bytes()[0] {
        b'p' => true,
        b'n' => false,
        _ => return Err("expected p, n or _".into()),
    };
    let angle = a.parse::<i16>().map_err(|_| "invalid angle")?;
    if !(-201..=201).contains(&angle) {
        return Err("angle outside ±π".into());
    }
    Ok(Some(Mark { positive, angle }))
}
fn encode(mark: Option<Mark>) -> String {
    mark.map_or_else(
        || "_".to_string(),
        |m| format!("{}{}", if m.positive { 'p' } else { 'n' }, m.angle),
    )
}
fn decode(s: &str) -> Result<Record, String> {
    let mut r = [[None; 2]; 5];
    let mut tokens = s.split_whitespace();
    for m in r.iter_mut().flatten() {
        *m = parse(tokens.next().ok_or("expected five pairs")?)?;
    }
    if tokens.next().is_some() {
        return Err("too many marks".into());
    }
    Ok(r)
}
pub fn read(n: usize) -> Result<(), String> {
    let mut s = String::new();
    let bytes = io::stdin()
        .lock()
        .take(256)
        .read_line(&mut s)
        .map_err(|e| e.to_string())?;
    if bytes >= 256 {
        return Err("record too long".into());
    }
    let r = decode(&s)?;
    match (Ruler {
        lanes: n,
        ..Ruler::default()
    })
    .read(&r)
    {
        Reading::Pending => println!("pending"),
        Reading::Distances(v) if v.is_empty() => println!("inconsistent"),
        Reading::Distances(v) => {
            println!("{} interval(s) in calibrated units", v.len());
            for i in v {
                println!("[{:.6}, {:.6}]", i.lo, i.hi)
            }
        }
    }
    Ok(())
}
pub fn record(a: &str, b: &str, f: &str) -> Result<(), String> {
    let pos = |x: &str| {
        x.parse::<usize>()
            .ok()
            .filter(|v| (FIRST..=LAST).contains(v))
            .ok_or("positions must be integers 160..320, in tenths")
    };
    let (a, b) = (pos(a)?, pos(b)?);
    let fraction = f
        .parse::<f64>()
        .ok()
        .filter(|v| (0.0..=1.0).contains(v))
        .ok_or("fraction must be 0..1")?;
    if a == b || a.abs_diff(b) > 120 {
        return Err("use two distinct taps at most 120 tenths apart".into());
    }
    let s = Setup::default();
    let all = LANES.map(|lane| scan(s, lane, &[a, b], Some((a, fraction))));
    let r = marks(&all, 0, 1, 0, s.gain);
    println!(
        "{}",
        r.into_iter()
            .flatten()
            .map(encode)
            .collect::<Vec<_>>()
            .join(" ")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_missing_mark_cannot_vote_for_a_distance() {
        let s = "n73 p66 p40 p80 n97 n81 p89 p60 p56 _";
        assert_eq!(Ruler::default().read(&decode(s).unwrap()), Reading::Pending);
        assert!(decode(&format!("{s} 82")).is_err());
        for t in ["", "p", "01", "p999", "n-202", "λ"] {
            assert!(parse(t).is_err())
        }
        for t in ["n-5", "p0", "_", "n201"] {
            assert_eq!(encode(parse(t).unwrap()), t)
        }
    }
}
