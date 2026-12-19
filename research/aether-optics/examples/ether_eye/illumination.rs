//! Prescribed impulsive sources only. No optical detector is placed in
//! the equations of motion. Spatial Z and the internal tilt z are distinct.
use super::Result;
use aether_optics::matter::Volume;

pub fn pulse(x: f64, y: f64, z: f64) -> f64 {
    (1. - (x * x + y * y + z * z) / 6.25).max(0.).powi(3)
}

#[derive(Clone, Copy)]
pub struct Past {
    pub amplitude: f64,
    pub offset: f64,
    pub delay: usize,
}

impl Past {
    pub fn shine(self, v: &mut Volume) -> Result {
        self.across(v, false)
    }

    pub fn across(self, v: &mut Volume, exchange_xy: bool) -> Result {
        v.kick(|[x, y, z], _| {
            let (x, y) = if exchange_xy { (y, x) } else { (x, y) };
            let dz = z - self.offset;
            let rate = self.amplitude * (pulse(x + 3.5, y, dz) - pulse(x - 3.5, y, dz));
            [0., 0., 0., rate]
        })
    }
}

/// Lab-only interventions between the two illuminations.
#[derive(Clone, Copy, PartialEq)]
pub enum Clear {
    None = 0,
    Axial = 1,
    All = 2,
}

#[derive(Clone, Copy)]
pub struct Probe {
    pub split: bool,
    pub strength: f64,
    pub offset: f64,
    pub imbalance: f64,
    pub clear: Clear,
    pub fresh: bool,
}

impl Probe {
    pub const ONE: Self = Self {
        split: false,
        strength: 0.01,
        offset: 0.,
        imbalance: 0.,
        clear: Clear::None,
        fresh: false,
    };
    pub const TWO: Self = Self {
        split: true,
        ..Self::ONE
    };
    pub const NONE: Self = Self {
        strength: 0.,
        ..Self::ONE
    };

    pub fn name(self) -> &'static str {
        if self.strength == 0. {
            "none"
        } else if self.split {
            "split"
        } else {
            "one"
        }
    }

    pub fn shine(self, v: &mut Volume) -> Result {
        self.weighted(v, -(1. + self.imbalance))
    }

    // Relative weight of the lobe at Z=-3. The lobe at Z=+3 has weight 1.
    pub fn weighted(self, v: &mut Volume, weight: f64) -> Result {
        v.kick(|[x, y, z], _| {
            let beam = |shift| pulse(x, y + 4.5, z - self.offset - shift);
            let field = if self.split {
                beam(3.) + weight * beam(-3.)
            } else {
                beam(0.)
            };
            [0., 0., 0., self.strength * field]
        })
    }
}

/// A laboratory intervention on a separate copy. Preserve planar
/// displacement and velocity, hence every site's spin and spin current.
pub fn planar(v: &Volume) -> Result<Volume> {
    let mut sites = v.sites().iter();
    Volume::from_fn(v.side(), v.spacing(), v.law(), |_| {
        let mut s = *sites.next().unwrap();
        s.w = 0.;
        s.rate = 0.;
        s.q[2] = 0.;
        s.p[2] = 0.;
        s
    })
}
