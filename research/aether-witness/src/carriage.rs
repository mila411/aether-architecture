//! A second load on the reference pair. A departing pointer pins the
//! moving carriage, wherever it actually is, until the apparatus is reset.
use crate::{Load, Motion, Pointer, Shape, Transfer, Travel};
use aether_harp::Result;
const G: f64 = 0.002;
const K: f64 = 0.002;
const M: f64 = 1. / 8000.;
const DRAG: f64 = 0.001;
const GAIN: f64 = 2.75;
const CLEAR: f64 = 0.32;

#[derive(Clone, Copy, Debug)]
pub struct Carriage {
    pub pointer: Pointer,
    pub slide: Motion,
    base: f64,
    lever: bool,
    reverse: bool,
}

impl Carriage {
    /// Intercept fixed by the two loaded throws on the 64-site road.
    pub fn calibrated(lever: bool, reverse: bool) -> Self {
        let base = if lever {
            0.027539158376496675
        } else {
            0.03660689904477761
        };
        Self::new(base, lever, reverse).unwrap()
    }
    pub fn new(base: f64, lever: bool, reverse: bool) -> Result<Self> {
        Ok(Self {
            pointer: Pointer::new(Shape {
                roof: base,
                ..Shape::calibrated()
            })?,
            slide: Motion::default(),
            base,
            lever,
            reverse,
        })
    }
    pub fn rise(self) -> f64 {
        if self.lever {
            GAIN * (self.slide.x - CLEAR).max(0.)
        } else {
            0.
        }
    }
    pub fn pinned(self) -> bool {
        self.pointer.motion != Motion::default() || self.pointer.phase != Travel::Driven
    }
    pub fn held(self) -> f64 {
        self.slide.energy(M, K)
    }

    fn roll(&mut self, r: &mut f64, h: f64) -> (f64, f64) {
        let y = &mut self.slide;
        let f = G * *r - K * y.x;
        let v = (2. * M * y.v + h * f) / (2. * M + h * DRAG + 0.5 * h * h * (K + 0.5 * G * G));
        let j = G * h * v;
        let work = j * (*r - 0.25 * j);
        *r -= 0.5 * j;
        y.x += h * v;
        y.v = 2. * v - y.v;
        (work, h * DRAG * v * v)
    }
}

impl Load for Carriage {
    fn energy(&self) -> f64 {
        self.pointer.energy() + self.held()
    }
    fn advance(&mut self, s: &mut [f64; 2], h: f64) -> Result<Transfer> {
        if self.pinned() {
            return self.pointer.advance(s, h);
        }
        let (mut work, mut heat) = (0., 0.);
        if !self.reverse {
            (work, heat) = self.roll(&mut s[0], h)
        }
        self.pointer.set_roof(self.base + self.rise())?;
        let mut flow = self.pointer.advance(s, h)?;
        if self.pinned() {
            heat += 0.5 * M * self.slide.v * self.slide.v;
            self.slide.v = 0.;
        } else if self.reverse {
            (work, heat) = self.roll(&mut s[0], h);
            self.pointer.set_roof(self.base + self.rise())?;
        }
        flow.heat += heat;
        flow.work[0] += work;
        Ok(flow)
    }
}
