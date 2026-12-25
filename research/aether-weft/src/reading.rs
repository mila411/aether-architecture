//! Laboratory for a mobile reader. Closed trajectories and alternatives
//! are kept separate. The catalyst never receives a step index.
use crate::{evidence::forks, Material, Pocket, Result, Ring};
use std::collections::BTreeMap;

pub fn line(n: usize, kind: &str) -> Result<String> {
    if !(3..=256).contains(&n) {
        return Err("width outside 3..256");
    }
    let middle = "q".repeat(n - 3);
    Ok(match kind {
        "one" => format!("ah{middle}q"),
        "mirror" => format!("aq{middle}h"),
        "hole" => format!("a.{middle}q"),
        "two" => format!("ah{middle}h"),
        "none" => format!("aq{middle}q"),
        _ => return Err("unrecognized preparation"),
    })
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Seen {
    pub total: u128,
    pub unmarked: u128,
    pub trapped: u128,
    pub positive: u128,
    pub charged2: u128,
    pub histories: usize,
}
/// Compare full phase and clock-free inference. At each lap only the
/// central collision has two physical alternatives. Track *all* mobile
/// and bound motion, even after the local detector has locked.
pub fn visits(n: usize, laps: usize, law: Material) -> Result<Vec<Seen>> {
    if !matches!(law, Material::Clasp | Material::Compare) || n > 64 || laps > 80 {
        return Err("visit audit outside budget");
    }
    let start = Ring::prepare(&line(n, "one")?, law)?;
    let mut states = BTreeMap::from([(start.clone(), 1u128), (start.inverted()?, 1u128)]);
    let mut closed = start;
    let mut out = vec![];
    for step in 0..n * laps {
        let mut next = BTreeMap::new();
        closed = closed.contact()?;
        let brightness = closed.light().iter().map(|a| a.abs()).collect::<Vec<_>>();
        for (s, weight) in states {
            let [a, b] = forks(&s)?;
            if (a != b) != (step % n == 0) {
                return Err("wrong number of effective choices");
            }
            let branch = if a == b { vec![a] } else { vec![a, b] };
            for y in branch {
                if y.balance() != closed.balance()
                    || y.light()
                        .iter()
                        .map(|a| a.abs())
                        .ne(brightness.iter().copied())
                {
                    return Err("distinguishable brightness or changed balance");
                }
                *next.entry(y).or_default() += weight;
            }
        }
        states = next;
        if step % n == 0 {
            let mut row = Seen {
                histories: states.len(),
                ..Seen::default()
            };
            for (s, &w) in &states {
                row.total += w;
                let p = s.sites()[1].pocket();
                row.charged2 += w * u128::from(s.tied2());
                if p.parallel() {
                    row.trapped += w
                }
                match p {
                    Pocket::Tied(t) | Pocket::Both { slow: t, .. } if t > 0 => row.positive += w,
                    Pocket::Bare | Pocket::Heavy(_) => row.unmarked += w,
                    _ => {}
                }
            }
            out.push(row)
        }
    }
    Ok(out)
}

/// Events at the original head. One initial sign (unknown to the eye)
/// followed by one contact of either kind per circuit. No time, pulse
/// counter or hidden word enters any closed update.
pub fn sign_word(n: usize, signs: &[i8]) -> Result<Vec<(i8, Ring)>> {
    if signs.len() > 64 || n > 64 || signs.iter().any(|s| s.abs_diff(0) != 1) {
        return Err("need up to 64 signs and width at most 64");
    }
    let mut x = Ring::prepare(&line(n, "one")?, Material::Compare)?;
    let mut out = vec![];
    for &sign in signs {
        let choice = forks(&x)?
            .into_iter()
            .find(|p| p.sites()[1].mobile().light().signum() == i32::from(sign))
            .ok_or("missing branch")?;
        x = choice;
        out.push((sign, x.clone()));
        for _ in 1..n {
            let [a, b] = forks(&x)?;
            if a != b {
                return Err("unexpected alternatives");
            }
            x = a;
        }
    }
    Ok(out)
}
