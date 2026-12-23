//! Four passive paths. No scheduling, test of coincidence or choice of
//! which instant to read. An amplitude x carries x² units of work.
use crate::{
    field::Flash,
    glass::{Glass, Receiver, Release},
};

pub fn amplitude(pulse: Option<Flash>) -> f64 {
    pulse.map_or(0., |f| f64::from(f.port) * f.work.sqrt())
}
fn pulse(x: f64) -> Option<Flash> {
    (x != 0.).then_some(Flash {
        port: if x < 0. { -1 } else { 1 },
        work: x * x,
    })
}

pub fn mix([u, v, z, d]: [f64; 4]) -> [f64; 4] {
    let (p, q, r, s) = (u + v, u - v, z + d, z - d);
    [p + r, p - r, q + s, q - s].map(|x| 0.5 * x)
}

pub struct Pair {
    ends: [Receiver; 2],
}
pub struct Delivery {
    pub ends: [Release; 2],
    pub rejected: f64,
}
impl Pair {
    pub fn cold(glass: Glass) -> Self {
        Self {
            ends: [Receiver::cold(glass); 2],
        }
    }
    pub fn step(&mut self, offers: [Option<Flash>; 4]) -> Delivery {
        self.try_step(offers).expect("unresolved arm")
    }
    /// An under-resolved arm prevents either update from taking effect.
    pub fn try_step(&mut self, offers: [Option<Flash>; 4]) -> Option<Delivery> {
        let out = mix(offers.map(amplitude));
        let mut trial = self.ends;
        let ends = [
            trial[0].try_step(pulse(out[0]))?,
            trial[1].try_step(pulse(out[1]))?,
        ];
        self.ends = trial;
        Some(Delivery {
            ends,
            rejected: out[2] * out[2] + out[3] * out[3],
        })
    }
    pub fn energy(&self) -> f64 {
        self.ends[0].energy() + self.ends[1].energy()
    }
    /// Bench controls. Both operations leave the flying light untouched.
    pub fn clear(&mut self) -> f64 {
        self.ends.iter_mut().map(Receiver::clear_motion).sum()
    }
    pub fn exchange(&mut self) {
        let [left, right] = &mut self.ends;
        left.swap_motion(right);
    }
}

/// A fixed four-port connection. Three exits from the primary field drive
/// the junction. The fourth inlet is cold. Every unused output is lost.
pub struct Feed {
    pub pulses: [Option<Flash>; 4],
    pub unused: f64,
}

pub fn advance(world: &mut crate::field::World) -> Feed {
    let b = world.bonds;
    let terminals = [b.index(0, 0), b.index(1, 0), b.index(3, 0)];
    let mut feed = Feed {
        pulses: [None; 4],
        unused: 0.,
    };
    world.inspect(false, |i, c| {
        if let Some(f) = c.flash() {
            if let Some(k) = terminals.iter().position(|j| *j == i) {
                feed.pulses[k] = Some(f);
            } else {
                feed.unused += f.work;
            }
        }
    });
    feed
}

pub const PRICE: f64 = 1. / 8192.;
pub const DRAW: f64 = 117. / 128.;

/// One possible stroke per pulse, with no memory of other pulses.
/// The remaining energy leaves through an absorbing load.
pub fn stroke(output: Option<Flash>) -> i8 {
    match output {
        Some(f) if f.work >= PRICE => f.port,
        _ => 0,
    }
}

pub fn material(load: f64) -> Glass {
    Glass {
        scale: 1. / 4096.,
        material: crate::field::Material {
            load,
            ..crate::field::Material::default()
        },
        ..Glass::default()
    }
}
