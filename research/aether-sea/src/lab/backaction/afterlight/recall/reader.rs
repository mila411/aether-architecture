//! A blind second process. The reader accepts only a complete sequence
//! of eight deposits or a header with no record. The scorer alone gets
//! access to preparation labels and apparatus changes.
use super::*;
use crate::lab::fusion::ALL;
use std::{
    collections::HashSet,
    fs,
    io::{self, Read},
    path::Path,
};

const LIBRARY: &str = include_str!("../../../../../../../docs/recall/library.csv");
const INDEX: &str = "old,next,b1,b2,b3,b4,b5,b6,b7,b8";
const HISTORY: &str =
    "group,old,next,x,y,source,wake,finish,status,emitted,stored,b1,b2,b3,b4,b5,b6,b7,b8";

fn deposits(row: &str) -> Check<Tape> {
    let mut a = [0.; 8];
    let mut parts = row.split(',');
    for v in &mut a {
        *v = parts.next().ok_or("short record")?.parse()?;
        if !(0.0..=0.06).contains(v) {
            return Err("invalid payment".into());
        }
    }
    if parts.next().is_some() || a.iter().sum::<f64>() > 0.054 + 1e-10 {
        return Err("overspent or extra fields".into());
    }
    Ok(a)
}

#[derive(PartialEq, Clone, Copy, Eq, Hash)]
struct Label<'a> {
    a: &'a str,
    b: &'a str,
}
impl<'a> Label<'a> {
    fn new(a: &'a str, b: &'a str) -> Check<Self> {
        if !ALL.contains(&a) || (b != "cue" && !ALL.contains(&b)) {
            return Err("unknown history".into());
        }
        Ok(Self { a, b })
    }
}

struct Sample<'a> {
    group: &'a str,
    truth: Label<'a>,
    amount: Option<Tape>,
}

fn samples(data: &str) -> Check<Vec<Sample<'_>>> {
    let mut lines = data.lines();
    if lines.next() != Some(HISTORY) {
        return Err("wrong histories schema".into());
    }
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for line in lines {
        let v: Vec<_> = line.splitn(12, ',').collect();
        if v.len() != 12 || !histories::GROUPS.contains(&v[0]) {
            return Err("unexpected run".into());
        }
        let label = Label::new(v[1], v[2])?;
        if !seen.insert((v[0], label)) || (v[0] == "phase" && v[2] != "cue") {
            return Err("inconsistent reading set".into());
        }
        let paid: f64 = v[10].parse()?;
        let amount = match v[8] {
            "full" if !v[7].is_empty() => {
                let a = deposits(v[11])?;
                if !paid.is_finite() || (a.iter().sum::<f64>() - paid).abs() > 1e-12 {
                    return Err("wrong charge".into());
                }
                Some(a)
            }
            "waiting" | "spent" | "recording" if v[7].is_empty() && v[11] == ",,,,,,," => None,
            _ => return Err("invalid observation state".into()),
        };
        out.push(Sample {
            group: v[0],
            truth: label,
            amount,
        });
    }
    Ok(out)
}

pub(super) fn calibrate(file: &Path) -> Check {
    let data = fs::read_to_string(file)?;
    let rows = samples(&data)?;
    let base: Vec<_> = rows.into_iter().filter(|r| r.group == "base").collect();
    if base.len() != 90 || base.iter().any(|r| r.amount.is_none()) {
        return Err("incomplete calibration".into());
    }
    println!("{INDEX}");
    for r in base {
        println!("{},{},{}", r.truth.a, r.truth.b, tape(r.amount));
    }
    Ok(())
}

type Pattern = [i64; 8];
fn quantize(t: Tape, digits: u32) -> Pattern {
    t.map(|v| (v * 10f64.powi(digits as i32)).round() as i64)
}

struct Reader<'a> {
    digits: u32,
    rows: Vec<(Label<'a>, Pattern)>,
}

struct Answer<'a> {
    label: Option<Label<'a>>,
    matches: usize,
    state: &'static str,
}

