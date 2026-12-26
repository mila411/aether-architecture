//! A transverse control. The pressure law is still one-dimensional at
//! each fold. Project only the velocity actually leaving the aperture.
use crate::{
    contact::{Return, Rule},
    fold::{Piece, Slide},
    Bench, Pair, Result,
};
use std::f64::consts::{PI, TAU};

pub const FREQUENCIES: [f64; 4] = [0.5, 1., 2., 4.];
const READ: f64 = 0.05;

/// A different termination of the two-hand experiment. Take only the
/// energy actually in the right spring at the first local closure.
pub fn supply(n: usize) -> Result<f64> {
    let r = Bench {
        n,
        drift: 0.,
        ..Bench::soft(0.0095, Rule::Energy, Return::Hold)
    }
    .run()?;
    let p = r.catches[1];
    if p.closed.is_none() || p.held <= 0. || r.catches[0].caught != 0. {
        return Err("no isolated right discharge");
    }
    Ok(p.held)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Left,
    Right,
    Center,
    Dump,
    Clamp,
}
#[derive(Clone, Copy, Debug)]
pub struct Aperture {
    pub spot: Spot,
    pub gap: f64,
    pub strips: usize,
    pub steps: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub y: f64,
    pub delay: f64,
    pub input: f64,
    pub output: f64,
    pub field: [Pair; 4],
}
#[derive(Clone, Debug)]
pub struct Screen {
    pub openings: Vec<Opening>,
    pub heat: f64,
    pub stored: f64,
    pub write: f64,
    pub read: f64,
    pub tail: f64,
    pub dump: f64,
    pub residual: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Direction {
    pub mean_sine: f64,
    /// Absent if two angular bins share a maximum.
    pub peak_angle: Option<f64>,
    pub asymmetry: f64,
    pub intensity: f64,
}

fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-8 {
        1. - x * x / 6.
    } else {
        x.sin() / x
    }
}

impl Aperture {
    pub fn project(self, energy: f64) -> Result<Screen> {
        let n = self.steps;
        let count = self.strips;
        let delay = self.gap * n as f64;
        if !((0.0..=16.).contains(&self.gap)
            && (8..=129).contains(&count)
            && (64..=1024).contains(&n)
            && n.is_power_of_two()
            && delay.round() == delay
            && (energy > 0. && energy <= 1.))
        {
            return Err("unsupported aperture, power or gap");
        }
        let gap = delay as usize;
        let dx = 2. / count as f64;
        let dy = |i: usize| (i as f64 - 0.5 * (count - 1) as f64) * dx;
        let center = match self.spot {
            Spot::Left => -0.5,
            Spot::Center => 0.,
            _ => 0.5,
        };
        let weight = |x: f64| (-0.5 * ((x - center) / 0.25).powi(2)).exp();
        let beam = |x: f64| (PI * x * 0.5).cos().powi(2);
        let norm = |shape: &dyn Fn(f64) -> f64| (0..count).map(|i| shape(dy(i)) * dx).sum::<f64>();
        let (nw, nr) = (norm(&weight), norm(&beam));
        let dt = 1. / n as f64;
        let mut screen = Screen {
            openings: vec![],
            heat: 0.,
            stored: 0.,
            write: 0.,
            read: 0.,
            tail: 0.,
            dump: 0.,
            residual: 0.,
        };
        let end = gap + 12 * n;
        let decay = (0..end)
            .map(|j| energy * (-2. * j as f64 * dt).exp() * -(-2. * dt).exp_m1() / dt)
            .collect::<Vec<_>>();
        let writing = if self.spot == Spot::Dump {
            0.
        } else {
            1. - READ
        };
        screen.dump = (1. - READ - writing) * energy;
        screen.tail = energy * (writing * (-2. * end as f64 * dt).exp() + READ * (-24_f64).exp());
        for i in 0..count {
            let y = dy(i);
            let write = writing * weight(y) / nw;
            let read = READ * beam(y) / nr;
            let mut fold = Slide {
                stiffness: 0.25,
                drag: 0.75,
                skew: 0.,
            }
            .mount(0.)?;
            let mut window = Opening {
                y,
                delay: 0.,
                input: 0.,
                output: 0.,
                field: [Pair::ZERO; 4],
            };
            for j in 0..end {
                if j == gap {
                    window.delay = fold.extension()
                }
                let a = write * decay[j];
                let b = if j >= gap { read * decay[j - gap] } else { 0. };
                let s = if self.spot == Spot::Clamp {
                    Piece::FIXED
                } else {
                    fold.scatter(dt, a + b)?
                };
                screen.write += dx * a * dt * s.gain;
                if b == 0. {
                    continue;
                }
                window.input += b * dt;
                window.output += b * dt * s.gain;
                // Analytic temporal integral over a constant velocity
                // strip. Gain cancels against the new duration in area.
                let width = dt / s.gain;
                let mid = (j - gap) as f64 * dt + s.before + width * 0.5;
                for (v, f) in window.field.iter_mut().zip(FREQUENCIES) {
                    let area = b.sqrt() * dt * sinc(PI * f * width);
                    *v = *v + Pair::axis(TAU * f * mid) * area;
                }
            }
            screen.heat += dx * fold.heat();
            screen.stored += dx * fold.stored();
            screen.read += dx * window.output;
            screen.openings.push(window);
        }
        screen.residual = energy
            - screen.heat
            - screen.stored
            - screen.write
            - screen.read
            - screen.tail
            - screen.dump;
        if !(-1e-10..=1e-10).contains(&screen.residual) {
            return Err("aperture budget failed");
        }
        Ok(screen)
    }
}

impl Screen {
    /// Flux by angle, up to a frequency-dependent constant. One cosine
    /// projects the energy flux, one changes transverse wavenumber to
    /// angle. The sign convention is exp(i ω t - i k_y y).
    pub fn flux(&self, band: usize, angle: f64, erase_phase: bool) -> Option<f64> {
        if self.openings.is_empty() || !(0.0..=PI / 2.).contains(&angle.abs()) {
            return None;
        }
        let ky = TAU * FREQUENCIES.get(band)? * angle.sin();
        let dx = 2. / self.openings.len() as f64;
        let mut sum = Pair::ZERO;
        for w in &self.openings {
            let p = w.field[band];
            let amp = if erase_phase {
                Pair(p.norm2().sqrt(), 0.)
            } else {
                p
            };
            sum = sum + amp.rotate(-ky * w.y);
        }
        Some(sum.norm2() * (dx * sinc(ky * dx * 0.5) * angle.cos()).powi(2))
    }
    pub fn direction(&self, band: usize, divisions: usize, erase_phase: bool) -> Option<Direction> {
        if !(64..=2048).contains(&divisions) || divisions % 2 != 0 {
            return None;
        }
        let d = PI / divisions as f64;
        let (mut power, mut mean, mut peak, mut at, mut balance) = (0., 0., 0., 0., 0.);
        let mut second = 0_f64;
        for j in 0..=divisions {
            let a = d * (j as f64 - divisions as f64 / 2.);
            let x = self.flux(band, a, erase_phase)?;
            power += x;
            if a != 0. {
                balance += x * a.signum()
            }
            mean += x * a.sin();
            if x > peak {
                second = peak;
                peak = x;
                at = a;
            } else {
                second = second.max(x);
            }
        }
        (power > 1e-18 && power.is_finite()).then_some(Direction {
            mean_sine: mean / power,
            peak_angle: (peak - second > 1e-10 * peak).then_some(at),
            asymmetry: balance / power,
            intensity: d * power,
        })
    }
}
