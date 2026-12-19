//! Re-examine the history after the reply. Only the two local records
//! and the bit set by this instrument can be used on an unknown trial.
use super::hear;
use super::judge::{Judge, Reading, PER_CLASS, VARIATIONS};
use super::trace::{single_header, Trace, LEN};
use super::{parse, Result};
use std::io::{self, BufRead};

#[derive(Clone, Copy)]
pub struct Record {
    pub first: Trace,
    pub own: bool,
    pub second: Trace,
}

impl Record {
    pub fn parse(row: &str) -> Result<Self> {
        let cut = row.match_indices(',').nth(LEN - 1).ok_or("short record")?.0;
        let first = parse(&row[..cut], 0.)?;
        let (own, second) = hear::parse_letter(&row[cut + 1..])?;
        Ok(Self { first, own, second })
    }
    fn joined(&self) -> [f64; 2 * LEN] {
        let mut t = [0.; 2 * LEN];
        t[..LEN].copy_from_slice(&self.first);
        t[LEN..].copy_from_slice(&self.second);
        t
    }
}

type Double = Judge<{ 2 * LEN }>;

/// Estimate independent changes on the second pulse. A sign reversal
/// provides a measured secant of each actuator, with zero effect on
/// the first record. Solve for the history and both changes by taking
/// each direction in turn orthogonal to all the remaining directions.
struct Variable {
    history: Double,
    own: Double,
    peer: Double,
}

impl Variable {
    fn fit(p: usize, joined: &Double, sets: &[Vec<Record>; 4]) -> Result<Self> {
        let count = sets[p].len() / 2;
        let mean = |pattern: usize, k: usize| {
            let rows = &sets[pattern];
            if count == PER_CLASS {
                0.5 * (rows[0].second[k] + rows[count].second[k])
            } else {
                rows.iter().map(|r| r.second[k]).sum::<f64>() / rows.len() as f64
            }
        };
        let change = |mask: usize| {
            std::array::from_fn(|j| {
                if j < LEN {
                    0.
                } else {
                    0.5 * (mean(p, j - LEN) - mean(p ^ mask, j - LEN))
                }
            })
        };
        let own = change(2);
        let peer = change(1);
        let history = joined.history;
        let fit = |direction, others: [[f64; 2 * LEN]; 2]| {
            Judge::fit(
                joined.base,
                direction,
                2 * LEN,
                joined.axes.iter().copied().chain(others),
            )
        };
        Ok(Self {
            history: fit(history, [own, peer])?,
            own: fit(own, [history, peer])?,
            peer: fit(peer, [history, own])?,
        })
    }
    fn read(&self, data: &[f64; 2 * LEN]) -> Option<Estimate> {
        Some(Estimate {
            history: self.history.read(data)?,
            own: self.own.read(data)?.score,
            peer: self.peer.read(data)?.score,
        })
    }
}

pub struct Estimate {
    pub history: Reading,
    pub own: f64,
    pub peer: f64,
}

pub struct Review {
    letters: Vec<Trace>,
    first: Judge,
    second: Vec<Judge>,
    joined: Vec<Double>,
    variable: Vec<Option<Variable>>,
}

pub struct Decision {
    pub peer: bool,
    pub first: Reading,
    pub second: Reading,
    pub joined: Reading,
    pub variable: Option<Estimate>,
}

/// When we have matched controls rather than single-variable perturbations,
/// project out changes of the midpoint relative to the first setting.
/// Use the same operation for one or both exposures.
fn train<const N: usize>(
    records: &[Record],
    signal: impl Fn(&Record) -> [f64; N],
) -> Result<Judge<N>> {
    let data = records.iter().map(signal).collect::<Vec<_>>();
    let count = data.len() / 2;
    if count == PER_CLASS {
        return Judge::new(&data, VARIATIONS, N);
    }
    let (dark, lit) = data.split_at(count);
    let mean = |ys: &[[f64; N]], i| ys.iter().map(|y| y[i]).sum::<f64>() / count as f64;
    let base = std::array::from_fn(|i| mean(dark, i));
    let contrast = std::array::from_fn(|i| mean(lit, i) - base[i]);
    let differences = (1..count)
        .map(|j| std::array::from_fn(|i| (dark[j][i] - dark[0][i]) + (lit[j][i] - lit[0][i])));
    Judge::fit(base, contrast, N, differences)
}