impl<'a> Reader<'a> {
    fn new(library: &'a str, digits: u32) -> Check<Self> {
        let mut lines = library.lines();
        if lines.next() != Some(INDEX) || digits > 14 {
            return Err("bad library or precision".into());
        }
        let mut rows = Vec::new();
        let mut seen = HashSet::new();
        for line in lines {
            let (a, rest) = line.split_once(',').ok_or("missing old history")?;
            let (b, values) = rest.split_once(',').ok_or("missing later history")?;
            let tag = Label::new(a, b)?;
            if !seen.insert(tag) {
                return Err("duplicate calibration".into());
            }
            rows.push((tag, quantize(deposits(values)?, digits)));
        }
        if rows.len() != 90 {
            return Err("expected 90 calibration records".into());
        }
        Ok(Self { digits, rows })
    }
    fn read(&self, amount: Option<Tape>, near: bool) -> Answer<'a> {
        let Some(values) = amount else {
            return Answer {
                label: None,
                matches: 0,
                state: "missing",
            };
        };
        let t = quantize(values, self.digits);
        let mut best = i64::MAX;
        let mut answer = Answer {
            label: None,
            matches: 0,
            state: "outside",
        };
        for &(label, s) in &self.rows {
            let distance: i64 = t.into_iter().zip(s).map(|(x, y)| (x - y).abs()).sum();
            if !near && distance != 0 {
                continue;
            }
            if distance < best {
                best = distance;
                answer = Answer {
                    label: Some(label),
                    matches: 1,
                    state: "unique",
                };
            } else if distance == best {
                answer.label = None;
                answer.matches += 1;
                answer.state = "tie";
            }
        }
        answer
    }
}

pub(super) fn read(digits: &str, rule: &str) -> Check {
    let reader = Reader::new(LIBRARY, digits.parse()?)?;
    let near = match rule {
        "exact" => false,
        "near" => true,
        _ => return Err("expected exact or near".into()),
    };
    let mut input = String::new();
    io::stdin().take(4097).read_to_string(&mut input)?;
    let mut lines = input.lines();
    if input.len() > 4096 || lines.next() != Some(RECORD) {
        return Err("expected eight deposits".into());
    }
    let values = lines.next().map(deposits).transpose()?;
    if lines.next().is_some() {
        return Err("more than one record".into());
    }
    let result = reader.read(values, near);
    let answer = result.label.unwrap_or(Label { a: "?", b: "?" });
    println!("old,next,matches,status");
    println!(
        "{},{},{},{}",
        answer.a, answer.b, result.matches, result.state
    );
    Ok(())
}

pub(super) fn scores(root: &Path) -> Check {
    let history = fs::read_to_string(root.join("histories.csv"))?;
    let cases = samples(&history)?;
    if cases.len() != 639 {
        return Err("incomplete challenge set".into());
    }
    let lib = fs::read_to_string(root.join("library.csv"))?;
    println!("group,kind,rule,digits,attempts,patterns,correct,wrong,tie,outside,missing");
    for digits in [6, 8, 10, 12] {
        let reader = Reader::new(&lib, digits)?;
        for group in histories::GROUPS {
            for kind in ["cue", "dark"] {
                if group == "phase" && kind == "dark" {
                    continue;
                }
                for rule in ["exact", "near"] {
                    let mut counts = [0usize; 5];
                    let mut records = HashSet::new();
                    for sample in cases
                        .iter()
                        .filter(|r| r.group == group && (r.truth.b == "cue") == (kind == "cue"))
                    {
                        let result = reader.read(sample.amount, rule == "near");
                        if let Some(t) = sample.amount {
                            records.insert(quantize(t, digits));
                        }
                        let outcome = match result.state {
                            "unique" if result.label == Some(sample.truth) => 0,
                            "unique" => 1,
                            "tie" => 2,
                            "outside" => 3,
                            "missing" => 4,
                            _ => return Err("unrecognized answer".into()),
                        };
                        counts[outcome] += 1;
                    }
                    let n = counts.iter().sum::<usize>();
                    println!(
                        "{group},{kind},{rule},{digits},{n},{},{},{},{},{},{}",
                        records.len(),
                        counts[0],
                        counts[1],
                        counts[2],
                        counts[3],
                        counts[4]
                    );
                }
            }
        }
    }
    Ok(())
}
