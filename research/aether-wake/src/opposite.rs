//! Paid common-mode port. The driver supplies finite exposure windows.
//! The detector sees one ray, never the signs stored at the individual sites.
use crate::{lab::signs, power, Law, Pair, Ring, X, ZERO};

pub const SHARE: f64 = 1. / 128.;
pub const FLOOR: f64 = 1e-5;
pub const WINDOW: usize = 64;

pub fn tapped() -> Law {
    Law {
        leak: SHARE,
        ..Law::default()
    }
}

/// The other S-1 ports go to a dump. Their joint energy is the
/// incident total minus the common component.
pub fn collect<const S: usize>(taps: &[Pair; S]) -> Pair {
    taps.iter().copied().fold(ZERO, |a, b| a + b) * (S as f64).sqrt().recip()
}

/// All balanced masks at a fixed size, in increasing binary order.
pub fn words<const S: usize>() -> impl Iterator<Item = u32> {
    assert!((2..=20).contains(&S) && S % 2 == 0);
    (0..1u32 << S).filter(|m| m.count_ones() as usize == S / 2)
}

pub fn word<const S: usize>(m: u32) -> Ring<S> {
    assert!(S <= 20 && m < 1u32 << S);
    let mut w = Ring::still();
    assert_eq!(
        power(&w.swap(std::array::from_fn(|i| X * if m >> i & 1 == 1 {
            1.
        } else {
            -1.
        }))),
        0.
    );
    w
}

/// Reference enumeration, never called from the motion or the readout.
pub fn opposite<const S: usize>(m: u32) -> (bool, bool) {
    let different = |i, j| ((m >> i) ^ (m >> j)) & 1u32 != 0;
    let shift = (2..S)
        .step_by(2)
        .any(|k| (0..S).all(|i| different(i, (i + k) % S)));
    let mirror = (1..S)
        .step_by(2)
        .any(|h| (0..S).all(|i| different(i, (h + S - i) % S)));
    (shift, mirror)
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Detector {
    pub first: usize,
    pub peak: f64,
    pub total: f64,
}
impl Detector {
    pub fn listen(&mut self, t: usize, ray: Pair, cut: f64) {
        let p = ray.power();
        self.peak = self.peak.max(p);
        self.total += p;
        if self.first == 0 && p > 0. && p >= cut {
            self.first = t;
        }
    }
}

/// The incident dose is a calibration. No internal state enters the decision.
pub fn observe<const S: usize>(
    mut medium: Ring<S>,
    law: Law,
    delay: bool,
) -> (Detector, [Pair; WINDOW], f64, f64) {
    let init = medium.energy();
    let mut rays = [ZERO; WINDOW];
    let mut meter = Detector::default();
    let mut lost = 0.;
    let mut old = ZERO;
    for (i, pulse) in rays.iter_mut().enumerate() {
        let mut f = medium.step(law);
        if delay {
            std::mem::swap(&mut f.leak[0], &mut old);
        }
        *pulse = collect(&f.leak);
        let waste = f.energy() - pulse.power();
        assert!(waste >= -1e-12);
        lost += waste;
        meter.listen(i + 1, *pulse, FLOOR * init);
    }
    // The final delayed sample is still travelling.
    let err = (init - medium.energy() - meter.total - lost - old.power()).abs();
    assert!(err < 1e-9);
    (meter, rays, medium.energy(), err)
}

/// One operational reading of the twelve-site device, not the ground truth.
pub fn trial(mask: u16) -> Detector {
    observe(signs(mask), tapped(), false).0
}
