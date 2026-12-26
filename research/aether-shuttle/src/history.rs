//! Plain, undated records for a second process. P carries two local
//! positions. R carries the local stroke mark and four reading dials.
//! H optionally adds the divider's eight motion and work registers.
use super::{real, show, HELP};
use aether_shuttle::{
    bridge::Side,
    clock::Dials,
    combined::GAIN,
    pairing::{cards, Card},
    resolution::{stable, thin, Estimate},
    shuttle::{race, FEE, STROKE},
    thermal::{self, Sample},
    Pair, Result,
};
use std::io::{self, BufRead};

fn hand(name: &str) -> Result<Side> {
    match name {
        "left" => Ok(Side::Left),
        "right" => Ok(Side::Right),
        _ => Err(HELP),
    }
}
pub(super) fn send(a: &[String]) -> Result<()> {
    let read_count = |i: usize, default: usize| {
        a.get(i)
            .map(|v| v.parse().map_err(|_| "invalid count"))
            .unwrap_or(Ok(default))
    };
    let n = read_count(6, 2048)?;
    let (run, side, data) = match (a[0].as_str(), a.len()) {
        ("card", 3 | 4) => {
            let fee = a.get(3).map(|v| real(v)).transpose()?.unwrap_or(FEE);
            (race(real(&a[2])?, STROKE, fee, 3, n)?, hand(&a[1])?, vec![])
        }
        ("history", 4..=7) => {
            let fee = a.get(4).map(|v| real(v)).transpose()?.unwrap_or(FEE);
            let (trial, mut h) =
                thermal::observe_at(real(&a[1])?, n, read_count(5, 4096)?, true, fee)?;
            let (gain, bend) = (real(&a[2])?, real(&a[3])?);
            if !(0.0..=1.).contains(&gain) || !(-0.05..=0.25).contains(&bend) {
                return Err("unsupported meter");
            }
            for v in &mut h {
                v.heat *= gain;
                v.slide *= 1. + bend * v.slide
            }
            (trial, Side::Left, h)
        }
        _ => return Err(HELP),
    };
    let records = cards(&run, n, 1024)?;
    let s = &records[side as usize];
    for &Pair(x, y) in &s.motion {
        println!("P {x} {y}")
    }
    let [a, b, c, d] = s.receipt.values();
    println!("R {} {a} {b} {c} {d}", s.own);
    for v in data {
        let [x, y, z, w, alpha, s, q, e] = v.values();
        println!("H {x} {y} {z} {w} {alpha} {s} {q} {e}");
    }
    Ok(())
}

pub(super) fn judge(name: &str, fee: Option<f64>) -> Result<()> {
    let fee = fee.unwrap_or(FEE);
    if fee < 0. {
        return Err("negative report cost");
    }
    let side = hand(name)?;
    let mut card = Card::default();
    let mut samples = vec![];
    let mut closed = false;
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|_| "unreadable card")?;
        let mut parts = line.split_whitespace();
        let code = parts.next().ok_or("empty record")?;
        let v = parts.map(real).collect::<Result<Vec<_>>>()?;
        match (code, v.as_slice()) {
            ("P", &[x, y]) if !closed && card.motion.len() < 16384 => card.motion.push(Pair(x, y)),
            ("R", &[own, here, once, twice, thrice]) if !closed => {
                card.own = own;
                card.receipt = Dials {
                    here,
                    once,
                    twice,
                    thrice,
                };
                closed = true
            }
            ("H", _) if closed && side == Side::Left && samples.len() < 8192 => {
                samples.push(Sample::new(
                    v.try_into()
                        .map_err(|_| "expected eight divider readings")?,
                ))
            }
            _ => return Err("invalid local record"),
        }
    }
    let impulse = if side == Side::Left { 1. } else { 0. };
    let v = card
        .threshold(side, GAIN, impulse)
        .ok_or("no bracketed comparison")?;
    println!("linear={:.9} simultaneous_if={:.9}", v.linear, v.integrated);
    if !samples.is_empty() {
        let kept = STROKE / (STROKE + fee);
        let estimated = thermal::infer(&samples, kept)
            .filter(|v| v.accepted())
            .map(|v| v.drift);
        let fine = Estimate::read(&card, &samples, kept).ok_or("missing local positions")?;
        let dark = fine.dark;
        println!("nominal={} dark_gain={}", show(estimated), show(dark));
        if let Some(c) = fine.lit {
            println!(
                "lit_gain={:.9} conditional_drift={:.9}",
                c.captured, c.fit.drift
            );
            if let Some(lag) = fine.lag() {
                let half = thin(&card, &samples, kept);
                let small = half.and_then(Estimate::lag);
                println!(
                    "conditional_lag_in_round_trips={} thinned={}",
                    show(Some(lag)),
                    show(small)
                );
                let order = if !stable(Some(lag), small) {
                    "unresolved"
                } else if lag > 0. {
                    "left_first"
                } else {
                    "right_first"
                };
                println!(
                    "order={} wind_sign_stable={}",
                    order,
                    stable(fine.drift(), half.and_then(Estimate::drift))
                );
            } else {
                println!("inconsistent or missing dark check")
            }
        } else {
            println!("insufficient calibration")
        }
    }
    Ok(())
}
