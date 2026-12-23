//! The experimental host knows both lines. The newly started children
//! receive only the current four codes (judge) or two incoming codes.
use crate::aperture::{ports, Sign};
use crate::bench::Watch;
use crate::medium::{Law, Light, Line};
use crate::peer::Peer;
use crate::protocol::{invalid, Rule};
use crate::record::Sample;
use crate::twins::{self, GAIN};
use std::io;

pub const HORIZON: usize = 96;
fn pair_code([a, b]: [i32; 2]) -> String {
    format!("{a} {b}")
}
pub fn wire(s: Sample) -> String {
    let [a, b, c, d] = s.read(GAIN).expect("in scale").0;
    format!("{a} {b} {c} {d}")
}

#[derive(Debug, Default)]
struct Tape {
    inputs: Vec<String>,
    outputs: Vec<String>,
}
fn ask(worker: &mut Peer, tape: &mut Tape, s: String) -> io::Result<String> {
    let reply = worker.exchange(&s)?;
    tape.inputs.push(s);
    tape.outputs.push(reply.clone());
    Ok(reply)
}

pub struct Standby {
    line: Line,
    native: bool,
    writer: Option<Peer>,
    reader: Option<Peer>,
    last: [i32; 2],
    tape: Tape,
    reading: Tape,
    end: Option<usize>,
    watch: Watch,
    origin: Option<usize>,
    cost: f64,
    out: f64,
}
impl Standby {
    pub fn new(bonds: usize, sign: Sign, native: bool) -> io::Result<Self> {
        Ok(Self {
            line: Line::new(bonds, Law::default()),
            native,
            writer: Some(Peer::open(native, &["write", sign.word()])?),
            reader: None,
            last: [0, 0],
            tape: Tape::default(),
            reading: Tape::default(),
            end: None,
            watch: Watch::default(),
            origin: None,
            cost: 0.,
            out: 0.,
        })
    }
    /// On "last", close the writing process before the new line advances.
    fn step(&mut self, t: usize) -> io::Result<bool> {
        let mut offer = Light::DARK;
        if let Some(w) = self.writer.as_mut() {
            let reply = ask(w, &mut self.tape, pair_code(self.last))?;
            let parts = reply.split_whitespace().collect::<Vec<_>>();
            let [op @ ("send" | "last"), a, b] = parts.as_slice() else {
                return Err(invalid("unexpected standby writer output"));
            };
            let parse = |s: &str| -> io::Result<f64> {
                s.parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && v.abs() <= 2.)
                    .ok_or_else(|| invalid("unsupported offer"))
            };
            offer = Light::new(parse(a)?, parse(b)?);
            if *op == "last" {
                self.writer.take().unwrap().finish()?;
                self.reader = Some(Peer::open(self.native, &["read"])?);
                self.end = Some(t);
            }
        }
        self.cost += offer.energy();
        let law = self.line.law();
        let got = self.line.observe(offer, false, |i, c| {
            if c.deposit() > 0. {
                self.origin.get_or_insert(i);
            }
            if self.origin == Some(i) {
                self.watch.watch(law, t, c);
            }
        });
        self.out += got.energy();
        self.last = ports(got);
        if let Some(r) = self.reader.as_mut() {
            let reply = ask(r, &mut self.reading, pair_code(self.last))?;
            if reply != "wait" {
                self.reader.take().unwrap().finish()?;
            }
        }
        Ok(self
            .origin
            .is_some_and(|i| law.energy(self.line.motion()[i - 1]) > law.stiffness))
    }
    fn result(&self) -> &str {
        self.reading.outputs.last().map_or("?", String::as_str)
    }
    fn audit(&self) -> io::Result<()> {
        if self.writer.is_some()
            || self.reader.is_some()
            || (self.cost - self.out - self.line.energy()).abs() > 1e-10
        {
            return Err(invalid("unfinished or unbalanced standby"));
        }
        Ok(())
    }
}

fn n(t: Option<usize>) -> i64 {
    t.map_or(-1, |x| x as i64)
}

