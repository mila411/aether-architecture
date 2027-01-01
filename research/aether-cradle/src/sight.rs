//! What the hand and its probe can recover from their own motions.
//! No receiver coordinate enters the inversion.
use crate::{Cradle, State, B, L, ROOT8};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub hand: f64,
    pub hand_speed: f64,
    pub probe: f64,
    pub probe_speed: f64,
}
impl Reading {
    pub fn at(x: &State) -> Self {
        Self {
            hand: x.spring(B),
            hand_speed: x.speed(B) / ROOT8,
            probe: x.spring(L),
            probe_speed: x.speed(L),
        }
    }
    pub fn values(self) -> [f64; 4] {
        [self.hand, self.hand_speed, self.probe, self.probe_speed]
    }
    pub fn gap(self, r: Self) -> f64 {
        self.values()
            .into_iter()
            .zip(r.values())
            .map(|(a, b)| (a - b).abs())
            .fold(0., f64::max)
    }
    pub fn round(self, quantum: f64) -> Self {
        if quantum == 0. {
            return self;
        }
        assert!(quantum.is_finite() && quantum > 0.);
        let [hand, hand_speed, probe, probe_speed] =
            self.values().map(|v| (v / quantum).round() * quantum);
        Self {
            hand,
            hand_speed,
            probe,
            probe_speed,
        }
    }
}
/// Fixed calibration of a particular discrete instrument.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    k: f64,
    swapped: bool,
    factor: f64,
    multiplier: f64,
    loss: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Inferred {
    /// Resultant force on the probe at the start of the road passes.
    pub pull: f64,
    /// Three signed contributions to receiver work.
    pub legs: [f64; 3],
}
impl Inferred {
    pub fn net(&self) -> f64 {
        self.legs.iter().sum()
    }
}
impl Cradle {
    pub fn scale(&self) -> Scale {
        let s = self.setting();
        let h = 1. / s.rate as f64;
        let k = s.k.iter().zip(s.reach).map(|(t, a)| t * a * a).sum::<f64>();
        let probe = (1. + k).sqrt();
        let b = ((18. + k + if s.depths[1] > 0 { 4. } else { 0. }) / 8.).sqrt();
        let half = if s.swapped { probe } else { b };
        let angle = probe * h * if s.swapped { 0.5 } else { 1. };
        Scale {
            k,
            swapped: s.swapped,
            factor: (half * h / 4.).tan() / half,
            multiplier: probe / angle.sin(),
            loss: 2. * (angle / 2.).sin().powi(2),
        }
    }
}
impl Scale {
    /// For consecutive readings only. Missing samples or a different
    /// update order violate the measurement contract.
    pub fn infer(self, a: Reading, b: Reading) -> Inferred {
        let db = b.hand - a.hand;
        let dx = b.probe - a.probe;
        let dl = db + dx;
        let (pull, parts) = if self.swapped {
            // Probe half, hand full, probe half. Its middle speed stays
            // constant while the hand moves.
            let l1 = 0.5 * (dl + self.factor * (a.probe_speed - b.probe_speed));
            let dv = l1 / self.factor - 2. * a.probe_speed;
            (
                a.probe + self.multiplier * (dv + self.loss * a.probe_speed),
                [l1, -db, dl - l1],
            )
        } else {
            let b1 = 0.5 * (db + self.factor * (a.hand_speed - b.hand_speed));
            let dv = b.probe_speed - a.probe_speed;
            (
                a.probe + self.multiplier * (dv + self.loss * a.probe_speed) - (1. + self.k) * b1,
                [-b1, dl, b1 - db],
            )
        };
        let mut force = pull;
        let legs = parts.map(|d| {
            let paid = d * (0.5 * self.k * d - force);
            force -= self.k * d;
            paid
        });
        Inferred { pull, legs }
    }
}
