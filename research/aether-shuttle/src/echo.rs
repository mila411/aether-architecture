//! A material test on an alternative optical line. A finite ramp of
//! transverse displacement leaves one end. A mirror retreats at the
//! other. Only local displacements and work reach the reader.
use crate::{flight::Span, Result};
mod balance;
mod right;
pub use balance::{balance, match_speed, Trial};
pub use right::{far_speed, TipReading};

#[derive(Clone, Copy, Debug)]
pub enum Drag {
    Constant(f64),
    /// A passive resistance F(w)=8 w/(3+w). It uses no clock, light
    /// history, data table or information about a target platform.
    Soft,
    /// An optical brake loaded by the local reflected pressure.
    Brake,
    /// An abrupt change after 5/8 of extension. A falsification control.
    Layer,
}

#[derive(Clone, Copy, Debug)]
pub struct Mirror {
    pub span: Span,
    pub drag: Drag,
    /// Magnitude of local signed reflection at the retreating tip.
    pub reflection: f64,
}

impl Mirror {
    pub const MOVING: Self = Self {
        span: Span {
            length: 4. / 3.,
            drift: 1. / 3.,
        },
        drag: Drag::Constant(8. / 27.),
        reflection: 1.,
    };
    pub const TWIN: Self = Self {
        span: Span {
            length: 1.5,
            drift: 0.,
        },
        drag: Drag::Constant(5. / 12.),
        reflection: 1.,
    };
    pub const SOFT: Self = Self {
        drag: Drag::Soft,
        ..Self::TWIN
    };
    pub const BRAKE: Self = Self {
        drag: Drag::Brake,
        ..Self::TWIN
    };
    pub const LAYER: Self = Self {
        drag: Drag::Layer,
        ..Self::TWIN
    };
    pub fn named(name: &str) -> Result<Self> {
        match name {
            "moving" => Ok(Self::MOVING),
            "twin" => Ok(Self::TWIN),
            "soft" => Ok(Self::SOFT),
            "brake" => Ok(Self::BRAKE),
            "layer" => Ok(Self::LAYER),
            _ => Err("unknown mirror"),
        }
    }
}

/// A rectangular velocity profile. Width is fixed by the energy and
/// the speed of the source, not sent as part of the observation.
#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub intensity: f64,
    pub energy: f64,
}
impl Pulse {
    pub const FIRST: Self = Self {
        intensity: 4. / 5.,
        energy: 1.,
    };
    pub const CHALLENGE: Self = Self {
        intensity: 8. / 3.,
        energy: 39. / 20.,
    };
    pub const THIRD: Self = Self {
        intensity: 3. / 8.,
        energy: 0.25,
    };
    fn duration(self) -> f64 {
        self.energy / self.intensity
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Train {
    /// Launched on completion of the preceding return. No reset
    /// of extension or work at the far end.
    pub sent_at: f64,
    pub extension: f64,
}

/// One outgoing burst and one matched receiving meter. The remaining
/// fraction can serve another shaft or feed the guide again.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reading {
    pub launch: f64,
    pub expense: f64,
    pub stroke: f64,
    pub paid: f64,
}

impl Reading {
    pub fn values(self) -> [f64; 4] {
        [self.launch, self.expense, self.stroke, self.paid]
    }

