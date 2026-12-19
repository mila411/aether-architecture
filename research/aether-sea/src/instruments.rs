//! Instruments are separate from the evolution. Calibration receives only
//! elapsed readings. An instrument cannot query the medium or its velocity.
use crate::continuum::Pair;
use crate::Result;
use std::f64::consts::FRAC_1_SQRT_2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    pub out: f64,
    pub back: f64,
}
impl Passage {
    pub fn total(self) -> f64 {
        self.out + self.back
    }
    fn valid(self) -> bool {
        self.out > 0. && self.back > 0. && self.total().is_finite()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standards {
    /// Physical length per graduation along the direction of the trial.
    pub axial: f64,
    /// Clock reading per unit duration.
    pub rate: f64,
    /// Additional remote clock reading per axial graduation.
    pub synchrony: f64,
}
impl Default for Standards {
    fn default() -> Self {
        Self {
            axial: 1.,
            rate: 1.,
            synchrony: 0.,
        }
    }
}
impl Standards {
    /// Train on two round trips and the remote time stamp of one
    /// outbound leg. Assumes an ideal homogeneous nondispersive trial
    /// along this axis. No hidden speed enters the fit.
    pub fn fit(reference: Passage, axial: Passage, transverse: Passage) -> Result<Self> {
        if ![reference, axial, transverse]
            .into_iter()
            .all(Passage::valid)
        {
            return Err("incomplete timing calibration");
        }
        let scale = transverse.total() / axial.total();
        let rate = reference.total() / transverse.total();
        let synchrony = 0.5 * rate * scale * (axial.back - axial.out);
        if !(scale > 0. && rate > 0. && (scale + rate).is_finite() && synchrony.is_finite()) {
            return Err("invalid timing calibration");
        }
        Ok(Self {
            axial: scale,
            rate,
            synchrony,
        })
    }
}

/// Uniform, geometric-optics comparison, independent of lattice evolution.
/// Wind is relative to the instrument. For each segment solve
/// |r - wind * t|² = speed² t² without a cancellation-prone root.
#[derive(Clone, Copy, Debug)]
pub struct Cone {
    pub speed: f64,
    pub wind: Pair,
}
impl Cone {
    pub fn pass(self, delta: Pair, s: Standards) -> Result<Passage> {
        let [x, y] = [s.axial * delta[0], delta[1]];
        let [u, v] = self.wind;
        let a = self.speed.powi(2) - (u * u + v * v);
        if !(a > 0. && self.speed > 0. && s.axial > 0. && s.rate > 0.) {
            return Err("the returning characteristic is unavailable");
        }
        let d = x * x + y * y;
        let p = u * x + v * y;
        let root = (p * p + a * d).sqrt();
        let travel = |z: f64| {
            if z > 0. {
                d / (root + z)
            } else {
                (root - z) / a
            }
        };
        let mark = s.synchrony * delta[0];
        let b = Passage {
            out: s.rate * travel(p) + mark,
            back: s.rate * travel(-p) - mark,
        };
        if !b.valid() {
            return Err("nonpositive leg or invalid clock");
        }
        Ok(b)
    }

    /// Three equal arms. Only the first two enter the calibration.
    pub fn dial(self, s: Standards) -> Result<[Passage; 3]> {
        Ok([
            self.pass([1., 0.], s)?,
            self.pass([0., 1.], s)?,
            self.pass([FRAC_1_SQRT_2, FRAC_1_SQRT_2], s)?,
        ])
    }
}

use crate::measure::Reading;
use std::f64::consts::TAU;

/// Lab time and position are absent. Each local record starts at its
/// own first reading and is independently sampled in units of turns.
#[derive(Clone, Debug, Default)]
pub struct Dials {
    pub a: Vec<Reading>,
    pub b: Vec<Reading>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensor {
    /// Tilt and light, with the hand used only for local time.
    Optical,
    /// The length of the local hand, independent of its phase origin.
    Orbit,
}
/// A finite record. A one-channel sensor leaves the second slot zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exposure {
    sensor: Sensor,
    scale: u64,
    per_turn: usize,
    pub a: Vec<[i64; 2]>,
    pub b: Vec<[i64; 2]>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Difference {
    pub compared: usize,
    pub differing: usize,
    pub first: Option<usize>,
    pub maximum: u64,
}
impl Exposure {
    /// Compare just the common requested window. Missing data is
    /// reported as an error rather than a pair of identical empty logs.
    pub fn compare(&self, other: &Self) -> Result<Difference> {
        if self.sensor != other.sensor
            || self.scale != other.scale
            || self.per_turn != other.per_turn
        {
            return Err("incompatible instruments");
        }
        let mut diff = Difference {
            compared: 0,
            differing: 0,
            first: None,
            maximum: 0,
        };
        for (a, b) in [(&self.a, &other.a), (&self.b, &other.b)] {
            if a.len() != b.len() || a.is_empty() {
                return Err("incomplete observation window");
            }
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                let d = x[0].abs_diff(y[0]).max(x[1].abs_diff(y[1]));
                diff.maximum = diff.maximum.max(d);
                if d != 0 {
                    diff.differing += 1;
                    diff.first = Some(diff.first.map_or(i, |j| j.min(i)));
                }
                diff.compared += 1;
            }
        }
        Ok(diff)
    }
}

impl Dials {
    /// Interpolate on each local face before rounding. Neither sample
    /// cadence, external time nor the end of a simulation can act as a cue.
    pub fn expose(&self, quantum: f64, per_turn: usize, count: usize) -> Result<Exposure> {
        self.observe(Sensor::Optical, quantum, per_turn, count)
    }
    /// Read a chosen observable at the same fixed local phase intervals.
    pub fn observe(
        &self,
        sensor: Sensor,
        quantum: f64,
        per_turn: usize,
        count: usize,
    ) -> Result<Exposure> {
        let sample = |trace: &[Reading]| local_samples(trace, sensor, quantum, per_turn, count);
        Ok(Exposure {
            sensor,
            scale: quantum.to_bits(),
            per_turn,
            a: sample(&self.a)?,
            b: sample(&self.b)?,
        })
    }
}

/// Read a single hand. The first mark is relative to the starting
/// phase of that hand. A missing remote clock cannot affect it.
pub fn local_samples(
    trace: &[Reading],
    sensor: Sensor,
    quantum: f64,
    per_turn: usize,
    count: usize,
) -> Result<Vec<[i64; 2]>> {
    if !(1e-16..=1.).contains(&quantum)
        || !(1..=65536).contains(&per_turn)
        || !(1..=65536).contains(&count)
    {
        return Err("invalid exposure");
    }
    // Choose the sense from the first observed arc, not from a
    // charge label or laboratory instruction. Only the prefix up
    // to the requested mark may affect an exposure.
    let mut arcs = Arcs::new(trace)?;
    let mut out = Vec::with_capacity(count);
    while let Some((a, b, turn, next)) = arcs.next()? {
        while out.len() < count {
            let at = (out.len() + 1) as f64 / per_turn as f64;
            if at > next {
                break;
            }
            let z = (at - turn) / (next - turn);
            let read = |x: f64, y: f64| ((x + z * (y - x)) / quantum).round() as i64;
            let radius = |r: Reading| r.clock[0].hypot(r.clock[1]);
            out.push(match sensor {
                Sensor::Optical => [read(a.tilt, b.tilt), read(a.light, b.light)],
                Sensor::Orbit => [read(radius(a), radius(b)), 0],
            });
        }
        if out.len() == count {
            return Ok(out);
        }
    }
    Err("insufficient local turns")
}

struct Arcs<'a> {
    points: std::slice::Iter<'a, Reading>,
    last: Reading,
    turn: f64,
    sense: Option<f64>,
}
impl<'a> Arcs<'a> {
    fn valid(r: Reading) -> bool {
        let [x, y] = r.clock;
        x.hypot(y) > 1e-8
            && [x, y, r.tilt, r.light]
                .into_iter()
                .all(|v| (-1.00000001..=1.00000001).contains(&v))
    }
    fn new(trace: &'a [Reading]) -> Result<Self> {
        let mut points = trace.iter();
        let last = points
            .next()
            .copied()
            .filter(|&r| Self::valid(r))
            .ok_or("clock absent")?;
        Ok(Self {
            points,
            last,
            turn: 0.,
            sense: None,
        })
    }
    fn next(&mut self) -> Result<Option<(Reading, Reading, f64, f64)>> {
        let Some(&b) = self.points.next() else {
            return Ok(None);
        };
        if !Self::valid(b) {
            return Err("missing local oscillation");
        }
        let a = self.last;
        let [x, y] = a.clock;
        let [u, v] = b.clock;
        let dot = x * u + y * v;
        let cross = x * v - y * u;
        let sign = *self.sense.get_or_insert(cross.signum());
        if dot <= 0. || sign * cross <= 0. {
            return Err("unresolved or reversed clock");
        }
        let turn = self.turn;
        self.turn += cross.abs().atan2(dot) / TAU;
        self.last = b;
        Ok(Some((a, b, turn, self.turn)))
    }
}

/// Time between two downward optical zero crossings on the same clock.
/// A crossing must be bracketed by excursions of at least `floor`.
/// Different directions of launch can be compared without ever
/// synchronizing with a remote clock.
/// With dispersion or a drifting baseline the first interval need
/// not recur. Use [crossings] to test whether there is a period.
pub fn optical_period(trace: &[Reading], floor: f64) -> Result<f64> {
    let events = crossings(trace, floor, 2)?;
    match events.as_slice() {
        [a, b] => Ok(b - a),
        _ => Err("fewer than two optical crossings"),
    }
}

/// Up to `limit` resolved downward crossings in local turns.
pub fn crossings(trace: &[Reading], floor: f64, limit: usize) -> Result<Vec<f64>> {
    if limit == 0 || !(floor > 0. && floor < 1.) {
        return Err("invalid optical threshold");
    }
    let mut arcs = Arcs::new(trace)?;
    let mut events = Vec::new();
    let mut armed = false;
    let mut crossing = None;
    while let Some((a, b, t, u)) = arcs.next()? {
        if a.light >= floor {
            armed = true;
            crossing = None;
        }
        if armed && a.light > 0. && b.light <= 0. {
            crossing = Some(t + (u - t) * a.light / (a.light - b.light));
        }
        if b.light <= -floor {
            if let Some(event) = crossing.take() {
                events.push(event);
                if events.len() == limit {
                    break;
                }
            }
            armed = false;
        }
    }
    Ok(events)
}
