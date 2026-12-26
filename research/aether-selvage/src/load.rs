//! Two alternative matched terminations of the same four endpoint
//! velocities. A continuous fraction pays a travelling report. Clocks
//! and marks are absent from both the damping and the emission laws.
use crate::{Pair, Result};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Load {
    Ports,
    /// A single isotropic termination with complementary resistances.
    Drag(f64),
}
impl Load {
    pub fn rates(self, ports: Pair) -> Pair {
        match self {
            Self::Ports => ports,
            Self::Drag(k) => {
                let p = ports.sum();
                let fast = p / (p + k * k);
                Pair(p * fast, p * (1. - fast))
            }
        }
    }
    pub fn names(self) -> [&'static str; 2] {
        match self {
            Self::Ports => ["A", "B"],
            Self::Drag(_) => ["fast", "slow"],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Installation {
    pub load: Load,
    /// Mechanical work in a complete stroke.
    pub price: f64,
    /// Optical energy emitted per complete stroke, including the
    /// proportional part of every unfinished stroke.
    pub report: f64,
}
impl Installation {
    pub const SEPARATE: Self = Self {
        load: Load::Ports,
        price: 1.,
        report: 0.,
    };
    pub const JOINED: Self = Self {
        load: Load::Drag(0.125),
        price: 0.75,
        report: 0.,
    };
    pub const FLIGHT: f64 = 1.;
    pub const MOBILITY: f64 = 4.;
    pub fn validate(self) -> Result<()> {
        if matches!(self.load,Load::Drag(k) if !(0.01..=1.).contains(&k))
            || !(0.25..=2.).contains(&self.price)
            || !(self.report == 0. || (1e-6..=1.).contains(&self.report))
        {
            return Err("unsupported load or cost");
        }
        Ok(())
    }
    /// The receiving slider moves a distance m times the energy
    /// launched on that line. The ray carrying the first mark has
    /// precisely this extra flight. No light means no remote evidence.
    pub fn notice(self, local: f64) -> Option<f64> {
        (self.report > 0.).then_some(local + Self::FLIGHT + Self::MOBILITY * self.report)
    }
    pub fn kept(self) -> f64 {
        self.price / (self.price + self.report)
    }
    pub fn rate(self, ports: Pair) -> Payment {
        let p = self.load.rates(ports);
        let sent = p * (self.report / (self.price + self.report));
        let drag = |power: f64| {
            let a = Self::MOBILITY * power;
            power * a / (1. + a)
        };
        let heat = Pair(drag(sent.0), drag(sent.1));
        Payment {
            work: p * self.kept(),
            sent,
            heat,
            delivered: sent - heat,
        }
    }
}

/// Each optical item below refers to the eventual disposition of rays
/// already sent, indexed by emission time. Heat + delivered = sent.
#[derive(Clone, Copy, Default, Debug)]
pub struct Payment {
    pub work: Pair,
    pub sent: Pair,
    pub heat: Pair,
    pub delivered: Pair,
}
impl Payment {
    pub(crate) fn add(self, d: Self, h: f64) -> Self {
        Self {
            work: self.work + d.work * h,
            sent: self.sent + d.sent * h,
            heat: self.heat + d.heat * h,
            delivered: self.delivered + d.delivered * h,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Marks(pub [Option<f64>; 2]);
impl Marks {
    pub(crate) fn update(&mut self, price: f64, t: f64, u: f64, before: Pair, after: Pair) {
        for (i, (a, b)) in [(before.0, after.0), (before.1, after.1)]
            .into_iter()
            .enumerate()
        {
            if self.0[i].is_none() && a < price && b >= price {
                self.0[i] = Some(t + (u - t) * (price - a) / (b - a));
            }
        }
    }
}
