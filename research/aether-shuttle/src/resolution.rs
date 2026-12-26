//! Repeat a local calculation with half as many marks. The extra
//! exposure costs no new light. It is a subset of a saved record.
use crate::{
    bridge::Side,
    combined::GAIN,
    pairing::{Card, Threshold},
    thermal::{calibrate, dark_check, Calibration, Sample},
};

#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    pub threshold: Threshold,
    pub lit: Option<Calibration>,
    pub dark: Option<f64>,
}

impl Estimate {
    pub fn read(c: &Card, s: &[Sample], kept: f64) -> Option<Self> {
        Some(Self {
            threshold: c.threshold(Side::Left, GAIN, 1.)?,
            lit: calibrate(s, kept).filter(|p| p.fit.accepted()),
            dark: dark_check(s, kept),
        })
    }
    pub fn drift(self) -> Option<f64> {
        let lit = self.lit?;
        ((self.dark? / lit.captured - 1.).abs() < 0.03).then_some(lit.fit.drift)
    }
    pub fn lag(self) -> Option<f64> {
        self.threshold.lag(self.drift()?)
    }
}

/// Clock positions include the initial point and a final receipt.
/// Thermal marks begin one pitch after the origin and end at an even mark.
pub fn thin(c: &Card, s: &[Sample], kept: f64) -> Option<Estimate> {
    if s.len() % 2 != 0 || c.motion.len() < 3 {
        return None;
    }
    let end = c.motion.len() - 1;
    let mut positions: Vec<_> = c.motion[..end].iter().copied().step_by(2).collect();
    positions.push(c.motion[end]);
    let coarse = Card {
        motion: positions,
        own: c.own,
        receipt: c.receipt,
    };
    let half: Vec<_> = s.iter().skip(1).step_by(2).copied().collect();
    Estimate::read(&coarse, &half, kept)
}

/// A sensitivity warning only. A common bias can survive thinning.
pub fn stable(fine: Option<f64>, coarse: Option<f64>) -> bool {
    fine.zip(coarse)
        .is_some_and(|(x, y)| x.abs() > 2. * (x - y).abs())
}
