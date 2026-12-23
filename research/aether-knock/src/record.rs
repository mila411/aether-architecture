//! The complete local interface to the observer, in order of reception.
use crate::medium::Light;

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub sent: Light,
    pub got: Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark(pub [i32; 4]);

impl Sample {
    pub fn values(self) -> [f64; 4] {
        [self.sent.a, self.sent.b, self.got.a, self.got.b]
    }
    pub fn read(self, gain: u32) -> Option<Mark> {
        let vals = self.values().map(|v| (v * f64::from(gain)).round());
        (gain > 0
            && vals
                .iter()
                .all(|&x| (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&x)))
        .then(|| Mark(vals.map(|v| v as i32)))
    }
}
impl Mark {
    pub fn returned(self) -> bool {
        self.0[2] != 0 || self.0[3] != 0
    }
}
