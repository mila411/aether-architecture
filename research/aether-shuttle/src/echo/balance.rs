//! Two polarizations see different reflectances at the same tip.
//! Only the left station adjusts its next emission. Its feedback
//! input is the last burst of returning light, without any date.
use super::{Echo, Mirror, Pulse, Reading, Train};
use crate::Result;

#[derive(Clone, Copy, Debug)]
struct Response {
    intensity: f64,
    ratio: f64,
    reflected: f64,
}

impl Reading {
    fn response(self, share: f64) -> Option<Response> {
        let (x, _) = self.point(share)?;
        Some(Response {
            intensity: (self.expense / self.launch).powi(2),
            ratio: x * share * (self.launch / self.stroke).powi(2),
            reflected: x,
        })
    }
}

/// A pair with the same return ratio represents the same velocity
/// of the far end under either candidate drift. Eliminate drag by
/// equating the two optical pressures.
pub fn match_speed(first: Reading, last: Reading, share: f64) -> Option<f64> {
    let a = first.response(share)?;
    let b = last.response(share)?;
    if (a.ratio - b.ratio).abs() > 1e-9 {
        return None;
    }
    let spread = a.intensity * a.reflected - b.intensity * b.reflected;
    if spread.abs() <= 1e-7 * a.intensity.max(b.intensity) {
        return None;
    }
    let k = (b.intensity - a.intensity) / spread;
    let u = (1. - k) / (1. + k);
    (k > 0. && u.abs() < 1.).then_some(u)
}

#[derive(Clone, Copy, Debug)]
pub struct Trial {
    pub intensity: f64,
    pub reflection: f64,
    pub echo: Echo,
    pub difference: f64,
    pub inference: Option<f64>,
}

/// The local servo knows only two dial orders, the marked range of
/// its source and a finite packet dose. The subject may have no match.
#[derive(Default)]
struct Servo {
    first: Option<Reading>,
    low: f64,
    high: f64,
}

impl Servo {
    fn next(&self) -> f64 {
        if self.first.is_none() {
            Pulse::FIRST.intensity
        } else {
            (self.low + self.high) / 2.
        }
    }

    fn receive(&mut self, reading: Reading, share: f64) -> Result<(f64, Option<f64>)> {
        let first = *self.first.get_or_insert(reading);
        let ratio = |r: Reading| {
            r.response(share)
                .map(|v| v.ratio)
                .ok_or("no measurable return")
        };
        let diff = ratio(reading)? - ratio(first)?;
        if diff > 0. {
            self.low = self.next();
        } else if diff < 0. {
            self.high = self.next();
        }
        Ok((diff, match_speed(first, reading, share)))
    }
}

/// The lab supplies a finite spring budget. The first ramp uses one
/// optical axis. Each subsequent ramp uses the other axis and is
/// released by the preceding return. There is no reset of the slide.
pub fn balance(mirror: Mirror, other: f64, share: f64, limit: usize) -> Result<Vec<Trial>> {
    if !(1..=48).contains(&limit) {
        return Err("unsupported number of ramps");
    }
    let mut train = Train::default();
    let mut s = Servo {
        low: 0.25,
        high: 2.,
        ..Servo::default()
    };
    let mut history = vec![];
    for _ in 0..limit {
        let intensity = s.next();
        let reflection = if history.is_empty() {
            mirror.reflection
        } else {
            other
        };
        let echo = Mirror {
            reflection,
            ..mirror
        }
        .send(
            &mut train,
            Pulse {
                intensity,
                energy: 1. / 64.,
            },
            share,
        )?;
        let (difference, inference) = s.receive(echo.meter, share)?;
        history.push(Trial {
            intensity,
            reflection,
            echo,
            difference,
            inference,
        });
        if inference.is_some() {
            break;
        }
    }
    Ok(history)
}
