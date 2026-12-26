//! A massless contact between four transverse guides. Its two sliders
//! retreat under optical stress. The two bearings turn under the forces
//! on the output guides. No observer or exposure boundary enters here.
use crate::{Pair, Result};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    /// Rest lengths of the B and C feeders.
    pub length: Pair,
    /// Inverse drag of each slider. Zero holds that end fixed.
    pub mobility: Pair,
    /// Inverse inertias of the divider and the relative twist.
    pub inverse: Pair,
    /// Viscous loading on both bearings.
    pub brake: f64,
    /// Velocity of the supplied platform along B. C runs the other way.
    pub drift: f64,
    /// Initial values of the divider angle and the relative twist.
    pub start: Pair,
}
impl Material {
    pub const FREE: Self = Self {
        length: Pair(1., 1.),
        drift: 0.,
        mobility: Pair(0.25, 0.25),
        inverse: Pair(10., 10.),
        brake: 0.01,
        start: Pair::ZERO,
    };
    pub const DAMPED: Self = Self {
        brake: 0.075,
        ..Self::FREE
    };
    pub const WHORL: Self = Self {
        length: Pair(1., 1.),
        drift: 0.,
        mobility: Pair::ZERO,
        inverse: Pair::ZERO,
        brake: 0.,
        start: Pair(FRAC_PI_4, -FRAC_PI_2),
    };
    pub fn validate(self) -> Result<()> {
        let inside =
            |p: Pair, lo: f64, hi: f64| (lo..=hi).contains(&p.0) && (lo..=hi).contains(&p.1);
        if !inside(self.length, 0.125, 8.)
            || !inside(self.mobility, 0., 4.)
            || !inside(self.inverse, 0., 128.)
            || !inside(self.start, -32., 32.)
            || !(-0.5..=0.5).contains(&self.drift)
            || !(0.0..=1.).contains(&self.brake)
        {
            return Err("unsupported material");
        }
        Ok(())
    }
    /// Retune a stationary rig to reproduce every flight in the absence
    /// of return light. Predicted from the lengths and drag alone.
    pub fn stationary_twin(self) -> Result<Self> {
        self.validate()?;
        let Pair(b, c) = self.scale();
        let m = Self {
            length: Pair(self.length.0 / b, self.length.1 / c),
            mobility: Pair(self.mobility.0 / (b * b), self.mobility.1 / (c * c)),
            drift: 0.,
            ..self
        };
        m.validate()?;
        Ok(m)
    }
    pub fn scale(self) -> Pair {
        Pair(1. - self.drift, 1. + self.drift)
    }
    pub fn birth(self) -> Result<Motion> {
        self.validate()?;
        Ok(Motion {
            angle: self.start,
            ..Motion::default()
        })
    }
}

/// Displacements in the two incoming planes, extension, angles and angular rates.
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub x: [Pair; 2],
    pub stretch: Pair,
    pub angle: Pair,
    pub rate: Pair,
}

