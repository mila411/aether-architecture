//! What can happen at one aperture. No lattice, site, solver, flight
//! time, exposure, stored transcript or apparatus on the other side.
use crate::medium::Light;
use crate::record::Sample;

pub const GAIN: u32 = 4096;
pub type Ports = [i32; 2];

pub fn ports(got: Light) -> Ports {
    let [_, _, a, b] = Sample {
        sent: Light::DARK,
        got,
    }
    .read(GAIN)
    .expect("optical scale")
    .0;
    [a, b]
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Sign {
    Plus,
    Minus,
}
impl Sign {
    pub fn amplitude(self) -> f64 {
        match self {
            Self::Plus => 2.,
            Self::Minus => -2.,
        }
    }
    pub fn word(self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Minus => "-",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Send(Light),
    Last(Light),
    Stop,
}
#[derive(Debug, Clone, Copy)]
enum Phase {
    Start,
    Wait(bool),
    Second,
    Done,
}
#[derive(Debug)]
pub struct Writer {
    phase: Phase,
    sign: Sign,
}
impl Writer {
    pub fn new(sign: Sign) -> Self {
        Self {
            phase: Phase::Start,
            sign,
        }
    }
    pub fn act(&mut self, arrival: Ports) -> Action {
        use Action::*;
        use Phase::*;
        let x = self.sign.amplitude();
        let (phase, act) = match self.phase {
            Start => (Wait(false), Send(Light::new(0.125, -0.125))),
            Wait(odd) if arrival == [0, 0] => (Wait(!odd), Send(Light::DARK)),
            Wait(true) if arrival == [-512, 512] => (Second, Send(Light::new(x, 0.))),
            Wait(false) if arrival == [-512, 512] => (Done, Last(Light::new(x, x))),
            Second => (Done, Last(Light::new(0., x))),
            _ => (Done, Stop),
        };
        self.phase = phase;
        act
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reception {
    Wait,
    Conflict,
    Read(Sign),
}
pub fn read([a, b]: Ports) -> Reception {
    use Reception::*;
    match (a.signum(), b.signum()) {
        (0, 0) => Wait,
        (1, -1) | (-1, 1) => Conflict,
        (1, _) | (_, 1) => Read(Sign::Minus),
        _ => Read(Sign::Plus),
    }
}
