//! Equipment outside the sheet. Coordinates belong to the lamp array.
//! The receiving counter gets only a stream of total transmitted energies.
use crate::{bench::Patch, *};

pub const SAMPLES: usize = 321;
pub const LAST: usize = 52;
pub const PILOT: f64 = 1. / 32.;

#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub site: usize,
    pub start: usize,
    pub gap: usize,
    pub radius: usize,
    pub amplitude: f64,
    pub back_first: bool,
}

impl Pair {
    pub fn at(site: usize, back_first: bool) -> Self {
        Self {
            site,
            start: 0,
            gap: 8,
            radius: 3,
            amplitude: 2.,
            back_first,
        }
    }
    pub fn flash(self, t: usize) -> Option<Patch> {
        let d = t.checked_sub(self.start)?;
        if d != 0 && d != self.gap {
            return None;
        }
        Some(Patch {
            center: self.site,
            radius: self.radius,
            beam: Beam::new(H * self.amplitude, self.back_first ^ (d > 0)),
        })
    }
}

/// An experimental input. A flash replaces the pilot over its footprint.
#[derive(Clone, Debug)]
pub struct Lamps {
    pub pairs: Vec<Pair>,
    pub front: Beam,
}
impl Lamps {
    pub fn standard(a: bool, b: bool) -> Self {
        Self {
            pairs: vec![Pair::at(SAMPLES / 2 - 32, a), Pair::at(SAMPLES / 2 + 32, b)],
            front: Beam::new(H * PILOT, false),
        }
    }
    pub fn input(&self, t: usize, n: usize, edge: Boundary) -> impl Fn(usize) -> Beam {
        let patches: Vec<_> = self.pairs.iter().filter_map(|p| p.flash(t)).collect();
        let base = self.front;
        move |i| {
            patches
                .iter()
                .map(|p| p.at(i, n, edge))
                .find(|x| x.ray != DARK)
                .unwrap_or(base)
        }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Counter {
    pub floor: f64,
    pub pulses: usize,
    pub receiving: bool,
}
impl Counter {
    pub fn listen(&mut self, power: f64) {
        let lit = power > self.floor;
        self.pulses += usize::from(lit && !self.receiving);
        self.receiving = lit;
    }
    pub fn answer(self) -> &'static str {
        match self.pulses {
            4 => "equal",
            3 => "opposite",
            _ => "abstain",
        }
    }
}

/// A detector on the far side of the pilot. Back-face writes also send
/// their reflected light to this detector. It can optionally select V.
#[derive(Default, Debug, Clone, Copy)]
pub struct Bucket {
    pub total: f64,
    pub selected: f64,
}
impl Lamps {
    pub fn with_vertical_pilot(&self) -> Self {
        let mut src = self.clone();
        src.front.ray = V * self.front.ray.energy().sqrt();
        src
    }
    pub fn receive(&self, s: &mut Sheet, t: usize) -> (Ledger, Bucket) {
        let x = self.input(t, s.field.len(), s.edge);
        let mut read = Bucket::default();
        let mut bill = s.contact(&x, |i, y| {
            let ray = if x(i).back == self.front.back {
                y.through
            } else {
                y.reflected
            };
            read.total += ray.energy();
            read.selected += ray.1.power();
        });
        bill.add(s.advance());
        (bill, read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_unaddressed_front_measures_relative_order() {
        for a in [true, false] {
            for b in [true, false] {
                let mut s = Sheet::new(SAMPLES, Medium::default(), Boundary::Open);
                let lamps = Lamps::standard(a, b);
                let mut reader = Counter::default();
                for t in 0..=LAST {
                    reader.listen(s.tick(lamps.input(t, SAMPLES, s.edge)).transmitted);
                }
                assert!(!reader.receiving);
                assert_eq!(reader.answer(), if a == b { "equal" } else { "opposite" });
            }
        }
    }
    #[test]
    fn the_counter_knows_neither_quiet_duration_nor_site() {
        for gap in [1, 2, 23, 100] {
            let mut c = Counter::default();
            for _ in 0..4 {
                c.listen(0.02);
                c.listen(12.);
                for _ in 0..gap {
                    c.listen(0.);
                }
            }
            assert_eq!(c.answer(), "equal");
        }
    }
}
