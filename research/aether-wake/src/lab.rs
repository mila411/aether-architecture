//! Preparations and measurements supplied by the laboratory.
use crate::{power, Law, Line, Pair, Ring, N, X, ZERO};

/// Unit mean intensity with an alternating amplitude error, no net dose change.
pub fn stripe<const S: usize>(eps: f64) -> Ring<S> {
    let mut wave = Ring::still();
    let scale = (1. + eps * eps).sqrt().recip();
    let old = wave.swap(std::array::from_fn(|i| {
        X * ((1. + if i % 2 == 0 { eps } else { -eps }) * scale)
    }));
    assert_eq!(power(&old), 0.);
    wave
}
pub fn signs(mask: u16) -> Line {
    assert!(mask < 1 << N);
    let mut wave = Line::still();
    wave.swap(std::array::from_fn(|i| {
        X * if mask >> i & 1 == 1 { 1. } else { -1. }
    }));
    wave
}
pub fn single() -> Line {
    let mut wave = Line::still();
    let mut impulse = [ZERO; N];
    impulse[0] = X * (N as f64).sqrt();
    wave.swap(impulse);
    wave
}
pub fn balanced() -> impl Iterator<Item = u16> {
    (0..1u16 << N).filter(|x| x.count_ones() == (N / 2) as u32)
}
pub fn boundaries(mask: u16) -> usize {
    (0..N)
        .filter(|i| ((mask >> i) ^ (mask >> ((i + 1) % N))) & 1 != 0)
        .count()
}
pub const AGE: usize = 512;

pub fn aged(law: Law) -> Line {
    let mut w = stripe(1e-4);
    for _ in 0..AGE {
        w.step(law);
    }
    w
}

/// Linearization in the frame turning with the common motion at
/// intensity i. Return trace, determinant and spectral radius of the
/// two-real-dimensional alternating perturbation map.
pub fn tangent(law: Law, i: f64) -> (f64, f64, f64) {
    assert!(law.leak == 0.);
    let h = law.constant + law.twist * i;
    let shear = 4. * law.twist * i / (1. + h * h);
    let Pair(c, s) = X.turn(law.link).turn(law.link);
    let keep = 1. - law.out;
    let tr = keep * (2. * c + shear * s);
    let det = keep * keep;
    let radius = 0.5 * (tr.abs() + (tr * tr - 4. * det).max(0.).sqrt());
    (tr, det, if tr * tr > 4. * det { radius } else { keep })
}
