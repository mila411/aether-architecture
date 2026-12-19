//! The reader gets one three-band deposit and no feature derived from
//! the rest of a world. Its templates are the A deposits alone. A mirror
//! received by B must generalize without an input identifying the port.
pub(super) mod feedback;
use super::*;
use std::io::{self, Read};

const HEADER: &str = "inner,middle,outer";

#[derive(Default)]
struct Library(Vec<(&'static str, Bands)>);

#[derive(Clone, Copy)]
struct Answer {
    own: u8,
    other: u8,
    ties: usize,
    error: i64,
}
impl Answer {
    fn verdict(self) -> &'static str {
        if self.ties == 0 {
            "missing"
        } else if self.error > 12 {
            "outside"
        } else if self.own == b'?' || self.other == b'?' {
            "tie"
        } else {
            "unique"
        }
    }
    fn guess(self) -> String {
        format!("{}{}", self.own as char, self.other as char)
    }
}

fn truth(code: &str, port: usize) -> String {
    if port == 0 {
        code.to_string()
    } else {
        code.chars().rev().collect()
    }
}
fn bins(x: Bands, digits: u32) -> Result<[i64; 3]> {
    if digits > 7 || x.iter().any(|v| !(0. ..=1.).contains(v)) || x.iter().sum::<f64>() > 1. + 1e-10
    {
        return Err("expected 0..7 decimals and nonnegative deposits with sum at most one");
    }
    Ok(x.map(|v| (v * 10_f64.powi(digits as i32)).round() as i64))
}

impl Library {
    fn infer(&self, x: Bands, digits: u32) -> Result<Answer> {
        let input = bins(x, digits)?;
        let mut out = Answer {
            own: b'?',
            other: b'?',
            ties: 0,
            error: i64::MAX,
        };
        if input == [0; 3] {
            return Ok(out);
        }
        for &(code, template) in &self.0 {
            let t = bins(template, digits)?;
            let error = (0..3).map(|i| (input[i] - t[i]).pow(2)).sum::<i64>();
            let label = code.as_bytes();
            if error < out.error {
                out = Answer {
                    own: label[0],
                    other: label[1],
                    ties: 1,
                    error,
                };
            } else if error == out.error {
                out.ties += 1;
                if out.own != label[0] {
                    out.own = b'?';
                }
                if out.other != label[1] {
                    out.other = b'?';
                }
            }
        }
        Ok(out)
    }
}

fn paid(mut run: Run, action: Action) -> Result<Pair> {
    let mut sensor = Detector::default();
    sensor.act(&mut run, action)?;
    Ok(sensor.first)
}

fn calibrated(dose: f64) -> Result<Library> {
    let mut library = Library::default();
    for code in ALL {
        let a = paid(Prep::new(law("wave")?).start(code)?, Action::both(dose))?[0];
        library.0.push((code, a));
    }
    Ok(library)
}

pub(super) fn measure(code: &str, port: &str, action: Action) -> Result {
    let i = match port {
        "a" => 0,
        "b" => 1,
        _ => return Err("expected port a or b"),
    };
    let start = Prep::new(law("wave")?).start(code)?;
    if !active_pair(&start, Cell::intensity) {
        return Err("no readable pair");
    }
    let [a, b, c] = paid(start, action)?[i];
    if a + b + c == 0. {
        return Err("no deposit");
    }
    println!("{HEADER}\n{a},{b},{c}");
    Ok(())
}

pub(super) fn read(digits: u32) -> Check {
    let mut data = String::new();
    io::stdin().lock().take(513).read_to_string(&mut data)?;
    let mut lines = data.lines();
    if data.len() > 512 || lines.next() != Some(HEADER) {
        return Err("expected one bounded deposit".into());
    }
    let x: Bands = lines
        .next()
        .ok_or("missing deposit")?
        .split(',')
        .map(str::parse)
        .collect::<std::result::Result<Vec<f64>, _>>()?
        .try_into()
        .map_err(|_| "expected three bands")?;
    if lines.next().is_some() {
        return Err("extra deposit".into());
    }
    bins(x, digits)?;
    let a = calibrated(0.25)?.infer(x, digits)?;
    println!(
        "own,other,ties,squared_bins,status\n{},{},{},{},{}",
        a.own as char,
        a.other as char,
        a.ties,
        error(a),
        a.verdict()
    );
    Ok(())
}

fn error(a: Answer) -> String {
    if a.ties == 0 {
        String::new()
    } else {
        a.error.to_string()
    }
}
pub(super) fn active_pair(run: &Run, get: fn(Cell) -> f64) -> bool {
    let c = run.sea.cells();
    let n = c.len();
    let bright = |part: &[Cell]| part.iter().any(|&x| get(x) > GATE);
    form(c, get, GATE).two()
        && get(c[0]) <= GATE
        && get(c[n / 2]) <= GATE
        && bright(&c[..n / 2])
        && bright(&c[n / 2..])
}

fn trial(family: &str, j: i32, code: &str, library: &Library, dose: f64, pair: Pair) -> Result {
    for digits in [3, 5, 7] {
        let answers = [
            library.infer(pair[0], digits)?,
            library.infer(pair[1], digits)?,
        ];
        let correct = answers
            .iter()
            .enumerate()
            .all(|(i, &a)| a.verdict() == "unique" && a.guess() == truth(code, i));
        for (i, answer) in answers.into_iter().enumerate() {
            let target = truth(code, i);
            let [u, v, w] = pair[i];
            println!("{family},{j},{dose},{code},{},{digits},{u:.14},{v:.14},{w:.14},{target},{},{},{},{},{}",
                ["a","b"][i],answer.guess(),answer.ties,error(answer),answer.verdict(),u8::from(correct));
        }
    }
    Ok(())
}

pub(super) fn trials() -> Result {
    println!("family,j,dose,code,port,digits,inner,middle,outer,truth,nearest,ties,squared_bins,status,both_correct");
    let setup = Prep::new(law("wave")?);
    for dose in [0., 1. / 64., PROBE, 0.25, 0.5, 1.] {
        let library = calibrated(dose)?;
        for code in ALL {
            let start = setup.start(code)?;
            let pair = paid(start, Action::both(dose))?;
            trial("repeat", 0, code, &library, dose, pair)?;
            if dose != 0.25 {
                continue;
            }
            for j in [-1, 1] {
                let s = j as f64;
                let mut prep = setup;
                prep.ripple += s * 0.0001;
                trial(
                    "ripple",
                    j,
                    code,
                    &library,
                    dose,
                    paid(prep.start(code)?, Action::both(dose))?,
                )?;
                prep = setup;
                prep.law.damping += s * 0.0005;
                trial(
                    "damping",
                    j,
                    code,
                    &library,
                    dose,
                    paid(prep.start(code)?, Action::both(dose))?,
                )?;
                prep = setup;
                prep.impulse += s * 0.008;
                trial(
                    "pulse",
                    j,
                    code,
                    &library,
                    dose,
                    paid(prep.start(code)?, Action::both(dose))?,
                )?;
                trial(
                    "gain",
                    j,
                    code,
                    &library,
                    dose,
                    pair.map(|x| x.map(|w| w * (1. + 0.01 * s))),
                )?;
                trial(
                    "noise",
                    j,
                    code,
                    &library,
                    dose,
                    pair.map(|[a, b, c]| [a + s * 1e-5, b - s * 1e-5, c + s * 1e-5]),
                )?;
            }
            for (name, n) in [("step", 240), ("mesh", 480)] {
                let l = Law {
                    cells: n,
                    rate: 480,
                    lag: 480 / n,
                    radius: n / 2,
                    ..setup.law
                };
                trial(
                    name,
                    1,
                    code,
                    &library,
                    dose,
                    paid(Prep::new(l).start(code)?, Action::both(dose))?,
                )?;
            }
        }
        if dose == 0.25 {
            // X is the first positive stroke alone. No template contains X.
            for code in ["+0", "++", "+-"] {
                let x = paid(setup.prepare(code, [false, true])?, Action::both(dose))?;
                trial("novel", 1, &format!("X{}", &code[1..]), &library, dose, x)?;
            }
        }
    }
    Ok(())
}

// The half-circle ports remain defined in a merged or dim field. Calling
// either of them an isolated eye additionally requires the pair flags.
pub(super) fn receipts_table() -> Result {
    println!("law,action,dose,t,code,port,structural_pair,visible_pair,eyes,visible,inner,middle,outer,truth,matched3,matched5,matched7,passive5,passive_status");
    for name in LAWS {
        let runs = ALL
            .map(|code| Prep::new(law(name)?).start(code))
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        let mut frozen = std::collections::BTreeMap::new();
        for action in [
            Action::both(0.),
            Action::both(0.25),
            Action::both(0.5),
            Action::both(1.),
            Action::repeat(0.5, Protocol::Train),
            Action::repeat(0.5, Protocol::Bright),
            Action::repeat(0.5, Protocol::Ask),
        ] {
            let mut copies = runs.clone();
            let mut detectors = vec![Detector::default(); copies.len()];
            for frame in READ..=END {
                for (r, d) in copies.iter_mut().zip(&mut detectors) {
                    r.to(frame)?;
                    d.act(r, action)?;
                }
                if ![READ, 213, 240, 320, END].contains(&frame) {
                    continue;
                }
                let observations = copies.iter().map(probe).collect::<Result<Vec<_>>>()?;
                let matched = Library(
                    ALL.into_iter()
                        .zip(observations.iter().map(|x| x[0]))
                        .collect(),
                );
                let passive = frozen
                    .entry(frame)
                    .or_insert_with(|| Library(matched.0.clone()));
                for ((code, r), pair) in ALL.into_iter().zip(&copies).zip(&observations) {
                    let (a, e) = r.forms();
                    for (port, &x) in pair.iter().enumerate() {
                        let target = truth(code, port);
                        let [u, v, w] = x;
                        let old = passive.infer(x, 5)?;
                        println!("{name},{},{},{},{code},{},{},{},{},{},{u:.14},{v:.14},{w:.14},{target},{},{},{},{},{}",
                            action.protocol.name(),action.fraction,time(frame),["a","b"][port],
                            u8::from(active_pair(r,Cell::density)),u8::from(active_pair(r,Cell::intensity)),a.eyes(),e.eyes(),
                            matched.infer(x,3)?.guess(),matched.infer(x,5)?.guess(),matched.infer(x,7)?.guess(),
                            old.guess(),old.verdict());
                    }
                }
            }
        }
    }
    Ok(())
}
