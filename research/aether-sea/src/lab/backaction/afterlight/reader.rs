//! The second process accepts eight deposited amounts and nothing else.
//! A frozen public calibration deliberately omits the release time.
use super::*;
use std::io::{self, Read};
use std::path::Path;

const CALIBRATION: &str = include_str!("../../../../../../docs/afterlight/calibration.csv");
type Binned = [i64; BINS];

fn parse(row: &str) -> Check<Tape> {
    let mut parts = row.split(',');
    let mut tape = [0.; BINS];
    for value in &mut tape {
        *value = parts.next().ok_or("short exposure")?.parse()?;
        if !(0.0..=1.).contains(value) {
            return Err("invalid deposit".into());
        }
    }
    if parts.next().is_some() || tape.iter().sum::<f64>() > 1. + 1e-10 {
        return Err("extra field or overspent optical budget".into());
    }
    Ok(tape)
}

#[derive(Clone, Copy, PartialEq)]
enum Rule {
    Exact,
    Guard,
    Shape,
}
impl Rule {
    fn name(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Guard => "guard",
            Self::Shape => "shape",
        }
    }
    fn bins(self, x: Tape, digits: u32) -> Binned {
        let sum = x.iter().sum::<f64>();
        let divisor = if self == Self::Shape && sum > 0. {
            sum
        } else {
            1.
        };
        x.map(|v| (v / divisor * 10f64.powi(digits as i32)).round() as i64)
    }
}

fn distance(x: Binned, y: Binned) -> i64 {
    x.into_iter().zip(y).map(|(a, b)| (a - b).abs()).sum()
}

struct Template {
    code: &'static str,
    incident: &'static str,
    tape: Binned,
    separation: i64,
}
struct Reader {
    rule: Rule,
    digits: u32,
    templates: Vec<Template>,
}

struct Answer {
    code: &'static str,
    incident: &'static str,
    count: usize,
    status: &'static str,
}

impl Reader {
    fn new(family: &str, digits: u32, rule: Rule) -> Check<Self> {
        if digits > 14
            || !matches!(
                family,
                "free" | "eye" | "settled" | "hold" | "phase" | "level"
            )
        {
            return Err(
                "expected 0..14 places and free, eye, settled, hold, phase or level calibration"
                    .into(),
            );
        }
        let mut templates = Vec::new();
        for row in CALIBRATION.lines().skip(1) {
            let mut columns = row.splitn(4, ',');
            if columns.next() != Some(family) {
                continue;
            }
            let code = columns.next().ok_or("missing code")?;
            let incident = columns.next().ok_or("missing orientation")?;
            let tape = rule.bins(
                parse(columns.next().ok_or("missing calibration tape")?)?,
                digits,
            );
            templates.push(Template {
                code,
                incident,
                tape,
                separation: 0,
            });
        }
        if templates.len() != if family == "hold" { 306 } else { 18 } {
            return Err("incomplete calibration".into());
        }
        if rule != Rule::Exact {
            for i in 0..templates.len() {
                let x = &templates[i];
                templates[i].separation = templates
                    .iter()
                    .filter(|y| y.code != x.code)
                    .map(|y| distance(x.tape, y.tape))
                    .min()
                    .ok_or("missing alternative code")?;
            }
        }
        Ok(Self {
            rule,
            digits,
            templates,
        })
    }

    fn infer(&self, x: Tape) -> Answer {
        let b = self.rule.bins(x, self.digits);
        let mut a = Answer {
            code: "??",
            incident: "?",
            count: 0,
            status: "missing",
        };
        if b == [0; BINS] {
            return a;
        }
        a.status = "outside";
        for t in &self.templates {
            let accept = match self.rule {
                Rule::Exact => t.tape == b,
                _ => 2 * distance(t.tape, b) < t.separation,
            };
            if !accept {
                continue;
            }
            if a.count == 0 {
                a.code = t.code;
                if self.rule == Rule::Exact {
                    a.incident = t.incident;
                }
            } else {
                if a.code != t.code {
                    a.code = "??";
                }
                if a.incident != t.incident {
                    a.incident = "?";
                }
            }
            a.count += 1;
        }
        if a.count > 0 {
            a.status = if self.rule != Rule::Exact {
                "signs"
            } else if a.code == "??" || a.incident == "?" {
                "tie"
            } else {
                "unique"
            };
        }
        a
    }
}

pub(super) fn read(args: &[&str]) -> Check {
    let family = args.first().copied().unwrap_or("settled");
    let digits = args.get(1).copied().unwrap_or("7").parse()?;
    let rule = match args.get(2).copied().unwrap_or("exact") {
        "exact" => Rule::Exact,
        "guard" => Rule::Guard,
        "shape" => Rule::Shape,
        _ => return Err("choose exact, guard or shape".into()),
    };
    let mut input = String::new();
    io::stdin().lock().take(513).read_to_string(&mut input)?;
    let mut lines = input.lines();
    if input.len() > 512 || lines.next() != Some(HEADER) {
        return Err("expected one bounded optical tape".into());
    }
    let tape = parse(lines.next().ok_or("missing tape")?)?;
    if lines.next().is_some() {
        return Err("extra record".into());
    }
    let x = Reader::new(family, digits, rule)?.infer(tape);
    println!(
        "code,incident,matches,status\n{},{},{},{}",
        x.code, x.incident, x.count, x.status
    );
    Ok(())
}

