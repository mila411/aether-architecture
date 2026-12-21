//! A symmetric boundary condition for each line. No routing decision
//! depends on light, reserves, a process role or an observer's verdict.
use crate::{energy, Field, Law, Receipt, Sheet, AMBIENT, DARK, N, TAP};

pub const LINES: usize = 3;
pub const FLIGHT: usize = 8;
pub const WIDTH: usize = 32;
pub const FLOOR: f64 = 1e-5;
pub type Sky = [Field; LINES];
pub const NIGHT: Sky = [DARK; LINES];

/// Pilot point. Preserve the initial law separately in Law::default.
pub fn relay() -> Law {
    Law {
        exchange: 0.25,
        gain: 0.18,
        pressure: 1e-6,
        saturation: 0.2,
        ..Law::default()
    }
}

pub fn flash() -> Sky {
    let mut input = NIGHT;
    input[0][0] = 1.;
    input
}

/// The second preparation is a translation, matching opposite parity at
/// its receiver. Apertures determine the symmetry we are testing.
pub fn twins() -> Sky {
    let mut input = flash();
    input[1][1] = 1.;
    input
}

pub fn sum(sky: &Sky) -> f64 {
    sky.iter().map(energy).sum()
}

/// In the spreading optics each ray has its own absorptive channel.
/// Combining powers never relies on choosing a phase. Pack them into
/// an equivalent amplitude only because absorption discards every sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Forward,
    Back,
    Comb,
    Diffuse,
}

impl Route {
    pub fn name(self) -> &'static str {
        match self {
            Self::Forward => "forward",
            Self::Back => "back",
            Self::Comb => "comb",
            Self::Diffuse => "diffuse",
        }
    }
    pub fn split(self, outgoing: &Sky) -> Sky {
        self.after(outgoing, 1. - TAP)
    }
    fn after(self, outgoing: &Sky, send: f64) -> Sky {
        match self {
            Self::Forward | Self::Back => {
                let from = if self == Self::Forward { LINES - 1 } else { 1 };
                std::array::from_fn(|i| outgoing[(i + from) % LINES].map(|x| x * send.sqrt()))
            }
            Self::Comb | Self::Diffuse => {
                let channels = outgoing.map(|line| {
                    // Fixed summation order makes translated rays identical.
                    let mut powers = line.map(|a| a * a);
                    powers.sort_unstable_by(f64::total_cmp);
                    powers.iter().sum::<f64>() * send / (N as f64)
                });
                std::array::from_fn(|i| {
                    let a = channels[(i + LINES - 1) % LINES];
                    let b = channels[(i + 1) % LINES];
                    std::array::from_fn(|j| match self {
                        Self::Diffuse => ((a + b) * 0.5).sqrt(),
                        _ if j % 2 == 0 => a.sqrt(),
                        _ => b.sqrt(),
                    })
                })
            }
        }
    }
}

/// The transport queue has a strictly positive, finite flight. Every
/// launch is delivered exactly once even when a source disappears.
#[derive(Clone)]
pub struct Guides {
    route: Route,
    packets: Vec<Sky>,
    next: usize,
}

impl Guides {
    pub fn new(route: Route, flight: usize, first: Sky) -> Self {
        assert!((1..=4096).contains(&flight));
        let mut packets = vec![NIGHT; flight];
        packets[0] = first;
        Self {
            route,
            packets,
            next: 0,
        }
    }
    /// An intervention changes only future launches. Keep every earlier packet.
    pub fn redirect(&mut self, route: Route) {
        self.route = route;
    }
    pub fn contents(&self) -> f64 {
        self.packets.iter().map(sum).sum()
    }
    pub fn incident(&self) -> Sky {
        self.packets[self.next]
    }
    /// A worker has already debited the full tap and returned any unused light.
    pub fn advance_paid(&mut self, fields: &Sky) {
        self.packets[self.next] = self.route.after(fields, 1.);
        self.next = (self.next + 1) % self.packets.len();
    }
    pub fn advance(&mut self, fields: &Sky) {
        self.packets[self.next] = self.route.split(fields);
        self.next = (self.next + 1) % self.packets.len();
    }
}

#[derive(Clone)]
pub struct World {
    pub sheets: [Sheet; LINES],
    pub guides: Guides,
    pub exports: f64,
    pub initial: f64,
}

#[derive(Clone, Copy)]
pub struct Contact {
    pub input: Sky,
    pub output: [Receipt; LINES],
}

impl World {
    pub fn new(law: Law, route: Route, flight: usize, first: Sky) -> Self {
        let sheet = Sheet::new(law, [AMBIENT; N]).expect("valid material");
        let sheets = std::array::from_fn(|_| sheet.clone());
        Self {
            sheets,
            guides: Guides::new(route, flight, first),
            exports: 0.,
            initial: sheet.total() * LINES as f64 + sum(&first),
        }
    }
    pub fn total(&self) -> f64 {
        self.sheets.iter().map(Sheet::total).sum::<f64>() + self.guides.contents()
    }
    pub fn available(&self) -> f64 {
        self.sheets.iter().map(Sheet::available).sum::<f64>() + self.guides.contents()
    }
    pub fn error(&self) -> f64 {
        (self.initial - self.exports - self.total()).abs()
    }
    pub fn step(&mut self) -> Contact {
        self.expose([true; LINES])
    }
    /// Closing a route after the tap diverts the remaining power to a
    /// dump. It cannot erase in-flight light or the outgoing tap.
    pub fn expose(&mut self, open: [bool; LINES]) -> Contact {
        let input = self.guides.incident();
        let output = std::array::from_fn(|i| self.sheets[i].step(&input[i]));
        let mut launched = NIGHT;
        for i in 0..LINES {
            let p = output[i].field;
            if open[i] {
                launched[i] = p;
                self.exports += TAP * energy(&p);
            } else {
                self.exports += energy(&p);
            }
        }
        self.guides.advance(&launched);
        Contact { input, output }
    }
}

/// Retrospective block reader. It cannot influence the material. A
/// solitary bright block is kept in the peak but earns no episode.
#[derive(Debug, Default, Clone, Copy)]
pub struct Episodes {
    pub first: usize,
    pub last: usize,
    pub runs: usize,
    pub lit: usize,
    pub peak: f64,
    pub light: f64,
    pub blocks: usize,
    above: bool,
}

impl Episodes {
    pub fn push(&mut self, tap: f64, floor: f64) {
        self.blocks += 1;
        self.peak = self.peak.max(tap);
        self.light += tap;
        if tap >= floor && self.above {
            if self.first == 0 {
                self.first = self.blocks - 1;
            }
            if self.last != self.blocks - 1 {
                self.runs += 1;
                self.lit += 1;
            }
            self.last = self.blocks;
            self.lit += 1;
        }
        self.above = tap >= floor;
    }
    pub fn after(&self, other: &Self) -> bool {
        other.last > 0 && self.first > other.last
    }
    pub fn censored(&self) -> bool {
        self.above
    }
}

/// Use paired complete blocks only. Reject an accidental partial block.
pub fn episodes(powers: &[f64], width: usize, floor: f64) -> Episodes {
    assert!(width > 0 && powers.len() % width == 0 && floor > 0.);
    let mut e = Episodes::default();
    for b in powers.chunks_exact(width) {
        e.push(b.iter().sum(), floor);
    }
    e
}