impl Review {
    /// With direct controls, each pattern has its own 17-row block.
    /// Matched controls supply all four patterns at each setting.
    /// A and B know the same four control letters in their respective
    /// local order. A blind record does not have a peer sign column.
    pub fn new(rows: &mut impl Iterator<Item = Result<Record>>, count: usize) -> Result<Self> {
        if !matches!(count, 2 | 4 | 8 | PER_CLASS) {
            return Err("expected 2, 4, 8 or 17 controls");
        }
        let mut letters = if count == PER_CLASS {
            Vec::new()
        } else {
            hear::reference(rows.by_ref().map(|r| r.map(|r| (r.own, r.second))))?
        };
        let mut sets: [Vec<Record>; 4] = std::array::from_fn(|_| Vec::new());
        let block = if count == PER_CLASS { count } else { 1 };
        for _ in 0..2 * count / block {
            let mut seen = [0, 0];
            for _ in 0..4 {
                let mut own = None;
                for _ in 0..block {
                    let row = rows.next().ok_or("incomplete paired controls")??;
                    let bit = usize::from(row.own);
                    if own.is_some_and(|x| x != bit) || seen[bit] >= 2 {
                        return Err("inconsistent control code");
                    }
                    own = Some(bit);
                    sets[2 * bit + seen[bit]].push(row);
                }
                seen[own.unwrap()] += 1;
            }
        }
        for set in &sets {
            if set.iter().zip(&sets[0]).any(|(a, b)| a.first != b.first) {
                return Err("a later forced sign affected an earlier record");
            }
        }
        if letters.is_empty() {
            letters = sets.iter().map(|s| s[0].second).collect();
        }
        let first = train(&sets[0], |r| r.first)?;
        let second = sets
            .iter()
            .map(|s| train(s, |r| r.second))
            .collect::<Result<_>>()?;
        let joined = sets
            .iter()
            .map(|s| train(s, Record::joined))
            .collect::<Result<Vec<_>>>()?;
        // Failure to separate the independent axes leaves the
        // corresponding extra estimates blank, not the original score.
        let variable = joined
            .iter()
            .enumerate()
            .map(|(i, m)| Variable::fit(i, m, &sets).ok())
            .collect();
        Ok(Self {
            letters,
            first,
            second,
            joined,
            variable,
        })
    }

    pub fn read(&self, r: &Record) -> Result<Option<Decision>> {
        let Some(v) = hear::decode(&self.letters, r.own, &r.second)? else {
            return Ok(None);
        };
        let peer = v > 0.;
        let i = 2 * usize::from(r.own) + usize::from(peer);
        let data = r.joined();
        Ok(
            match (
                self.first.read(&r.first),
                self.second[i].read(&r.second),
                self.joined[i].read(&data),
            ) {
                (Some(first), Some(second), Some(joined)) => Some(Decision {
                    peer,
                    first,
                    second,
                    joined,
                    variable: self.variable[i].as_ref().and_then(|m| m.read(&data)),
                }),
                _ => None,
            },
        )
    }
}

pub fn run(count: usize) -> Result {
    let mut stream = io::stdin().lock().lines();
    let heading = stream
        .next()
        .ok_or("missing header")?
        .map_err(|_| "read error")?;
    let h = single_header();
    if heading != format!("{h},sent,{h}") {
        return Err("expected two local records and own message");
    }
    let mut records = stream.map(|s| Record::parse(&s.map_err(|_| "read error")?));
    let study = Review::new(&mut records, count)?;
    println!("peer_bit,first,first_error,second,second_error,joined,joined_error,variable,variable_error,own_change,peer_change");
    for r in records {
        if let Some(d) = study.read(&r?)? {
            let change = d.variable.map_or_else(
                || ",,,".into(),
                |e| {
                    format!(
                        "{:.12e},{:.12e},{:.12e},{:.12e}",
                        e.history.score, e.history.mismatch, e.own, e.peer
                    )
                },
            );
            println!(
                "{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{change}",
                u8::from(d.peer),
                d.first.score,
                d.first.mismatch,
                d.second.score,
                d.second.mismatch,
                d.joined.score,
                d.joined.mismatch
            );
        } else {
            println!(",,,,,,,,,,");
        }
    }
    Ok(())
}
