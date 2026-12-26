//! The laboratory fixes a separation and translates both supports.
//! Time is measured here. The constitutive laws never inspect a date.
use crate::{Pair, Result};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub length: f64,
    pub drift: f64,
}

impl Span {
    pub const REST: Self = Self {
        length: 1.,
        drift: 0.,
    };

    /// A family with the same round trip. This constructs a laboratory
    /// control. No moving apparatus is shortened by the dynamics.
    pub fn family(half_trip: f64, drift: f64) -> Self {
        Self {
            length: half_trip * (1. - drift * drift),
            drift,
        }
    }

    /// Left to right and right to left. Wave speed in the medium is one.
    pub fn times(self) -> Result<Pair> {
        if !(1e-6..=32.).contains(&self.length) || self.drift.abs() >= 1. || !self.drift.is_finite()
        {
            return Err("need positive separation and subsonic supports");
        }
        Ok(Pair(
            self.length / (1. - self.drift),
            self.length / (1. + self.drift),
        ))
    }

    /// An exact number of cells in each direction, with no fractional
    /// interpolation of velocities or silent rounding of a delay.
    pub fn mesh(self, n: usize) -> Result<Mesh> {
        if !(16..=16384).contains(&n) {
            return Err("unsupported number of cells per unit");
        }
        let Pair(a, b) = self.times()?;
        let count = |d: f64| {
            let x = d * n as f64;
            if (x.round() - x).abs() > 2e-11 || !(1.0..=65536.).contains(&x.round()) {
                return Err("resolve each flight in a positive integer number of cells");
            }
            Ok(x.round() as usize)
        };
        Ok(Mesh {
            n,
            plus: count(a)?,
            minus: count(b)?,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Mesh {
    pub n: usize,
    pub plus: usize,
    pub minus: usize,
}
impl Mesh {
    pub fn step(self) -> f64 {
        1. / self.n as f64
    }
    pub fn cells(self, cut: f64) -> Result<usize> {
        let x = cut * self.n as f64;
        if !(1.0..=4_194_304.).contains(&x) || (x.round() - x).abs() > 2e-10 {
            return Err("unsupported cut");
        }
        Ok(x.round() as usize)
    }
}

/// Both incoming strips leave the road before either outgoing strip
/// is installed. Neither station can see the other station's update.
#[derive(Clone, Debug)]
pub(crate) struct Roads<T> {
    pub plus: VecDeque<T>,
    pub minus: VecDeque<T>,
}
impl<T: Default + Clone> Roads<T> {
    pub fn empty(mesh: Mesh) -> Self {
        Self {
            plus: VecDeque::from(vec![T::default(); mesh.plus]),
            minus: VecDeque::from(vec![T::default(); mesh.minus]),
        }
    }
    pub fn take(&mut self) -> (T, T) {
        (
            self.minus.pop_front().unwrap(),
            self.plus.pop_front().unwrap(),
        )
    }
    pub fn send(&mut self, left: T, right: T) {
        self.plus.push_back(left);
        self.minus.push_back(right);
    }
}
