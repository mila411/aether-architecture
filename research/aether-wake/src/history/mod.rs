//! A supplied application and optical equipment. The only persistent
//! physical state in either worker is a Ring. All counters are observations.
pub mod bench;
mod ledger;
pub mod order;
use crate::{guide::TRANSMIT, lab::AGE, opposite::collect, *};
pub use ledger::*;

pub const AMPLITUDE: f64 = 1. / 64.;
pub const FRAME: usize = 32;
pub const FUTURE: usize = 128;
pub const JOB_PRICE: f64 = 1. / 256.;
pub const EYE_PRICE: f64 = 1. / 4096.;
pub const JOB_TAP: f64 = 1. / 32.;
pub const EYE_TAP: f64 = 1. / 256.;
pub const SOURCE_TAP: f64 = 1. / 128.;
pub const BEAM: f64 = N as f64 * AMPLITUDE * AMPLITUDE;

/// Exact finite alphabet. It cannot carry old keys in a mantissa,
/// signed zero, site order metadata or an application identifier.
pub type Front = [i8; N];
pub const NOTHING: Front = [0; N];

#[derive(Clone, Copy, Debug, Default)]
pub struct Observed {
    pub incident: f64,
    pub reflected: f64,
    pub detector: f64,
    pub bonds: f64,
    pub direct: f64,
    pub eye: f64,
    pub effect: f64,
    pub sent: f64,
}
impl Observed {
    pub fn removed(self) -> f64 {
        self.reflected
            + self.detector
            + self.bonds
            + self.direct
            + self.eye
            + self.effect
            + self.sent
    }
    pub fn error(self, remaining: f64) -> f64 {
        (N as f64 + self.incident - self.removed() - remaining).abs()
    }
}

/// The fraction is removed even if the sum at the plate is too small.
/// No leftover can be spent twice. The difference ports leave too.
pub fn plate(w: &mut Line, share: f64) -> (f64, f64) {
    let mut beams = [ZERO; N];
    for (v, b) in w.0.iter_mut().zip(&mut beams) {
        (*v, *b) = v.mix(ZERO, share);
    }
    let total = power(&beams);
    let common = collect(&beams).power();
    assert!(common <= total + 1e-12);
    (common, total)
}

#[derive(Clone, Debug)]
pub struct Worker {
    pub motion: Line,
    pub book: Ledger,
    pub observed: Observed,
}
impl Worker {
    pub fn new() -> Self {
        Self::prepared(AGE)
    }
    pub fn prepared(age: usize) -> Self {
        // Reproduce the free preparation including its losses. A call to
        // supply the next field cannot put back any of the exported light.
        let mut w: Line = crate::lab::stripe(1e-4);
        let mut observed = Observed::default();
        for _ in 0..age {
            observed.bonds += w.step(Law::default()).energy();
        }
        assert!(observed.error(w.energy()) < 1e-9);
        Self {
            motion: w,
            book: Ledger::default(),
            observed,
        }
    }
    pub fn advance(&mut self, law: Law) -> f64 {
        let f = self.motion.step(law);
        let p = power(&f.bonds);
        self.observed.bonds += p;
        self.observed.direct += power(&f.leak);
        p
    }
    /// Every proposed effect and reply costs a new withdrawal.
    pub fn offer(&mut self, request: Entry, price: f64) -> Answer {
        assert!(price > 0.);
        let (signal, total) = plate(&mut self.motion, JOB_TAP);
        self.observed.effect += total;
        if signal >= price {
            self.book.record(request, signal)
        } else {
            Answer::refused(signal)
        }
    }
    /// One site-independent plate drives the optical modulator. An
    /// unsuccessful attempt emits no frame and exports the withdrawal.
    pub fn emit(&mut self, sign: i8, reversed: u16) -> Front {
        assert!(matches!(sign, 1 | -1) && reversed < 1 << N);
        self.advance(Law::default());
        let (signal, total) = plate(&mut self.motion, SOURCE_TAP);
        if signal < BEAM {
            self.observed.direct += total;
            return NOTHING;
        }
        self.observed.sent += BEAM;
        self.observed.direct += total - BEAM;
        std::array::from_fn(|i| if reversed >> i & 1 == 0 { sign } else { -sign })
    }
    /// The signal-independent load is present on every site even on a
    /// dark contact. Only the detector's first pixel is digitized.
    pub fn receive(&mut self, input: Front, slot: bool, eye: Eye) -> Reading {
        let mut sign = 0.;
        let mut returned = 0.;
        let mut incoming = 0.;
        for (i, (v, u)) in self.motion.0.iter_mut().zip(input).enumerate() {
            assert!((-1..=1).contains(&u));
            let ray = X * (u as f64 * AMPLITUDE);
            incoming += ray.power();
            let (remain, tap) = ray.mix(ZERO, 0.25);
            self.observed.detector += tap.power();
            if i == 0 {
                sign = -tap.0;
            }
            let reflection;
            (*v, reflection) = v.mix(remain, eye.coupling);
            returned += reflection.power();
        }
        self.observed.reflected += returned;
        self.observed.incident += incoming;
        let light = self.advance(eye.law);
        let mut symbol = 0;
        let mut fee = 0.;
        if slot && eye.enabled {
            let (signal, total) = plate(&mut self.motion, eye.fraction);
            self.observed.eye += total;
            fee = signal;
            if signal >= eye.price && sign.abs() >= AMPLITUDE * 0.25 {
                symbol = if sign > 0. { 1 } else { -1 };
            }
        }
        Reading {
            symbol,
            fee,
            returned,
            incoming,
            light,
        }
    }
    pub fn check(&self) -> f64 {
        let diff = self.observed.error(self.motion.energy());
        assert!(diff < 1e-9);
        diff
    }
}
impl Default for Worker {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Reading {
    pub symbol: i8,
    pub fee: f64,
    pub returned: f64,
    pub incoming: f64,
    pub light: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Eye {
    pub law: Law,
    pub enabled: bool,
    pub fraction: f64,
    pub price: f64,
    pub coupling: f64,
}
impl Default for Eye {
    fn default() -> Self {
        Self {
            law: Law::default(),
            enabled: true,
            fraction: EYE_TAP,
            price: EYE_PRICE,
            coupling: TRANSMIT,
        }
    }
}
