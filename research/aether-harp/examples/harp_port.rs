#![forbid(unsafe_code)]
//! One local detector, two contracts about the recipient's orientation.
//! Only an illuminated plane's total absorbed energy can cross the pipe.
//! The reader owns a calibrated finite family of models. Each advances to
//! its own next detected plane, never to an age supplied by the sender.
use aether_harp::{Harp, Reading, Setup, Spring, Sum, C};
use std::{
    env,
    fmt::Write as _,
    fs,
    io::{self, BufRead, Write},
    path::Path,
    process::{Command, Stdio},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str = "harp_port NEW_DIRECTORY
harp_port emit ROAD CASE [RESOLUTION] | harp_port listen ROAD CLASS [RESOLUTION]
ROAD = open, dim, bright, narrow, full, sealed
CASE = off, weak, forward, reverse, spring
CLASS = aligned, signed
RESOLUTION = raw (default), p14, p12, p10, p8, p6, p4, p2";
const ROADS: [&str; 6] = ["open", "dim", "bright", "narrow", "full", "sealed"];
const CASES: [&str; 5] = ["off", "weak", "forward", "reverse", "spring"];
const LEVELS: [&str; 8] = ["raw", "p14", "p12", "p10", "p8", "p6", "p4", "p2"];
const N: usize = 64;
const LIMIT: usize = 24 * N;
const TARGET: f64 = 0.04;
const WAKE: f64 = 0.002;

fn setup(road: &str, case: &str) -> Result<Setup> {
    let mut s = Setup {
        n: N,
        gap: None,
        tap: 0.01,
        ..Setup::default()
    };
    match road {
        "open" => (),
        "dim" => s.dose = 0.24,
        "bright" => s.dose = 0.26,
        "narrow" => s.gap = Some((0.012, 0.002)),
        "full" => s.tap = 1.,
        "sealed" => s.tap = 0.,
        _ => return Err(USAGE.into()),
    }
    if case != "spring" {
        s.load.spring = Spring::Free;
        s.load.gear = match case {
            "off" => 0.,
            "weak" => 0.25,
            "forward" => 1.,
            "reverse" => -1.,
            _ => return Err(USAGE.into()),
        };
    }
    Ok(s)
}

fn family(class: &str) -> Result<impl Iterator<Item = &'static str>> {
    let signed = match class {
        "signed" => true,
        "aligned" => false,
        _ => return Err(USAGE.into()),
    };
    Ok(CASES
        .into_iter()
        .filter(move |&name| signed || name != "reverse"))
}

fn absorbed(r: &Reading) -> f64 {
    r.received.iter().copied().collect::<Sum>().get()
}

// A raw word is positive IEEE binary64. A coarse word counts whole units
// of 10^-p, rounded to nearest with ties up. Even the existence of a plane
// is withheld if its measured energy rounds to zero.
#[derive(Clone, Copy)]
struct Gauge(Option<f64>);
impl Gauge {
    fn new(level: &str) -> Result<Self> {
        if !LEVELS.contains(&level) {
            return Err(USAGE.into());
        }
        Ok(Self(if level == "raw" {
            None
        } else {
            Some(10_f64.powi(level[1..].parse()?))
        }))
    }
    fn sample(self, e: f64) -> Option<u64> {
        let value = match self.0 {
            None => e.to_bits(),
            Some(scale) => (e * scale).round() as u64,
        };
        (value != 0).then_some(value)
    }
    fn decode(self, line: &str) -> Result<u64> {
        if line.len() != 16 || !line.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("expected one positive sensor word".into());
        }
        let word = u64::from_str_radix(line, 16)?;
        let e = match self.0 {
            None => f64::from_bits(word),
            Some(scale) => word as f64 / scale,
        };
        if !(e > 0. && e <= 1.) {
            return Err("invalid sensor word".into());
        }
        Ok(word)
    }
}

// The actual sender does not inspect the recipient. In particular there is
// no prefix header, timestamp, idle frame, episode boundary or end marker.
fn emit(s: Setup, gauge: Gauge, mut out: impl Write) -> Result<()> {
    let mut world = Harp::new(s)?;
    for _ in 0..LIMIT {
        if let Some(word) = gauge.sample(absorbed(&world.step()?)) {
            writeln!(out, "{word:016x}")?;
            out.flush()?;
        }
    }
    Ok(())
}

struct Candidate {
    world: Harp,
    remaining: usize,
    reached: bool,
}

impl Candidate {
    // A cut is a bound on prediction. Running out of model cannot rule out
    // a hypothesis or certify the action. Only an observed mismatch can.
    fn next(&mut self, gauge: Gauge) -> Result<Option<u64>> {
        while self.remaining > 0 {
            self.remaining -= 1;
            let r = self.world.step()?;
            self.reached |= self.world.pairs()[N - 1].q >= TARGET;
            if let Some(word) = gauge.sample(absorbed(&r)) {
                return Ok(Some(word));
            }
        }
        Ok(None)
    }
}

