//! Laboratory arrangements and anonymous wire. Nothing here feeds a
//! date, a job or a comparison result back to the optical law.
use crate::{
    law::Material,
    load::Installation,
    solver::{run, Frame, Reading},
    source::{Light, Stroke},
    Pair, Result,
};

pub const CARRIAGE: Material = Material {
    drift: 0.25,
    mobility: Pair(1., 1.),
    brake: 0.04,
    ..Material::FREE
};
pub const MARGIN: f64 = 0.00001;

pub fn rig(id: &str) -> Result<Material> {
    let w = Material::WHORL;
    let f = Material::FREE;
    let m = CARRIAGE;
    Ok(match id {
        "whorl" => w,
        "paths" => Material {
            mobility: f.mobility,
            ..w
        },
        "divider" => Material {
            inverse: Pair(f.inverse.0, 0.),
            start: w.start,
            ..f
        },
        "twist" => Material {
            inverse: Pair(0., f.inverse.1),
            start: w.start,
            ..f
        },
        "angles" => Material {
            mobility: Pair::ZERO,
            start: w.start,
            ..f
        },
        "aligned" => Material {
            start: w.start,
            ..f
        },
        "free" => f,
        "damped" => Material::DAMPED,
        "moving" => m,
        "twin" => m.stationary_twin()?,
        "still" => Material { drift: 0., ..m },
        "fixed" => Material {
            mobility: Pair::ZERO,
            ..m
        },
        "fixed-copy" => Material {
            mobility: Pair::ZERO,
            ..m.stationary_twin()?
        },
        "held" => Material {
            inverse: Pair::ZERO,
            ..m
        },
        "copy" => Material {
            inverse: Pair::ZERO,
            ..m.stationary_twin()?
        },
        _ => return Err("unknown rig"),
    })
}

pub fn horizon(stroke: Stroke) -> f64 {
    match stroke {
        Stroke::Crossed => 16.,
        Stroke::Closed => 128.,
        Stroke::Level => 384.,
        Stroke::Reversed | Stroke::Clipped => 1536.,
    }
}

#[derive(Default)]
pub struct Receiver {
    /// First arrivals of the two extension marks in laboratory time.
    pub arrivals: [Option<f64>; 2],
    previous: Pair,
    time: f64,
}
impl Receiver {
    /// Only the two launched optical energies determine the receiver
    /// positions. All prior light advanced each position. Ages order the
    /// remote observations. The reader never sees either work account.
    pub fn hear(&mut self, cost: f64, age: f64, sent: Pair) {
        let m = Installation::MOBILITY;
        let here = sent * m;
        let target = cost * m;
        for (i, (a, b)) in [(self.previous.0, here.0), (self.previous.1, here.1)]
            .into_iter()
            .enumerate()
        {
            if a < target && b >= target && self.arrivals[i].is_none() {
                let lo = self.time + Installation::FLIGHT + a;
                let hi = age + Installation::FLIGHT + b;
                self.arrivals[i] = Some(lo + (hi - lo) * (target - a) / (b - a));
            }
        }
        self.previous = here;
        self.time = age;
    }
}

pub fn listen(
    light: &Light,
    m: Material,
    device: Installation,
    cut: f64,
    n: usize,
    mut read: impl FnMut(Frame),
) -> Result<(Reading, Receiver)> {
    let mut ear = Receiver::default();
    let r = run(light, m, device, cut, n, |f| {
        ear.hear(device.report, f.time, f.payment.sent);
        read(f)
    })?;
    Ok((r, ear))
}

/// Feed the old standby a single outside tick and the complete first
/// mark history. Reject unresolved future work, ties and extra turns.
pub fn wire(r: Reading, ear: &Receiver, tick: f64) -> Result<String> {
    if !tick.is_finite() || tick <= 0. || r.outcome(MARGIN)? == "open" {
        return Err("undecided trial or invalid outside tick");
    }
    let w = r.end.payment.work;
    if w.0.max(w.1) + r.remaining.max(0.) * r.meter.kept() + MARGIN >= 2. * r.meter.price {
        return Err("possible second mark on one line");
    }
    let mut before = 0;
    let mut after = 0;
    for time in ear.arrivals.into_iter().flatten() {
        if (time - tick).abs() < 0.001 {
            return Err("unresolved ordering");
        }
        if time < tick {
            before += 1
        } else {
            after += 1
        }
    }
    Ok(format!("{}T{}", "W".repeat(before), "W".repeat(after)))
}
