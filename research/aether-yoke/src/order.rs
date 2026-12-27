//! A matched line in place of the angular brake. Nothing upstream can
//! tell which termination received the power. The remote catch only
//! absorbs arriving motion. It never sees the two incident fields.
use crate::{
    cases::FREE,
    joint::{power, Bearing, Ends, Joint},
    Result,
};
pub use aether_shuttle::shuttle::CATCH;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, Default)]
pub struct Load {
    pub position: f64,
    pub energy: f64,
}
impl Load {
    pub fn paid(self) -> bool {
        self.energy >= CATCH
    }
    pub fn held(self) -> f64 {
        self.energy.min(CATCH)
    }
    pub fn waste(self) -> f64 {
        (self.energy - CATCH).max(0.)
    }
    /// Return the fraction of this strip at which the catch engaged.
    pub fn absorb(&mut self, width: f64, velocity: f64) -> Result<Option<f64>> {
        if !(width > 0. && width <= 0.125 && velocity.is_finite() && velocity.abs() < 128.) {
            return Err("invalid load strip");
        }
        let old = self.energy;
        self.position += width * velocity;
        self.energy += width * velocity * velocity;
        Ok((old < CATCH && self.paid()).then(|| (CATCH - old) / (self.energy - old)))
    }
}

/// The material operation. A, B and their ordering exist only in the
/// test sources below. Calling step never clears a displacement.
#[derive(Debug)]
pub struct Machine {
    joint: Joint,
    load: Load,
    delay: VecDeque<f64>,
    step: f64,
    incident: [f64; 2],
    outgoing: [f64; 2],
}
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub incident: [f64; 2],
    pub outgoing: [f64; 2],
    pub angle: f64,
    pub speed: f64,
    pub slider: f64,
    pub kinetic: f64,
    pub delivered: Load,
    pub in_flight: f64,
    pub emitted: f64,
    pub error: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Arriving {
    pub velocity: f64,
    pub fraction: Option<f64>,
}
impl Machine {
    pub fn new(b: Bearing, n: usize) -> Result<Self> {
        if !(32..=4096).contains(&n) || !n.is_power_of_two() {
            return Err("unsupported line spacing");
        }
        Ok(Self {
            joint: b.start()?,
            load: Load::default(),
            delay: VecDeque::from(vec![0.; n / 4]),
            step: 1. / n as f64,
            incident: [0.; 2],
            outgoing: [0.; 2],
        })
    }
    pub fn step(&mut self, input: Ends) -> Result<Arriving> {
        let h = self.step;
        let r = self.joint.scatter(input, h)?;
        for (i, field) in input.into_iter().enumerate() {
            self.incident[i] += h * power(field);
            self.outgoing[i] += h * power(r.out[i]);
        }
        self.delay.push_back(r.takeoff);
        let velocity = self.delay.pop_front().ok_or("empty output line")?;
        let fraction = self.load.absorb(h, velocity)?;
        Ok(Arriving { velocity, fraction })
    }
    pub fn read(&self) -> Result<Reading> {
        let in_flight = self.step * self.delay.iter().map(|v| v * v).sum::<f64>();
        let error = self.incident.iter().sum::<f64>()
            - self.outgoing.iter().sum::<f64>()
            - self.joint.kinetic()
            - self.load.held()
            - self.load.waste()
            - in_flight;
        let emitted = self.joint.heat();
        if !(error.abs() < 1e-10 && (emitted - self.load.energy - in_flight).abs() < 1e-10) {
            return Err("output line lost work");
        }
        Ok(Reading {
            incident: self.incident,
            outgoing: self.outgoing,
            angle: self.joint.angle(),
            speed: self.joint.speed(),
            slider: self.joint.slider()[0],
            kinetic: self.joint.kinetic(),
            delivered: self.load,
            in_flight,
            emitted,
            error,
        })
    }
}

pub const PROGRAMS: &[&str] = &[
    "A", "B", "AA", "BB", "AB", "BA", "gap", "erase", "primed", "cross", "inverted", "single",
    "unequal", "overlap", "together", "locked",
];
#[derive(Debug, Clone, Copy)]
pub enum Source<'a> {
    Named(&'a str),
    /// Signed lag of the opposed drive relative to the common drive.
    Lag(f64),
    Angle(f64),
    /// One pulse per arm, with signed relative arrival and polarity.
    Arms {
        lag: f64,
        opposed: bool,
    },
}
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub end: f64,
    pub drive: [f64; 2],
    pub velocity: f64,
    pub at: Reading,
}
#[derive(Debug)]
pub struct Trial {
    pub last: Reading,
    pub when_dark: Reading,
    pub peak_error: f64,
    pub paid_at: Option<f64>,
    pub points: Vec<Point>,
}

