//! Local receiver. Prior to arousal every absorbed unit goes into
//! the clock. A later zero crossing of its velocity seals one bin.
use super::{Mode, Result, TAU};

pub const BINS: usize = 8;
pub type Tape = [f64; BINS];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Waiting,
    Recording,
    Full,
    Spent,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Recording => "recording",
            Self::Full => "full",
            Self::Spent => "spent",
        }
    }
}

/// Threshold and optical receipts in units of whole-sea energy.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub threshold: f64,
    pub loss: f64,
    pub turns: f64,
    pub pilot: f64,
    pub recording: f64,
    /// Optional local activity shutter from the earlier moving eye.
    pub shutter: bool,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            threshold: 1e-6,
            loss: 0.04,
            turns: 1.,
            pilot: 0.15,
            recording: 0.65,
            shutter: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Eye {
    law: Clock,
    hop: f64,
    angle: f64,
    decay: f64,
    status: Status,
    spring: Mode,
    heat: f64,
    tape: Tape,
    sealed: usize,
}

impl Eye {
    pub fn new(law: Clock, dt: f64, hop: f64) -> Result<Self> {
        if !(1e-12..=1.).contains(&law.threshold)
            || !(0.0..=100.).contains(&law.loss)
            || !(0.0..=1.).contains(&law.pilot)
            || !(0.0..=1.).contains(&law.recording)
            || !(1e-7..=1.).contains(&dt)
            || !(0.0..=1.).contains(&hop)
            || hop == 0.
            || !(0.0..=0.25).contains(&(dt * law.turns))
            || law.turns == 0.
        {
            return Err("invalid local clock or sheet transmission");
        }
        Ok(Self {
            law,
            hop,
            angle: TAU * law.turns * dt,
            decay: (-law.loss * dt).exp(),
            status: Status::Waiting,
            spring: Mode::default(),
            heat: 0.,
            tape: [0.; BINS],
            sealed: 0,
        })
    }

    pub fn status(&self) -> Status {
        self.status
    }
    pub fn sealed(&self) -> usize {
        self.sealed
    }
    /// The only readable message. Even a partially paid last bin is hidden.
    pub fn tape(&self) -> Option<Tape> {
        (self.status == Status::Full).then_some(self.tape)
    }
    pub fn clock_energy(&self) -> f64 {
        self.spring.energy()
    }
    pub fn heat(&self) -> f64 {
        self.heat
    }
    /// Diagnostic only. Includes any unfinished payment.
    pub fn stored(&self) -> f64 {
        self.tape.iter().sum()
    }

    pub(super) fn fraction(&self, density: f64) -> f64 {
        let aperture = if self.law.shutter {
            (2. * (density - 2.5)).clamp(0., 1.)
        } else {
            1.
        };
        let transmission = aperture
            * match self.status {
                Status::Waiting => self.law.pilot,
                Status::Recording => self.law.recording,
                _ => 0.,
            };
        // A ray retained in this cell can be offered more than once.
        // Give a visit the same total chance when a smaller dt lowers hop.
        let x = self.hop * transmission;
        x / (1. - transmission + x)
    }

    pub(super) fn pay(&mut self, paid: f64, density: f64) {
        let before = self.clock_energy();
        self.spring.attenuate(self.decay);
        self.heat += before - self.clock_energy();
        match self.status {
            Status::Waiting => {
                // A spring initially at rest. Deposit until it can turn.
                let seed = self.clock_energy() + paid;
                self.spring.displacement = seed.sqrt();
                if seed >= self.law.threshold {
                    self.status = Status::Recording;
                }
            }
            Status::Recording => {
                self.tape[self.sealed] += paid;
                if self.clock_energy() < self.law.threshold * 0.25 {
                    self.status = Status::Spent;
                    return;
                }
                let phase = self.angle * (0.8 + 0.4 * density / (1. + density));
                let v = self.spring.velocity;
                self.spring.rotate(phase.sin_cos());
                if (v < 0. && self.spring.velocity >= 0.) || (v > 0. && self.spring.velocity <= 0.)
                {
                    self.sealed += 1;
                    if self.sealed == BINS {
                        self.status = Status::Full;
                    }
                }
            }
            Status::Full | Status::Spent => debug_assert_eq!(paid, 0.),
        }
    }
}