    // x = reflected amplitude squared times the stretch ratio J.
    // y = (1-J)/(J e²). Neither the speed of the end nor a flight
    // time appears in this interface.
    fn point(self, share: f64) -> Option<(f64, f64)> {
        if !(share > 0.
            && share <= 1.
            && self.values().iter().all(|x| x.is_finite())
            && self.launch > 0.
            && self.expense > 0.
            && self.paid > 0.
            && self.stroke < 0.)
        {
            return None;
        }
        let speed = self.expense / self.launch;
        let r2 = (self.stroke / self.launch).powi(2) / share;
        let x = self.paid / (share * self.expense);
        let j = x / r2;
        let y = (1. - j) / (j * speed * speed);
        (r2 <= 1. + 1e-10 && j > 0. && j < 1. && x.is_finite() && y.is_finite()).then_some((x, y))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    pub drift: f64,
    pub mobility: f64,
    pub residual: f64,
}
impl Estimate {
    pub fn accepted(self) -> bool {
        self.residual <= 1e-7
    }
}

/// The first two distinct excitations fix a line. Further observations
/// test that line without changing it. The answer assumes linear drag.
pub fn infer(readings: &[Reading], share: f64) -> Option<Estimate> {
    let (x, y) = readings.first()?.point(share)?;
    let (z, w) = readings
        .iter()
        .skip(1)
        .filter_map(|r| r.point(share))
        .find(|(a, _)| (*a - x).abs() > 1e-7)?;
    let slope = (w - y) / (z - x);
    let intercept = y - x * slope;
    if !(intercept > 0. && slope > 0.) {
        return None;
    }
    let u = (intercept - slope) / (intercept + slope);
    let m = intercept * (1. - u).powi(2) * (1. + u) / 2.;
    let mut residual = 0f64;
    for r in readings {
        let (a, b) = r.point(share)?;
        let e = (b - intercept - slope * a).abs() / b;
        if !e.is_finite() {
            return None;
        }
        residual = residual.max(e);
    }
    (u.abs() < 1. && m.is_finite() && m > 0.).then_some(Estimate {
        drift: u,
        mobility: m,
        residual,
    })
}

/// The experimentalist sees the motion and the radiation on the
/// road. A reader is given only 'meter'.
#[derive(Clone, Copy, Debug, Default)]
pub struct Echo {
    pub meter: Reading,
    pub tip: TipReading,
    pub front: f64,
    pub end: f64,
    pub encounter: f64,
    pub extension: f64,
    pub returned: f64,
    pub slider_heat: f64,
    pub lost: f64,
    pub peak_error: f64,
}

#[derive(Clone, Copy, Debug)]
struct Tip {
    speed: f64,
    ratio: f64,
    force: f64,
}

impl Mirror {
    fn tip(self, intensity: f64, outer: bool) -> Result<Tip> {
        let u = self.span.drift;
        let a = 1. - u;
        let b = 1. + u;
        let r = self.reflection;
        let force = |w: f64| {
            let k = (a - w) / a;
            intensity * (k / a + (r * k).powi(2) / (b + w))
        };
        let (mut lo, mut hi) = (0., a);
        for _ in 0..60 {
            let w = (lo + hi) / 2.;
            let drag = match self.drag {
                Drag::Constant(m) if (1e-7..=64.).contains(&m) => w / m,
                Drag::Soft => 8. * w / (3. + w),
                Drag::Brake => 2. * w + 0.5 * intensity * (r * (a - w) / a).powi(2) / (b + w),
                Drag::Layer if outer => 20. * w / 9.,
                Drag::Layer => 12. * w / 5.,
                _ => return Err("invalid mirror mobility"),
            };
            if force(w) > drag {
                lo = w
            } else {
                hi = w
            }
        }
        let speed = (lo + hi) / 2.;
        let ratio = (a - speed) * b / (a * (b + speed));
        if !(speed > 0. && speed < a && ratio > 0. && ratio < 1.) {
            return Err("unresolved retreat");
        }
        Ok(Tip {
            speed,
            ratio,
            force: force(speed),
        })
    }