/// Fixed envelopes are experimental inputs only. Every interval
/// including every dark interval goes through the same step.
pub fn run(source: Source<'_>, n: usize, mut emit: impl FnMut(f64, f64)) -> Result<Trial> {
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};
    let mut b = FREE;
    let mut modes = Vec::new();
    let mut pulses = Vec::new();
    // (beginning, amplitude, parity, rotation in the two transverse modes)
    let same = (1., 0.5, 1., 0.);
    let opposite = (1.75, 0.5, -1., 0.);
    match source {
        Source::Arms { lag, opposed } if (-1.0..=1.).contains(&lag) => {
            pulses.extend([
                (1., [0.5, 0.], 0.),
                (1. + lag, [0., if opposed { -0.5 } else { 0.5 }], 0.),
            ]);
        }
        Source::Lag(x) if (-1.0..=1.).contains(&x) => modes.extend([same, (1. + x, 0.5, -1., 0.)]),
        Source::Angle(a) if a.abs() <= std::f64::consts::PI => {
            modes.extend([same, (1.75, 0.5, -1., a)])
        }
        Source::Named(key) => match key {
            "A" => modes.push(same),
            "B" => modes.push(opposite),
            "AA" => modes.extend([same, (1.75, 0.5, 1., 0.)]),
            "BB" => modes.extend([(1., 0.5, -1., 0.), opposite]),
            "AB" => modes.extend([same, opposite]),
            "BA" => modes.extend([(1., 0.5, -1., 0.), (1.75, 0.5, 1., 0.)]),
            "gap" => modes.extend([(0., 0.5, 1., 0.), (3., 0.5, -1., 0.)]),
            "erase" => modes.extend([(0.25, 0.5, 1., 0.), (1., -0.5, 1., 0.), opposite]),
            "primed" => {
                modes.extend([(0.25, 0.5, 1., 0.), (1., 0.5, -1., 0.), (1.75, 0.5, 1., 0.)])
            }
            "cross" => modes.extend([same, (1.75, 0.5, -1., FRAC_PI_2)]),
            "inverted" => modes.extend([same, (1.75, -0.5, -1., 0.)]),
            "single" => modes.extend([(1., 1., 0., 0.)]),
            "unequal" => modes.extend([(1., 0.8, 0.75, 0.)]),
            "overlap" => modes.extend([same, (0.75, 0.5, -1., 0.)]),
            "together" => modes.extend([same, (1., 0.5, -1., 0.)]),
            "locked" => {
                b = Bearing::Locked(FRAC_PI_4);
                modes.extend([same, opposite]);
            }
            _ => return Err("unknown drive"),
        },
        _ => return Err("unsupported drive parameter"),
    }
    let mut device = Machine::new(b, n)?;
    let h = 1. / n as f64;
    let mut paid_at = None;
    let mut peak_error = 0_f64;
    let mut points = Vec::new();
    pulses.extend(
        modes
            .into_iter()
            .map(|(start, amp, parity, turn)| (start, [amp, amp * parity], turn)),
    );
    let mut end = 0_f64;
    let mut dark = None;
    for (start, _, _) in &pulses {
        end = end.max(start + 0.5);
        if (start / h).fract() != 0. {
            return Err("resolve the input edge");
        }
    }
    for k in 0..4 * n {
        let t = k as f64 * h;
        let mut beam = [[0.; 3]; 2];
        for &(start, drive, turn) in &pulses {
            if (start..start + 0.5).contains(&t) {
                let (s, c) = turn.sin_cos();
                for (row, scale) in beam.iter_mut().zip(drive) {
                    row[0] += c * scale;
                    row[1] += s * scale;
                }
            }
        }
        let p = device.step(beam)?;
        emit(h, p.velocity);
        if t + h == end {
            dark = Some(device.read()?);
        }
        if let Some(f) = p.fraction {
            paid_at = Some(t + f * h);
        }
        if (k + 1) % (n / 32) == 0 {
            let at = device.read()?;
            peak_error = peak_error.max(at.error.abs());
            points.push(Point {
                end: t + h,
                drive: beam.map(|x| x[0]),
                velocity: p.velocity,
                at,
            });
        }
    }
    Ok(Trial {
        last: device.read()?,
        when_dark: dark.ok_or("missing drive edge")?,
        paid_at,
        peak_error,
        points,
    })
}
