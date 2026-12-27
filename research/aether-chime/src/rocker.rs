//! The one-slider section of Yoke. The brake has become a third
//! line with the same impedance. Its incoming velocity can do work.
use crate::Result;
use std::f64::consts::FRAC_PI_4;

pub const INERTIA: f64 = 0.01;
pub const RATIO: f64 = 0.1; // square root of the old resistance
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rocker {
    angle: f64,
    speed: f64,
    arm: f64,
}

impl Default for Rocker {
    fn default() -> Self {
        Self {
            angle: FRAC_PI_4,
            speed: 0.,
            arm: 0.,
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Split {
    pub out: [f64; 2],
    pub sent: f64,
    pub residual: f64,
}

impl Rocker {
    pub fn angle(self) -> f64 {
        self.angle
    }
    pub fn arm(self) -> f64 {
        self.arm
    }
    pub fn speed(self) -> f64 {
        self.speed
    }
    pub fn stored(self) -> f64 {
        0.5 * INERTIA * self.speed * self.speed
    }
    pub fn step(&mut self, a: [f64; 2], r: f64, h: f64) -> Result<Split> {
        if !(a.iter().all(|v| v.abs() <= 4.) && r.abs() <= 16. && h > 0. && h <= 1. / 64.) {
            return Err("invalid bearing drive");
        }
        let mut w = self.speed;
        for _ in 0..32 {
            let half = h * w * 0.5;
            if half.abs() >= 0.25 {
                return Err("unresolved rotation");
            }
            let (s, c) = (self.angle + half).sin_cos();
            let along = c * a[0] + s * a[1];
            let across = c * a[1] - s * a[0];
            let delta = 2. * h * along / half.cos();
            let z = (self.arm + 0.5 * delta) * if half == 0. { 1. } else { half.sin() / half };
            let next = (2. * INERTIA * self.speed + 2. * h * (z * across + RATIO * r))
                / (2. * INERTIA + h * (RATIO * RATIO + z * z));
            if (next - w).abs() > 4e-15 * (1. + w.abs()) {
                w = next;
                continue;
            }
            let normal = w * z - across;
            let out = [c * along - s * normal, s * along + c * normal];
            let sent = RATIO * w - r;
            let after = Self {
                angle: self.angle + h * w,
                speed: 2. * w - self.speed,
                arm: self.arm + delta,
            };
            let residual = h
                * (crate::line::power(a) + r * r - crate::line::power(out) - sent * sent)
                - (after.stored() - self.stored());
            if !residual.is_finite() || residual.abs() > 3e-12 {
                return Err("bearing did not balance");
            }
            *self = after;
            return Ok(Split {
                out,
                sent,
                residual,
            });
        }
        Err("bearing did not settle")
    }
}
