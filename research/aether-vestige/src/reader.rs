//! A deliberately fitted one-payment instrument. It has no way of
//! knowing whether it is looking at a launch, a reply or a later event.
use crate::field::Flash;

pub const GAIN: f64 = 4096.;
pub const COST: f64 = 16. / GAIN;

pub fn units(f: Flash) -> i32 {
    i32::from(f.port) * (GAIN * f.work).floor() as i32
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reading {
    Aligned,
    Reversed,
    Abstain,
}

pub fn read(code: i32) -> Reading {
    match code.unsigned_abs() {
        32..=64 => Reading::Aligned,
        16..=31 | 65..=96 => Reading::Reversed,
        _ => Reading::Abstain,
    }
}
impl Reading {
    pub fn word(self) -> &'static str {
        match self {
            Self::Aligned => "aligned",
            Self::Reversed => "reversed",
            Self::Abstain => "abstain",
        }
    }
    pub fn settle(self) -> bool {
        self == Self::Aligned
    }
}
