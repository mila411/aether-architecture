//! A split flash and two equal paths. No detector, gate or gain.
use crate::{Light, Medium};

/// One flash is stored at the junction at construction. Its X portion goes
/// into the old sample, the remainder travels as a reference. All later
/// arrivals come from the old sample itself.
#[derive(Clone, Debug)]
pub struct Relay {
    old: Medium,
    flash: Light,
    flight: Light,
}

/// Only the two signed amplitudes in `arrival` reach the new medium.
#[derive(Clone, Copy, Debug)]
pub struct Delivery {
    pub arrival: Light,
    pub escaped_x: f64,
    pub cooled: f64,
}

impl Relay {
    pub fn new(old: Medium, energy: f64, reference_share: f64) -> Result<Self, &'static str> {
        if !(0.0..=1e6).contains(&energy) || !(0.0..=1.).contains(&reference_share) {
            return Err("invalid flash energy or reference fraction");
        }
        Ok(Self {
            old,
            flash: Light {
                x: (energy * (1. - reference_share)).sqrt(),
                y: (energy * reference_share).sqrt(),
            },
            flight: Light::DARK,
        })
    }

    pub fn energy(&self) -> f64 {
        self.old.stock().total() + self.flash.energy() + self.flight.energy()
    }

    pub fn in_flight(&self) -> Light {
        self.flight
    }

    /// Advance by one contact, sending the complete Y field down its path.
    pub fn step(&mut self) -> Delivery {
        let flash = std::mem::take(&mut self.flash);
        let exit = self.old.contact(Light { x: flash.x, y: 0. });
        let arrival = std::mem::replace(
            &mut self.flight,
            Light {
                x: flash.y,
                y: exit.light.y,
            },
        );
        Delivery {
            arrival,
            escaped_x: exit.light.x,
            cooled: exit.cooled,
        }
    }
}