/// Velocities on the *travelling* guides (per unit ray coordinate)
/// and work rates at the contact (per unit contact time).
#[derive(Clone, Copy, Debug, Default)]
pub struct Contact {
    pub change: Motion,
    pub return_wave: [Pair; 2],
    pub outgoing: [Pair; 2],
    pub torque: Pair,
    pub pressure: Pair,
    pub flux: Ledger,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Ledger {
    /// Energy crossing the translating ends, before support work.
    pub received: Pair,
    /// Work given to the platform. Its sign can differ at the two ends.
    pub support: Pair,
    pub reflected: Pair,
    pub drag: Pair,
    pub brake: Pair,
    pub loads: Pair,
    /// Off-diagonal entry of the work matrix. No extra energy.
    pub cross: f64,
    /// Total path length traced by the matched ends in four dimensions.
    pub travel: f64,
}
impl Ledger {
    pub fn spent(self) -> f64 {
        self.support.sum()
            + self.reflected.sum()
            + self.drag.sum()
            + self.brake.sum()
            + self.loads.sum()
    }
    pub(crate) fn add(self, d: Self, h: f64) -> Self {
        Self {
            support: self.support + d.support * h,
            received: self.received + d.received * h,
            reflected: self.reflected + d.reflected * h,
            drag: self.drag + d.drag * h,
            brake: self.brake + d.brake * h,
            loads: self.loads + d.loads * h,
            cross: self.cross + d.cross * h,
            travel: self.travel + d.travel * h,
        }
    }
    /// Same apparatus with an additional initial divider angle. This
    /// changes neither reaction nor cost. Cross is a lab measurement.
    pub fn turned(self, offset: f64) -> Pair {
        let (s, c) = (2. * offset).sin_cos();
        let mid = self.loads.sum() / 2.;
        let spread = (self.loads.0 - self.loads.1) * c / 2. + self.cross * s;
        Pair(mid + spread, mid - spread)
    }
    pub fn extremes(self) -> Pair {
        let mid = self.loads.sum() / 2.;
        let radius = ((self.loads.0 - self.loads.1) / 2.).hypot(self.cross);
        Pair(mid + radius, mid - radius)
    }
}

/// Retreat w relative to the platform moving at u. Pressure is
/// (1-u-w)I + D/(1+u+w), including the reflected wave.
fn retreat(m: f64, u: f64, i: f64, d: f64) -> Result<f64> {
    let a = 1. + m * i;
    let b = 1. + u * (1. + 2. * m * i);
    let z = m * ((1. - u * u) * i + d);
    let root = (b * b + 4. * a * z).sqrt();
    let w = if b >= 0. {
        2. * z / (b + root)
    } else {
        (root - b) / (2. * a)
    };
    if !(0.0..1. - u).contains(&w) || m * d >= 2. * (1. - u) {
        return Err("loss of a subsonic contact");
    }
    Ok(w)
}

impl Motion {
    pub(crate) fn add(self, d: Self, h: f64) -> Self {
        Self {
            x: [self.x[0] + d.x[0] * h, self.x[1] + d.x[1] * h],
            stretch: self.stretch + d.stretch * h,
            angle: self.angle + d.angle * h,
            rate: self.rate + d.rate * h,
        }
    }
    pub fn kinetic(self, m: Material) -> f64 {
        let term = |r: f64, k: f64| if k == 0. { 0. } else { 0.5 * r * r / k };
        term(self.rate.0, m.inverse.0) + term(self.rate.1, m.inverse.1)
    }
    /// Solve the two moving characteristic conditions simultaneously.
    /// The inputs are launch velocities per unit source time.
    /// Compute in the frame in which the second field has turned by β.
    pub fn meet(self, m: Material, incident: [Pair; 2]) -> Result<Contact> {
        m.validate()?;
        if (m.inverse.0 == 0. && self.rate.0 != 0.)
            || (m.inverse.1 == 0. && self.rate.1 != 0.)
            || !self.stretch.finite()
            || self.stretch.0.min(self.stretch.1) < 0.
        {
            return Err("inconsistent plate");
        }
        let Pair(alpha, beta) = self.angle;
        let Pair(w, u) = self.rate;
        let b = self.x[0];
        let c = self.x[1].rotate(beta);
        let db = c * (0.5 * w);
        let dc = (c.turn() * u - b * w) * 0.5;
        let Pair(sb, sc) = m.scale();
        let incident = [incident[0] * (1. / sb), incident[1] * (1. / sc)];
        let i = Pair(incident[0].norm2(), incident[1].norm2());
        let speed = Pair(
            retreat(m.mobility.0, m.drift, i.0, db.norm2())?,
            retreat(m.mobility.1, -m.drift, i.1, dc.norm2())?,
        );
        let Pair(wb, wc) = speed;
        let vb = m.drift + wb;
        let vc = -m.drift + wc;
        let ab = incident[0] * (1. - vb);
        let ac = incident[1].rotate(beta) * (1. - vc);
        let h = ab + db;
        let k = ac + dc;
        let (s, t) = alpha.sin_cos();
        let outgoing = [h * t + k * s, k * t - h * s];
        let return_wave = [db * (-1. / (1. + vb)), dc.rotate(-beta) * (-1. / (1. + vc))];
        let torque = Pair(b.dot(k) - c.dot(h), -c.area(k));
        let net = torque - self.rate * m.brake;
        let change = Self {
            x: [ab - db, (ac - dc).rotate(-beta)],
            stretch: speed,
            angle: self.rate,
            rate: Pair(m.inverse.0 * net.0, m.inverse.1 * net.1),
        };
        let received = Pair((1. - vb) * i.0, (1. - vc) * i.1);
        let reflected = Pair(
            (1. + vb) * return_wave[0].norm2(),
            (1. + vc) * return_wave[1].norm2(),
        );
        let pressure = received + reflected;
        let loads = Pair(outgoing[0].norm2(), outgoing[1].norm2());
        let flux = Ledger {
            received,
            reflected,
            support: Pair(m.drift * pressure.0, -m.drift * pressure.1),
            drag: Pair(wb * pressure.0, wc * pressure.1),
            brake: self.rate.squared() * m.brake,
            loads,
            cross: outgoing[0].dot(outgoing[1]),
            travel: loads.sum().sqrt(),
        };
        if !flux.spent().is_finite() || !torque.finite() || !change.rate.finite() {
            return Err("nonfinite contact");
        }
        Ok(Contact {
            change,
            return_wave,
            outgoing,
            torque,
            pressure,
            flux,
        })
    }
}

/// A stationary contact with the same transverse state and a separate
/// longitudinal unit on each side. Valid only for the dark continuation.
/// Subsequent integration must check both subsonic conditions afresh.
pub fn dark_twin(m: Material, s: Motion) -> Result<(Material, Motion)> {
    s.meet(m, [Pair::ZERO; 2])?;
    let axis = Material {
        drift: -m.drift,
        ..m
    };
    let twin = axis.stationary_twin()?;
    let Pair(u, v) = axis.scale();
    let start = Motion {
        stretch: Pair(s.stretch.0 / u, s.stretch.1 / v),
        ..s
    };
    start.meet(twin, [Pair::ZERO; 2])?;
    Ok((twin, start))
}
