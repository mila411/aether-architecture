//! A positive collector binds a single +1 whenever the local level is
//! +4 and such a unit exists. No request, timeout or acknowledgement.
//! This file audits complete orbits of the always-open collectors.
use crate::{Material, Result, Ring};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    pub payments: usize,
    pub residue: usize,
}
/// Requires a simultaneous field from a dark preparation, with only
/// +1 withdrawals. Does not certify that the assumption was satisfied.
pub fn read(levels: &[i32]) -> Result<Receipt> {
    if !(3..=256).contains(&levels.len()) {
        return Err("receipt width outside 3..256");
    }
    let n = levels.len() as i64;
    let count = -levels.iter().copied().map(i64::from).sum::<i64>();
    if !(0..=65535).contains(&count) {
        return Err("impossible balance");
    }
    let moment = levels
        .iter()
        .enumerate()
        .map(|(i, &m)| i as i64 * i64::from(m))
        .sum::<i64>();
    let residue = (-moment).rem_euclid(n);
    if count == 0 && residue != 0 {
        return Err("impossible unspent moment");
    }
    Ok(Receipt {
        payments: count as usize,
        residue: residue as usize,
    })
}
#[derive(Debug, Clone)]
pub struct Sweep {
    pub entry: usize,
    pub period: usize,
    pub hits: Vec<(usize, usize)>,
    pub final_light: Vec<i32>,
}
impl Sweep {
    pub fn new(word: &str, mask: &str) -> Result<Self> {
        let start = Ring::take(word, mask)?;
        let orbit = start.orbit(2048)?;
        let mut hits = vec![];
        for (t, s) in orbit.states().iter().enumerate() {
            if s.balance() != start.balance() {
                return Err("nonconservative transfer");
            }
            let receipt = read(&s.light())?;
            if receipt.payments != hits.len()
                || receipt.residue != hits.iter().map(|&(_, i)| i).sum::<usize>() % start.width()
            {
                return Err("wrong receipt");
            }
            let next = orbit.at(t + 1);
            for (i, (x, y)) in s.sites().iter().zip(next.sites()).enumerate() {
                if y.units() != x.units() {
                    if y.units() != x.units() + 1 {
                        return Err("invalid product");
                    }
                    hits.push((t + 1, i));
                }
            }
        }
        Ok(Self {
            entry: orbit.entry(),
            period: orbit.period(),
            hits,
            final_light: orbit.tail()[0].light(),
        })
    }
}
/// First passive +4 appointment. This measurement makes no transfer.
pub fn first(word: &str, mask: &str) -> Result<Option<(usize, usize)>> {
    let _ = Ring::take(word, mask)?;
    let start = Ring::prepare(word, Material::Free)?;
    let orbit = start.orbit(2048)?;
    for (t, s) in orbit.states().iter().enumerate() {
        let hits = s
            .sites()
            .iter()
            .enumerate()
            .filter(|(i, x)| {
                mask.as_bytes()[*i] == b'1' && x.mobile().light() == 4 && x.mobile().counts()[0] > 0
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        match hits.as_slice() {
            [] => {}
            [i] => return Ok(Some((t, *i))),
            _ => return Err("ambiguous first contact"),
        }
    }
    Ok(None)
}
