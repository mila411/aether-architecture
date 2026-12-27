//! The only moving parts of a closed trial. No past outputs are retained.
use crate::{
    contact::{Contact, Material, Motion, Strip},
    width, Line, Result,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Clamp,
    Load(f64),
}
impl End {
    pub const FREE: Self = Self::Load(0.);
    pub const DUMP: Self = Self::Load(1.);
    pub fn scatter(self, a: f64) -> Result<(f64, f64)> {
        match self {
            Self::Clamp => Ok((-a, 0.)),
            Self::Load(d) if (0.0..=128.).contains(&d) => {
                let u = 2. * a / (1. + d);
                Ok((u - a, d * u * u))
            }
            _ => Err("invalid remote impedance"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Mount {
    pub law: Material,
    /// One-way flight in the side guide.
    pub length: f64,
    pub end: End,
}

impl Mount {
    pub fn make(self, n: usize) -> Result<Circuit> {
        self.start(n, Motion::default())
    }
    /// A prepared body on two empty guide legs. Only the initial data differ.
    pub fn start(self, n: usize, state: Motion) -> Result<Circuit> {
        self.end.scatter(0.)?;
        let contact = self.law.contact()?;
        if !contact.valid_motion(state) {
            return Err("invalid initial motion");
        }
        Ok(Circuit {
            h: width(n)?,
            contact,
            end: self.end,
            state,
            out: Line::new(n, self.length)?,
            back: Line::new(n, self.length)?,
        })
    }
}

pub struct Circuit {
    h: f64,
    contact: Contact,
    end: End,
    state: Motion,
    out: Line<1>,
    back: Line<1>,
}

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub incident: [f64; 2],
    pub step: Strip,
    pub far_heat: f64,
    pub screen: f64,
}

impl Circuit {
    pub fn motion(&self) -> Motion {
        self.state
    }
    pub fn energy_in_flight(&self) -> [f64; 2] {
        [self.out.energy(), self.back.energy()]
    }
    pub fn step(&mut self, a: f64) -> Result<Sample> {
        self.screen(a, true)
    }
    /// Laboratory diversion on emission. The main experiment always passes.
    pub(crate) fn screen(&mut self, a: f64, pass: bool) -> Result<Sample> {
        let [side] = self.back.arriving();
        let incident = [a, side];
        let step = self.contact.advance(self.state, incident, self.h)?;
        let [far] = self.out.arriving();
        let (r, loss) = self.end.scatter(far)?;
        self.state = step.after;
        self.out.send([if pass { step.out[1] } else { 0. }]);
        self.back.send([r]);
        let screen = if pass {
            0.
        } else {
            self.h * step.out[1] * step.out[1]
        };
        Ok(Sample {
            incident,
            step,
            far_heat: self.h * loss,
            screen,
        })
    }
}
