//! One end of a unit-impedance line. Incoming a and outgoing b give
//! velocity a+b and force a-b. No reflection coefficient is installed.
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub mass: f64,
    pub stiffness: f64,
    pub resistance: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Fixed,
    Moving(Material),
}

impl End {
    pub const MATCHED: Self = Self::new(0., 0., 1.);
    pub const fn new(mass: f64, stiffness: f64, resistance: f64) -> Self {
        Self::Moving(Material {
            mass,
            stiffness,
            resistance,
        })
    }
    pub fn validate(self) -> Result<()> {
        if let Self::Moving(m) = self {
            if !((0.0..=128.).contains(&m.stiffness)
                && (0.0..=64.).contains(&m.resistance)
                && ((1e-5..=64.).contains(&m.mass) || (m.mass == 0. && m.stiffness == 0.)))
            {
                return Err("invalid load");
            }
        }
        Ok(())
    }
    pub fn at_rest(self) -> Result<Body> {
        self.validate()?;
        Ok(Body {
            end: self,
            x: 0.,
            v: 0.,
            dissipated: 0.,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    end: End,
    x: f64,
    v: f64,
    dissipated: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub outgoing: f64,
    pub velocity: f64,
    /// Extracted work before choosing a heat or shaft termination.
    pub removed: f64,
    pub residual: f64,
}
impl Body {
    pub fn end(self) -> End {
        self.end
    }
    pub fn position(self) -> f64 {
        self.x
    }
    pub fn speed(self) -> f64 {
        self.v
    }
    pub fn kinetic(self) -> f64 {
        match self.end {
            End::Moving(m) => 0.5 * m.mass * self.v * self.v,
            End::Fixed => 0.,
        }
    }
    pub fn elastic(self) -> f64 {
        match self.end {
            End::Moving(m) => 0.5 * m.stiffness * self.x * self.x,
            End::Fixed => 0.,
        }
    }
    pub fn stored(self) -> f64 {
        self.kinetic() + self.elastic()
    }
    pub fn removed(self) -> f64 {
        self.dissipated
    }

    /// Let a damper disengage. Neither speed nor position is reset.
    pub fn uncouple(&mut self) {
        if let End::Moving(ref mut m) = self.end {
            m.resistance = 0.;
        }
    }

    /// The exact energy identity of the midpoint update holds for
    /// each incident strip, even when a dark spring is radiating.
    pub fn accept(&mut self, a: f64, h: f64) -> Result<Contact> {
        if !(h > 0. && h <= 0.125 && a.abs() <= 64.) {
            return Err("invalid load strip");
        }
        let mut next = *self;
        let (velocity, removed) = match self.end {
            End::Fixed => (0., 0.),
            End::Moving(m) => {
                let u = (2. * m.mass * self.v + h * (2. * a - m.stiffness * self.x))
                    / (2. * m.mass + h * (1. + m.resistance + 0.5 * h * m.stiffness));
                next.x += h * u;
                next.v = if m.mass == 0. { u } else { 2. * u - self.v };
                (u, h * m.resistance * u * u)
            }
        };
        let outgoing = velocity - a;
        let residual =
            h * (a * a - outgoing * outgoing) - removed - (next.stored() - self.stored());
        next.dissipated += removed;
        if !(residual.abs() < 3e-12 && next.x.is_finite() && next.dissipated.is_finite()) {
            return Err("load did not balance");
        }
        *self = next;
        Ok(Contact {
            outgoing,
            velocity,
            removed,
            residual,
        })
    }
}