fn listen(
    road: &str,
    class: &str,
    gauge: Gauge,
    input: impl BufRead,
    mut out: impl Write,
) -> Result<()> {
    let mut models = Vec::new();
    for name in family(class)? {
        models.push(Candidate {
            world: Harp::new(setup(road, name)?)?,
            remaining: LIMIT,
            reached: false,
        });
    }
    let mut sent = false;
    for (i, line) in input.lines().enumerate() {
        let word = gauge.decode(&line?)?;
        if sent {
            continue;
        }
        let mut ready = true;
        let mut k = 0;
        while k < models.len() {
            match models[k].next(gauge)? {
                Some(expected) if expected != word => {
                    models.swap_remove(k);
                    continue;
                }
                Some(_) => ready &= models[k].reached,
                None => ready = false,
            }
            k += 1;
        }
        if models.is_empty() {
            return Err("word outside the calibration family".into());
        }
        if ready {
            writeln!(out, "REACHED {}", i + 1)?;
            out.flush()?;
            sent = true;
        }
    }
    Ok(())
}

// Everything below is a laboratory replay. A section is the state after a
// step. These clock readings never appear in emit or on the reader's input.
#[derive(Debug, PartialEq)]
struct Plane {
    section: usize,
    energy: f64,
}

struct Trial {
    name: &'static str,
    s: Setup,
    planes: Vec<Plane>,
    first: usize,
    min: f64,
    max: f64,
    end: f64,
    zero: usize,
    light: f64,
    outside: f64,
    taken: f64,
    wake: usize,
}

fn trial(road: &str, name: &'static str, rows: &mut String) -> Result<Trial> {
    let s = setup(road, name)?;
    let mut world = Harp::new(s)?;
    let mut planes = Vec::new();
    let (mut first, mut zero, mut wake) = (0, 0, 0);
    let (mut min, mut max) = (0_f64, 0_f64);
    let (mut packet, mut prior) = (0, 0);
    let mut total = Sum::default();
    for section in 1..=LIMIT {
        let r = world.step()?;
        let q = world.pairs()[N - 1].q;
        min = min.min(q);
        max = max.max(q);
        if first == 0 && q >= TARGET {
            first = section;
        }
        let energy = absorbed(&r);
        if zero == 0 && (energy > 0. || r.missed != [0.; 2]) && world.inventory().light() == 0. {
            zero = section;
        }
        if energy > 0. {
            assert!(zero == 0 || zero == section);
            if prior + 1 != section || prior == 0 {
                packet += 1;
            }
            prior = section;
            planes.push(Plane { section, energy });
            total.add(energy);
            if wake == 0 && total.get() >= WAKE {
                wake = section;
            }
            let tally = total.get();
            let axial = world.lamp().axial;
            assert!((tally - (C * axial + s.dose)).abs() < 1e-13);
            writeln!(
                rows,
                "{road},{name},{section},{packet},{},{energy:.16e},{:016x},{tally:.16e},{axial:.16e},{q:.16e},{}",
                planes.len(), energy.to_bits(), (first != 0) as u8
            )?;
        }
    }
    let inv = world.inventory();
    assert!((s.price() - inv.energy()).abs() < 1e-12);
    assert!(inv.momentum().squared() < 1e-24);
    assert_eq!(zero > 0, inv.light() == 0.);
    Ok(Trial {
        name,
        s,
        planes,
        first,
        min,
        max,
        end: world.pairs()[N - 1].q,
        zero,
        light: inv.light(),
        outside: inv.outgoing.iter().sum(),
        taken: total.get(),
        wake,
    })
}

fn child(args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
    let mut process = Command::new(env::current_exe()?)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let write = process.stdin.take().unwrap().write_all(input);
    let out = process.wait_with_output()?;
    if !out.status.success() {
        return Err(format!("child {args:?} failed").into());
    }
    write?;
    Ok(out.stdout)
}

// Independent retrospective check. A competing prefix must already have
// crossed on its own corresponding section. The caller's date is irrelevant.
struct Tape<'a> {
    trial: &'a Trial,
    samples: Vec<(u64, usize)>,
}
impl<'a> Tape<'a> {
    fn new(trial: &'a Trial, gauge: Gauge) -> Self {
        let samples = trial
            .planes
            .iter()
            .filter_map(|p| gauge.sample(p.energy).map(|w| (w, p.section)))
            .collect();
        Self { trial, samples }
    }

