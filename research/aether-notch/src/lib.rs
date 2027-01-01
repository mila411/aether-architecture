#![forbid(unsafe_code)]
//! A finite mechanical recorder on the Cradle warm line.
//! Position and momentum are the only lasting state. Transfers and
//! substep extrema are returned to the caller and cannot cause a move.

pub mod carry;
pub mod lab;
pub mod scenes;
pub mod study;
mod turn;
pub mod twins;

use aether_cradle::{
    joint::{Joint, Jointed},
    lab::Source,
    Cradle, Flow, Setting, State, F,
};
use turn::Load;

pub const TEMP: f64 = 20. / 235.;
pub const END: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reader {
    /// Coupling of the output spring to the relative displacement.
    pub ratio: f64,
    /// Reciprocal square root of the output mass. Unit stiffness.
    pub omega: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ends {
    Linear,
    Alike,
    Turned,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Design {
    pub rate: usize,
    pub probe_first: bool,
    pub inside: bool,
    pub ends: Ends,
    pub depth: usize,
    /// Support displacement per scaled extension f of the old F spring.
    pub lever: f64,
    /// Inverse square root of the recorder mass. Unit stiffness.
    pub omega: f64,
    /// Distance from the middle minimum to either ridge.
    pub ridge: f64,
    pub single: bool,
    pub reader: Option<Reader>,
}
impl Default for Design {
    fn default() -> Self {
        Self {
            rate: 32,
            probe_first: false,
            inside: false,
            ends: Ends::Turned,
            depth: 2,
            lever: 0.5,
            omega: 1.,
            ridge: 0.75,
            single: false,
            reader: None,
        }
    }
}
impl Design {
    pub fn detached(self) -> Self {
        Self { lever: 0., ..self }
    }
    pub fn middle(self) -> Self {
        Self {
            single: true,
            ..self
        }
    }
    pub fn barrier(self) -> f64 {
        0.5 * self.ridge * self.ridge
    }
    pub fn well(self, x: f64) -> i8 {
        if self.single || x.abs() <= self.ridge {
            0
        } else if x > 0. {
            1
        } else {
            -1
        }
    }
    pub fn rest(self, x: f64) -> f64 {
        f64::from(self.well(x)) * 2. * self.ridge
    }
    /// Same support and chamber size for every fixture.
    pub fn line(self) -> Result<Jointed, &'static str> {
        let j = Joint::UPRIGHT;
        let pair = match self.ends {
            Ends::Linear => [Joint::STANDARD; 2],
            Ends::Alike => [j; 2],
            Ends::Turned => [j, j.turned()],
        };
        Jointed::new(
            Setting {
                rate: self.rate,
                swapped: self.probe_first,
                ..Cradle::tuned().setting()
            },
            self.depth,
            pair,
        )
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pair {
    /// Relative extension and mass-scaled speed.
    pub q: f64,
    pub p: f64,
}
impl Pair {
    pub fn energy(self) -> f64 {
        0.5 * (self.p * self.p + self.q * self.q)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    pub line: State,
    /// x = recorder position minus lever times f.
    pub ink: Pair,
    /// s = output position minus ratio times x.
    pub output: Pair,
}
impl World {
    pub fn reverse(&mut self) {
        self.line.reverse();
        self.ink.p = -self.ink.p;
        self.output.p = -self.output.p;
    }
    pub fn f(&self) -> f64 {
        self.line.spring(F)
    }
    pub fn follower(&self) -> f64 {
        self.line.pair(F)
    }
    pub fn side(&self, d: Design) -> i8 {
        d.well(self.ink.q)
    }
    pub fn record_energy(&self, d: Design) -> f64 {
        let delta = self.ink.q - d.rest(self.ink.q);
        0.5 * (self.ink.p * self.ink.p + delta * delta)
    }
    /// A frozen support and removal of the reader would leave the
    /// recorder trapped in its present well. This is a diagnostic.
    pub fn confined(&self, d: Design) -> bool {
        self.record_energy(d) < d.barrier()
    }
    pub fn position(&self, d: Design) -> f64 {
        self.ink.q + d.lever * self.f()
    }
    pub fn output_position(&self, d: Design) -> f64 {
        self.output.q + d.reader.map_or(0., |a| a.ratio) * self.ink.q
    }
    pub fn energy(&self, d: Design) -> f64 {
        self.line.energy() + self.record_energy(d) + self.output.energy()
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Transfer {
    pub sent: f64,
    pub back: f64,
}
impl Transfer {
    fn add(&mut self, w: f64) {
        self.sent += w.max(0.);
        self.back += (-w).max(0.);
    }
    pub fn net(self) -> f64 {
        self.sent - self.back
    }
}

/// External observations over one tick, including the interiors of
/// all elementary turns. These counters are absent from World.
#[derive(Default, Clone, Copy, Debug)]
pub struct Observed {
    pub port: Transfer,   // U, V and all descendants
    pub tip: Transfer,    // F and its descendants
    pub pen: Transfer,    // new mass and optional reader
    pub load: Transfer,   // reader only
    pub peak: f64,        // max |f| along the split trajectory
    pub highest: f64,     // max F pair energy on that trajectory
    pub crossings: usize, // ridge transmissions during this tick
    pub first: i8,        // first outer side entered this tick
}
pub struct Machine {
    design: Design,
    line: Jointed,
    load: Load,
}
impl Machine {
    pub fn new(d: Design) -> Result<Self, &'static str> {
        let valid = |omega| (0.025..=8.).contains(&omega);
        if !(16..=4096).contains(&d.rate)
            || !(0.05..=4.).contains(&d.ridge)
            || !(0.0..=4.).contains(&d.lever)
            || !valid(d.omega)
            || d.reader
                .is_some_and(|r| !(0.0..=2.).contains(&r.ratio) || !valid(r.omega))
        {
            return Err("unsupported clock or load");
        }
        Ok(Self {
            design: d,
            line: d.line()?,
            load: Load::new(d),
        })
    }
    pub fn design(&self) -> Design {
        self.design
    }
    pub fn write(&self, x: &World, src: Source, cost: f64) -> World {
        World {
            line: self.line.write(&x.line, src, cost),
            ink: x.ink,
            output: x.output,
        }
    }
    pub fn receive(&self, x: &World) -> f64 {
        self.line.received(&x.line) + x.record_energy(self.design) + x.output.energy()
    }
    fn advance<const REPORT: bool>(&self, x: &mut World) -> Observed {
        let mut port = Flow::default();
        let mut a = Observed::default();
        let World { line, ink, output } = x;
        assert!(self.design.reader.is_some() || *output == Pair::default());
        self.line.with_load(line, &mut port, |z| {
            self.load.half::<REPORT>(z, ink, output, &mut a)
        });
        a.port = Transfer {
            sent: port.out,
            back: port.back,
        };
        a
    }
    pub fn step(&self, x: &mut World) {
        self.advance::<false>(x);
    }
    pub fn measure(&self, x: &mut World) -> Observed {
        self.advance::<true>(x)
    }
}