    /// Integrate from edge to edge. Solve the pressure balance instead
    /// of using the observer's inferred line to generate its own data.
    pub fn send(self, train: &mut Train, pulse: Pulse, share: f64) -> Result<Echo> {
        self.span.times()?;
        if !(0.0..=1.).contains(&share)
            || !(0.01..=1.).contains(&self.reflection)
            || !(1e-10..=64.).contains(&pulse.intensity)
            || !(1e-14..=64.).contains(&pulse.energy)
            || !(0.0..=1e6).contains(&train.extension)
            || !(0.0..=1e8).contains(&train.sent_at)
        {
            return Err("invalid optical trial");
        }
        let u = self.span.drift;
        let a = 1. - u;
        let b = 1. + u;
        let len = self.span.length;
        let r = self.reflection;
        let mut x = train.extension;
        let encounter = train.sent_at + (len + x) / a;
        let front = encounter + (len + x) / b;
        let mut e = Echo {
            encounter,
            front,
            ..Echo::default()
        };
        let mut duration = pulse.duration();
        let mut time = encounter;
        let mut outer = x >= 0.625 - 1e-12;
        // At most two homogeneous sections of the stepped resistance.
        for _ in 0..2 {
            let t = self.tip(pulse.intensity, outer)?;
            let k = (a - t.speed) / a;
            let to_mark = if matches!(self.drag, Drag::Layer) && !outer {
                (0.625 - x) / t.speed
            } else {
                f64::INFINITY
            };
            let on_tip = (duration / k).min(to_mark);
            let back = on_tip * (1. + t.speed / b);
            let ret = -r * t.ratio * pulse.intensity.sqrt();
            e.returned += back * ret.powi(2);
            e.meter.stroke += back * ret * share.sqrt();
            e.slider_heat += on_tip * t.speed * t.force;
            e.lost += on_tip * (1. - r * r) * k * k * pulse.intensity;
            e.tip.across += on_tip * (1. - r) * k * pulse.intensity.sqrt();
            e.tip.along += on_tip * t.speed;
            x += t.speed * on_tip;
            time += on_tip;
            duration -= on_tip * k;
            if duration <= pulse.duration() * 1e-13 {
                break;
            }
            outer = true;
        }
        e.end = time + (len + x) / b;
        e.extension = x;
        e.tip.drag_work = e.slider_heat;
        e.tip.absorbed = e.lost;
        e.meter.expense = pulse.energy;
        e.meter.launch = pulse.duration() * pulse.intensity.sqrt();
        e.meter.paid = e.returned * share;
        e.peak_error = (pulse.energy - e.returned - e.slider_heat - e.lost).abs();
        if !(e.peak_error <= 1e-10 * pulse.energy
            && e.end > front
            && front > train.sent_at
            && x.is_finite())
        {
            return Err("unresolved echo budget");
        }
        train.extension = x;
        train.sent_at = e.end;
        Ok(e)
    }
}

/// The left termination sends part of each arriving velocity straight
/// back. The remaining part drives the meter. A cut counts what has
/// passed, it does not switch the mirror off.
#[derive(Clone, Copy, Debug)]
pub struct Bounce {
    pub launch: Pulse,
    pub echo: Echo,
    pub stored: f64,
    pub next: Pulse,
}

pub fn circulate(m: Mirror, share: f64, count: usize) -> Result<Vec<Bounce>> {
    if matches!(m.drag, Drag::Layer) || !(0.01..=0.75).contains(&share) || count > 24 {
        return Err("use a uniform mirror and a resolved optical split");
    }
    let mut train = Train::default();
    let mut pulse = Pulse::FIRST;
    let mut received = 0.;
    let mut thermal = 0.;
    let mut rows = vec![];
    for _ in 0..count {
        let mut fractional = train;
        let e = m.send(&mut fractional, pulse, share)?;
        if e.front <= train.sent_at + pulse.duration() {
            return Err("overlapping ramps");
        }
        // The next pulse begins at the leading edge of this return.
        // The previous trailing edge has already left the far mirror
        // before the next leading edge gets there.
        train = Train {
            extension: fractional.extension,
            sent_at: e.front,
        };
        received += e.meter.paid;
        thermal += e.slider_heat + e.lost;
        let energy = (1. - share) * e.returned;
        // A lossless near splitter sends -sqrt(1-share) times the
        // negative velocity back toward the tip. The matched shaft
        // sees +sqrt(share) times the incoming signed velocity.
        let next = Pulse {
            intensity: energy / (e.end - e.front),
            energy,
        };
        if (Pulse::FIRST.energy - received - thermal - energy).abs() > 1e-9 {
            return Err("lost circulating work");
        }
        rows.push(Bounce {
            launch: pulse,
            echo: e,
            stored: received,
            next,
        });
        pulse = next;
    }
    Ok(rows)
}