struct Row<'a> {
    case: &'a str,
    n: &'a str,
    rate: &'a str,
    code: &'a str,
    incident: &'a str,
    wait: &'a str,
    tape: &'a str,
}
impl Row<'_> {
    fn nominal(&self) -> bool {
        self.n == "240" && self.rate == "240"
    }
}

/// The archive is available only to calibration and scoring. Discard all
/// field diagnostics before passing data to a reader.
fn records(data: &str) -> Check<Vec<Row<'_>>> {
    let mut lines = data.lines();
    let header = lines.next().ok_or("empty archive")?;
    if !header.starts_with("case,n,rate,code,incident,wait,") || !header.ends_with(HEADER) {
        return Err("wrong optical archive".into());
    }
    let width = header.split(',').count();
    lines
        .map(|line| {
            let mut parts = line.splitn(width - BINS + 1, ',');
            let mut row = Row {
                case: parts.next().ok_or("missing case")?,
                n: parts.next().ok_or("missing mesh")?,
                rate: parts.next().ok_or("missing rate")?,
                code: parts.next().ok_or("missing input")?,
                incident: parts.next().ok_or("missing orientation")?,
                wait: parts.next().ok_or("missing wait")?,
                tape: parts.last().ok_or("missing receipt")?,
            };
            if row.case == "phase" && header.split(',').nth(6) == Some("reset") {
                match line.split(',').nth(6) {
                    Some("true") => row.case = "level",
                    Some("false") => (),
                    _ => return Err("invalid phase control".into()),
                }
            }
            parse(row.tape)?;
            Ok(row)
        })
        .collect()
}

pub(super) fn calibrate(root: &str) -> Check {
    let mut out = format!("family,code,incident,{HEADER}\n");
    for (file, family) in [
        ("trials", "free"),
        ("trials", "eye"),
        ("hosts", "settled"),
        ("waits", "hold"),
        ("envelope", "phase"),
        ("envelope", "level"),
    ] {
        let data = replay::table(Path::new(root), &format!("afterlight/{file}"), None)?;
        let selected = records(&data)?
            .into_iter()
            .filter(|r| r.nominal() && r.case == family);
        let mut counts = [[0; 2]; 9];
        for r in selected {
            let i = ALL
                .iter()
                .position(|&s| s == r.code)
                .ok_or("unexpected code")?;
            let j = SIDES
                .iter()
                .position(|&s| s == r.incident)
                .ok_or("unexpected orientation")?;
            counts[i][j] += 1;
            out.push_str(&format!("{family},{},{},{}\n", r.code, r.incident, r.tape));
        }
        let count = if family == "hold" { 17 } else { 1 };
        if counts != [[count; 2]; 9] {
            return Err("incomplete template group".into());
        }
    }
    print!("{out}");
    Ok(())
}

pub(super) fn scores(root: &str) -> Check {
    println!(
        "case,n,rate,wait,code,incident,calibration,digits,rule,answer,direction,matches,status"
    );
    for (family, digits, rule) in [
        ("settled", 7, Rule::Exact),
        ("settled", 7, Rule::Guard),
        ("settled", 7, Rule::Shape),
        ("free", 5, Rule::Exact),
        ("hold", 5, Rule::Exact),
    ] {
        let reader = Reader::new(family, digits, rule)?;
        let files: &[&str] = if family == "settled" {
            &["transfer", "hosts"]
        } else {
            &["waits"]
        };
        for file in files {
            let data = replay::table(Path::new(root), &format!("afterlight/{file}"), None)?;
            for r in records(&data)? {
                let score = |case: &str, gain: f64| -> Check {
                    let a = reader.infer(parse(r.tape)?.map(|x| x * gain));
                    println!(
                        "{case},{},{},{},{},{},{family},{digits},{},{},{},{},{}",
                        r.n,
                        r.rate,
                        r.wait,
                        r.code,
                        r.incident,
                        rule.name(),
                        a.code,
                        a.incident,
                        a.count,
                        a.status
                    );
                    Ok(())
                };
                match *file {
                    "hosts" if r.case == "settled" && r.nominal() => {
                        score("gain_low", 0.99)?;
                        score("gain_high", 1.01)?;
                    }
                    "hosts" if r.case != "settled" && !r.case.starts_with("host_") => continue,
                    "waits" if r.case != "hold" => continue,
                    _ => (),
                }
                score(r.case, 1.)?;
            }
        }
    }
    Ok(())
}
