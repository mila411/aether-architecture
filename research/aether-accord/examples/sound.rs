#![forbid(unsafe_code)]
//! The laboratory can choose histories and measure displacements.
//! Neither the constitutive law nor an instrument gets a row number.
use aether_accord::{circuit::*, *};
#[path = "sound/match_paths.rs"]
mod match_paths;

#[path = "sound/blind.rs"]
mod blind;
#[path = "sound/challenge.rs"]
mod challenge;
#[path = "sound/finite.rs"]
mod finite;
#[path = "sound/fork.rs"]
mod fork;
#[path = "sound/loaded.rs"]
mod loaded;
#[path = "sound/mark.rs"]
mod mark;
#[path = "sound/origin.rs"]
mod origin;
#[path = "sound/separate.rs"]
mod separate;
#[path = "sound/transit.rs"]
mod transit;
#[path = "sound/trials.rs"]
mod trials;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("trace") => match_paths::trace(),
        Some("blocks") => match_paths::blocks(),
        Some("domain") => match_paths::domain(),
        Some("probes") => challenge::probes(),
        Some("aliases") => challenge::aliases(),
        Some("shocks") => challenge::shocks(),
        Some("reservoir") => finite::reservoir(),
        Some("balance") => fork::balance(),
        Some("readback") => fork::readback(),
        Some("cadence") => separate::cadence(),
        Some("twins") => blind::twins(),
        Some("aperture") => blind::aperture(),
        Some("asking") => blind::asking(),
        Some("marking") => mark::marking(),
        Some("reversal") => mark::reversal(),
        Some("occupation") => mark::occupation(),
        Some("antipodes") => mark::antipodes(),
        Some("failures") => trials::failures(),
        Some("returns") => trials::returns(),
        Some("traffic") => trials::traffic(),
        Some("repair") => loaded::repair(),
        Some("boundary") => origin::boundary(),
        Some("orientation") => mark::orientation(),
        Some("transit") => transit::transit(),
        _ => {
            eprintln!("select a table name from docs/accord/README.md");
            std::process::exit(2)
        }
    }
}

const WIDTH: usize = 64;
const BLOCKS: usize = 16;
const LENGTH: usize = WIDTH * BLOCKS;
const PAST: usize = 144;

fn frac(x: f64, y: f64) -> String {
    if y > 0. {
        (x / y).to_string()
    } else {
        String::new()
    }
}

#[derive(Default, Clone, Copy)]
struct Audit {
    input: f64,
    exit: f64,
    peak: f64,
}
impl Audit {
    fn book(&mut self, was: f64, input: f64, left: f64, exit: f64) {
        let full = was + input;
        let err = (full - left - exit).abs() / full.max(1.);
        assert!(err < 2e-13, "unpaid step {err:e}");
        self.input += input;
        self.exit += exit;
        self.peak = self.peak.max(err);
    }
    fn run(&mut self, c: &mut Circuit, x: Light) -> Reading {
        let before = c.energy();
        let r = c.contact(x);
        self.book(before, power(x), c.energy(), r.exported());
        r
    }
}

fn past(i: usize, lengths: [usize; 2]) -> Light {
    lengths.map(|n| if i <= n { H } else { DARK })
}

fn prepared(wiring: Wiring, flight: usize, lengths: [usize; 2]) -> (Circuit, Audit) {
    let mut c = Circuit::new(wiring, flight);
    let mut audit = Audit::default();
    for i in 1..=PAST {
        audit.run(&mut c, past(i, lengths));
    }
    (c, audit)
}

fn varied(n: usize) -> Ray {
    // Fixed, reproducible, irregular changes of polarization and sign.
    [
        H,
        V,
        -H,
        H.turn(1.),
        -V,
        V.turn(-1.),
        H,
        -V.turn(1.),
        -H,
        H,
        V,
    ][(n * n / 7 + 3 * n + 1) % 11]
}

fn readout(name: &str, n: usize) -> Light {
    match name {
        "tone" => [H; 2],
        "change" => [varied(n); 2],
        "phase" => [H, H.turn(0.125)],
        "loss" => [H, H * 0.875],
        "late" => [varied(n), if n == 1 { DARK } else { varied(n - 1) }],
        "crossed" => [H, V],
        "dark" => [DARK; 2],
        _ => panic!("unknown drive"),
    }
}

#[derive(Default, Clone, Copy)]
struct Block {
    first: f64,
    second: f64,
    minus: f64,
    plus: f64,
    start: [f64; 2],
    delta: [f64; 2],
    count: usize,
}
impl Block {
    fn new(c: &Circuit) -> Self {
        Self {
            start: c.paths.map(|s| s.q),
            ..Self::default()
        }
    }
    fn add(&mut self, c: &Circuit, r: Reading) {
        self.first += r.arms[0].energy();
        self.second += r.arms[1].energy();
        self.plus += r.plus.energy();
        self.minus += r.minus.energy();
        self.count += 1;
        self.delta = std::array::from_fn(|i| c.paths[i].q - self.start[i]);
    }
    fn total(self) -> f64 {
        self.first + self.second
    }
    fn matched(self) -> bool {
        self.first.min(self.second) >= 0.1 * self.count as f64
            && self.delta.iter().all(|d| d.abs() > 0.05)
            && self.minus < 1e-5 * self.total()
    }
}

fn advance(c: &mut Circuit, audit: &mut Audit, k: usize, stream: impl Fn(usize) -> Light) -> Block {
    let mut b = Block::new(c);
    for n in k * WIDTH + 1..=(k + 1) * WIDTH {
        let r = audit.run(c, stream(n));
        b.add(c, r);
    }
    b
}
