//! Each transverse plane is a finite volume of one positive travelling field.
//! The entries are cell energies. Distinct time slices have disjoint support.
//! An empty vector is an exactly dark plane.
use crate::{Result, Sum, C};
use std::collections::VecDeque;

#[derive(Default, Clone, Debug)]
pub(crate) struct Plane(pub Vec<f64>);
impl Plane {
    pub fn energy(&self) -> f64 {
        self.0.iter().copied().collect::<Sum>().get()
    }
    pub fn dark(&self) -> bool {
        self.0.is_empty()
    }

    /// Take a fraction in the same direction. Form the smaller share by
    /// multiplication so that the residual of a nearly full cut is resolved.
    pub fn take(&mut self, f: f64) -> Self {
        if f == 0. || self.dark() {
            return Self::default();
        }
        if f == 1. {
            return std::mem::take(self);
        }
        let mut small = Self(
            self.0
                .iter_mut()
                .map(|v| {
                    let left = *v * f.min(1. - f);
                    *v -= left;
                    left
                })
                .collect(),
        );
        if small.0.iter().all(|e| *e == 0.) {
            small.0.clear()
        }
        if f > 0.5 {
            std::mem::swap(&mut small, self)
        }
        small
    }
    // An exported observation must actually reduce the field. Fail if
    // either share of a nontrivial split would round away at a lit site.
    pub fn release(&mut self, f: f64) -> Result<Vec<f64>> {
        if f != 0. && f != 1. {
            let fraction = f.min(1. - f);
            for &e in self.0.iter().filter(|&&x| x > 0.) {
                let small = fraction * e;
                if !(small > 0. && e - small < e) {
                    return Err("unresolved escape");
                }
            }
        }
        Ok(self.take(f).0)
    }
    fn append_slice(&mut self, other: Self) {
        if other.dark() {
            return;
        }
        if self.dark() {
            *self = other;
            return;
        }
        debug_assert_eq!(self.0.len(), other.0.len());
        for (x, y) in self.0.iter_mut().zip(other.0) {
            *x += y
        }
    }
}

/// Constant length in the local optical coordinate. A clock tick moves the
/// field one cell. An illuminated initial condition may occupy the inlet arm.
#[derive(Clone, Debug)]
pub(crate) struct Arm(VecDeque<Plane>);
impl Arm {
    pub fn new(length: usize) -> Self {
        Self(vec![Plane::default(); length].into())
    }
    pub fn prepare(&mut self, field: impl Iterator<Item = Plane>) {
        for (slot, v) in self.0.iter_mut().zip(field) {
            *slot = v
        }
    }
    pub fn fly(&mut self, field: Plane) -> Plane {
        self.0.push_back(field);
        self.0.pop_front().expect("just inserted")
    }
    pub fn energy(&self) -> f64 {
        self.0.iter().map(Plane::energy).collect::<Sum>().get()
    }
    pub fn clear(&mut self) {
        self.0.iter_mut().for_each(|p| p.0.clear())
    }
}

#[derive(Clone, Debug)]
struct Slab {
    width: f64,
    plane: Plane,
}

/// Moving-end free flight. Measure widths in units of c dt. At each
/// end the interval of crossed characteristics has width 1 - v_parallel/c.
/// The volume still inside changes by exactly the separation of the ends.
/// Binning never adds waves of different launchers or replays a transcript.
#[derive(Clone, Debug)]
pub(crate) struct Span(VecDeque<Slab>);
impl Span {
    pub fn new(steps: usize) -> Self {
        Self(VecDeque::from([Slab {
            width: steps as f64,
            plane: Plane::default(),
        }]))
    }
    pub fn fly(&mut self, beam: Plane, leave: f64, catch: f64) -> Result<Plane> {
        if !(leave.abs() < C / 2. && catch.abs() < C / 2.) {
            return Err("unresolved moving endpoint");
        }
        let width = 1. - leave / C;
        let mut need = 1. - catch / C;
        let mut incoming = Plane::default();
        while need > 0. {
            let front = self.0.front_mut().ok_or("ends crossed")?;
            if front.width <= need {
                need -= front.width;
                incoming.append_slice(self.0.pop_front().unwrap().plane);
            } else {
                if need <= front.width / 2. {
                    incoming.append_slice(front.plane.take(need / front.width));
                } else {
                    let remainder = front.plane.take((front.width - need) / front.width);
                    incoming.append_slice(std::mem::replace(&mut front.plane, remainder));
                }
                front.width -= need;
                need = 0.;
            }
        }
        self.0.push_back(Slab { width, plane: beam });
        Ok(incoming)
    }
    pub fn energy(&self) -> f64 {
        self.0
            .iter()
            .map(|f| f.plane.energy())
            .collect::<Sum>()
            .get()
    }
    pub fn width(&self) -> f64 {
        self.0.iter().map(|f| f.width).collect::<Sum>().get()
    }
    pub fn clear(&mut self) {
        self.0.iter_mut().for_each(|s| s.plane.0.clear())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_volumes_match_independent_characteristic_intersections() {
        let mut flight = Span::new(8);
        let (mut a, mut b) = (8., 0.);
        let mut segments = Vec::new();
        for k in 0..100 {
            let v = -(k % 5) as f64 / 8.;
            let w = (k % 3) as f64 / 4.;
            let (start, end) = (a, a + 1. - v / C);
            a = end;
            let (left, right) = (b, b + 1. - w / C);
            b = right;
            let energy = (k + 1) as f64;
            segments.push((start, end, energy));
            let e: f64 = segments
                .iter()
                .map(|&(x, y, q)| {
                    let covered = (right.min(y) - left.max(x)).max(0.);
                    q * covered / (y - x)
                })
                .sum();
            let got = flight.fly(Plane(vec![energy, 3. * energy]), v, w).unwrap();
            assert!((got.energy() - 4. * e).abs() < 1e-12);
            assert_eq!(flight.width(), a - b);
            if e > 0. {
                assert!((got.0[0] - e).abs() < 2e-13);
            }
        }
    }

    #[test]
    fn a_tap_cannot_leave_every_bit_of_the_light_in_the_arm() {
        let mut ray = Plane(vec![0.25]);
        assert!(ray.release(1e-20).is_err());
        assert_eq!(ray.energy(), 0.25);
        let small = 2_f64.powi(-42);
        let missed = ray.release(1. - small).unwrap();
        assert_eq!(ray.energy(), small / 4.);
        assert_eq!(missed[0] + ray.energy(), 0.25);
    }
}
