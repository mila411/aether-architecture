//! A single paid optical sum. Knowledge of contrast and a first exposure
//! are part of this instrument. No site, mask or energy ledger enters it.
use crate::{Field, Law, AMBIENT, N, TAP};

pub const HOT: usize = N / 2;
pub const HIGH: f64 = AMBIENT + 1. / HOT as f64;

pub fn prepare(mask: u16, dose: f64) -> Field {
    assert!(mask < 1 << N && mask.count_ones() as usize == HOT);
    std::array::from_fn(|j| {
        AMBIENT
            + if mask >> j & 1 == 1 {
                dose / HOT as f64
            } else {
                0.
            }
    })
}

pub fn truth(mask: u16) -> usize {
    (0..N)
        .filter(|i| mask >> i & 1 == 1 && mask >> ((i + 1) % N) & 1 == 0)
        .count()
}

pub fn unit(law: Law) -> f64 {
    2. * TAP * law.radiation * law.pressure.powi(2) * (HIGH.sqrt() - AMBIENT.sqrt()).powi(2)
}

pub fn read(tap: f64, law: Law, floor: f64) -> usize {
    let quantum = unit(law);
    if quantum == 0. || tap < floor {
        0
    } else {
        (tap / quantum).round() as usize
    }
}

/// External calorimeter with one scalar. A withdrawal is seen through
/// the tap, an optical preparation is a known debit to the laboratory.
#[derive(Debug, Clone, Copy, Default)]
pub struct Meter {
    retained: f64,
}

impl Meter {
    pub fn temperature(self) -> f64 {
        AMBIENT + self.retained / N as f64
    }
    pub fn observe(&mut self, input: f64, tap: f64) {
        self.retained += input - tap / TAP;
    }
    pub fn predict(self, law: Law, tap: f64, floor: f64) -> usize {
        let t = self.temperature();
        if t <= 0. || tap < floor {
            return 0;
        }
        let q = 2.
            * TAP
            * law.radiation
            * law.pressure.powi(2)
            * ((t + 1. / HOT as f64).sqrt() - t.sqrt()).powi(2);
        if q > 0. {
            (tap / q).round() as usize
        } else {
            0
        }
    }
}

pub fn pulse(mask: u16) -> Field {
    std::array::from_fn(|j| ((mask >> j & 1) as f64 / HOT as f64).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn number_of_connected_intervals_wraps() {
        assert_eq!(truth(0b111000000111), 1);
        assert_eq!(truth(0b101010101010), 6);
        let law = Law::default();
        assert_eq!(read(2. * unit(law), law, 0.), 2);
        assert_eq!(read(2. * unit(law), law, 3. * unit(law)), 0);
    }
}