    fn wire(&self) -> String {
        let mut bytes = String::new();
        for (word, _) in &self.samples {
            writeln!(bytes, "{word:016x}").unwrap();
        }
        bytes
    }
}

fn names(models: &[&Tape<'_>]) -> String {
    models
        .iter()
        .map(|x| x.trial.name)
        .collect::<Vec<_>>()
        .join("+")
}

fn replay(road: &str, trials: &[Trial], level: &str, table: &mut String) -> Result<()> {
    let gauge = Gauge::new(level)?;
    let tapes: Vec<_> = trials.iter().map(|t| Tape::new(t, gauge)).collect();
    for actual in &tapes {
        let t = actual.trial;
        let case = t.name;
        let bytes = child(&["emit", road, case, level], &[])?;
        if bytes != actual.wire().as_bytes() {
            return Err("emitter and laboratory disagree".into());
        }
        for class in ["aligned", "signed"] {
            let answer = child(&["listen", road, class, level], &bytes)?;
            let eligible: Vec<_> = family(class)?.collect();
            let inside = eligible.contains(&case);
            let mut possible: Vec<_> = tapes
                .iter()
                .filter(|m| eligible.contains(&m.trial.name))
                .collect();
            let mut at_action = String::from("-");
            let (mut row, mut section) = (0, 0);
            for (i, &(word, age)) in actual.samples.iter().enumerate() {
                possible.retain(|m| match m.samples.get(i) {
                    Some(&(w, _)) => w == word,
                    None => true,
                });
                assert!(!possible.is_empty());
                if row == 0
                    && possible.iter().all(|m| {
                        let hit = m.trial.first;
                        hit > 0 && m.samples.get(i).is_some_and(|&(_, when)| hit <= when)
                    })
                {
                    row = i + 1;
                    section = age;
                    at_action = names(&possible);
                }
            }
            let expected = if row == 0 {
                String::new()
            } else {
                format!("REACHED {row}\n")
            };
            if answer != expected.as_bytes() {
                return Err("native decision disagrees with prefix check".into());
            }
            let wrong = section != 0 && (t.first == 0 || t.first > section);
            assert!(!(inside && wrong));
            writeln!(
                table,
                "{road},{case},{class},{level},{},{},{:.16e},{:.16e},{},{:.16e},{:.16e},{:.16e},{},{},{:.16e},{:.16e},{:.16e},{},{},{},{row},{section},{},{at_action},{}",
                inside as u8, t.s.n, t.s.dose, t.s.tap, t.first, t.min, t.max, t.end,
                t.wake, t.zero, t.light, t.outside, t.taken,
                t.planes.len(), actual.samples.len(), bytes.len(), wrong as u8, names(&possible)
            )?;
        }
    }
    Ok(())
}

fn measure(out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let mut table = String::from("road,case,class,resolution,in_class,n,dose,tap,hit,q_min,q_max,q_end,wake,empty,remaining,escaped,absorbed,planes,words,octets,action_word,action_section,false_action,at_action,at_cut\n");
    let mut returns =
        String::from("road,case,section,packet,plane,energy,bits,total,axial,q,reached\n");
    for road in ROADS {
        let trials = CASES
            .into_iter()
            .map(|case| trial(road, case, &mut returns))
            .collect::<Result<Vec<_>>>()?;
        let get = |name: &str| trials.iter().find(|t| t.name == name).unwrap();
        let (forward, reverse) = (get("forward"), get("reverse"));
        assert_eq!(forward.planes, reverse.planes);
        assert_eq!(forward.max, -reverse.min);
        assert_eq!(forward.min, -reverse.max);
        assert_eq!(forward.end, -reverse.end);
        for t in &trials {
            if road == "sealed" {
                assert!(t.planes.is_empty() && t.taken == 0.);
            }
            if matches!(road, "narrow" | "full") {
                assert!(t.zero > 0 && t.light == 0.);
            }
        }
        for level in LEVELS {
            replay(road, &trials, level, &mut table)?;
        }
    }
    for (name, text) in [("port.csv", table), ("returns.csv", returns)] {
        assert!(text.len() < 1_000_000);
        fs::write(out.join(name), text)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [out] if !["emit", "listen"].contains(&out.as_str()) && !out.starts_with('-') => {
            measure(Path::new(out))
        }
        [mode, road, arg, rest @ ..] if rest.len() <= 1 => {
            let gauge = Gauge::new(rest.first().map_or("raw", String::as_str))?;
            match mode.as_str() {
                "emit" => emit(setup(road, arg)?, gauge, io::stdout().lock()),
                "listen" => listen(road, arg, gauge, io::stdin().lock(), io::stdout().lock()),
                _ => Err(USAGE.into()),
            }
        }
        _ => Err(USAGE.into()),
    }
}