pub fn fresh(bonds: usize, sign: Sign, native: bool) -> io::Result<String> {
    if !(8..=39).contains(&bonds) {
        return Err(invalid("use a line from 8 to 39"));
    }
    let mut b = Standby::new(bonds, sign, native)?;
    for t in 0..HORIZON {
        b.step(t)?;
    }
    b.audit()?;
    Ok(format!(
        "{bonds},{},{},{},{},{},{},{},{},{},{},{},{}",
        sign.word(),
        b.tape.inputs.join("/"),
        b.tape.outputs.join("/"),
        b.reading.inputs.join("/"),
        b.reading.outputs.join("/"),
        n(b.end),
        n(b.watch.paid),
        n(b.watch.turned),
        n(b.watch.lost),
        b.result(),
        b.cost,
        b.out
    ))
}

pub fn ready(world: usize, mode: &str) -> io::Result<(twins::Prepared, usize, f64)> {
    let law = twins::material();
    let sets = twins::aligned(law);
    let q = twins::matched_probe(law, sets[1]);
    let x = match mode {
        "question" | "retain" => q,
        "dark" => 0.,
        "reverse" => -q,
        _ => return Err(invalid("unknown question")),
    };
    let s = sets
        .get(world)
        .ok_or_else(|| invalid("use history 0 or 1"))?;
    Ok((twins::prepare(law, *s, mode != "retain"), s.site, x))
}

pub fn compare(world: usize, mode: &str, rule: Rule, native: bool) -> io::Result<String> {
    let (p, site, x) = ready(world, mode)?;
    let mut line = p.line;
    let law = line.law();
    let mut source = Some(Peer::open(native, &["watch", rule.name()])?);
    let live = law.energy(line.motion()[site - 1]) > law.stiffness;
    let mut worker = None;
    let mut decision = None;
    let mut active = None;
    let mut start = None;
    let mut overlap = 0;
    let mut gap = 0;
    let mut out = 0.;
    let mut tape = Tape::default();
    for t in 0..HORIZON {
        let sent = if t == 0 {
            Light::new(x, 0.)
        } else {
            Light::DARK
        };
        let got = line.step(sent);
        out += got.energy();
        let a = law.energy(line.motion()[site - 1]) > law.stiffness;
        let b = match &mut worker {
            Some(w) => Standby::step(w, t)?,
            None => false,
        };
        if a && b {
            overlap += 1
        }
        if !a && !b {
            gap += 1
        }
        if let Some(r) = source.as_mut() {
            let reply = ask(r, &mut tape, wire(Sample { sent, got }))?;
            if reply != "wait" {
                decision = Some(t);
                active = Some(a);
                source.take().unwrap().finish()?;
                if reply == "replace" {
                    start = Some(t + 1);
                    worker = Some(Standby::new(12, Sign::Plus, native)?);
                }
            }
        }
    }
    if let Some(r) = source {
        r.finish()?;
    }
    if let Some(w) = &worker {
        w.audit()?;
    }
    let b = worker.as_ref();
    let verdict = tape.outputs.last().map(String::as_str).unwrap_or("wait");
    let judgement = match verdict {
        "keep" if live => "right",
        "replace" if !live => "right",
        "keep" | "replace" => "wrong",
        _ => "open",
    };
    let err = p.paid + x * x / 2. - p.collected - p.removed - out - line.energy();
    Ok(format!("{world},{mode},{},{},{},{},{},{},{verdict},{judgement},{},{},{},{},{},{},{overlap},{gap},{},{},{},{},{},{},{},{},{err}",
        rule.name(),tape.inputs.join("/"),tape.outputs.join("/"),u8::from(live),n(decision),active.map_or(-1,i32::from),n(start),
        n(b.and_then(|w|w.watch.born)),n(b.and_then(|w|w.watch.turned)),n(b.and_then(|w|w.watch.lost)),
        b.map_or(".",Standby::result),b.map_or(0.,|w|w.cost),p.paid,p.collected,p.removed,x*x/2.,out,line.energy(),
        b.map_or(0.,|w|w.out),b.map_or(0.,|w|w.line.energy())))
}

pub fn run(native: bool) -> io::Result<()> {
    println!("world,mode,rule,inputs,outputs,above,decision,at_decision,verdict,judgement,start,birth,turn,death,read,added,both,neither,old,prior_out,dump,probe,out,remaining,fresh_out,fresh_remaining,error");
    for world in 0..=1 {
        for mode in ["question", "reverse", "retain", "dark"] {
            for rule in Rule::ALL {
                println!("{}", compare(world, mode, rule, native)?);
            }
        }
    }
    Ok(())
}
