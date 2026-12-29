#![forbid(unsafe_code)]
//! Independent weak-light calculation on one free skin, with unit linear
//! mass and acoustic speed. Over the observed interval no wave wraps around.
use std::f64::consts::PI;

const C: f64 = 8.0;
const WIDTH: f64 = 0.5;
const TAU: f64 = 0.25;
const END: f64 = 2.0 * WIDTH + TAU;
const OMEGA: f64 = PI / TAU;
const GAPS_IN_QUARTERS: [usize; 14] = [0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16];

// The causal convolution of (1 - cos z), (1 - cos z) and sin z.
// Its Laplace transform is 1 / [p² (1+p²)³].
fn primitive(z: f64) -> f64 {
    if z <= 0. {
        return 0.;
    }
    let (s, c) = z.sin_cos();
    z + ((z * z - 15.) * s + 7. * z * c) / 8.
}

// Project the unit pressure onto a right-moving characteristic. Up to a
// time shift this gives b = f * f * k. Each raised cosine f lasts 2π in
// angle, k is the half sine ω sin(ω t)/c. Symmetry reduces the support
// to 0..=5π/2 where only the first three shifted terms contribute.
fn profile(t: f64) -> f64 {
    let z = OMEGA * t.min(END - t);
    (primitive(z) + primitive(z - PI) - 2. * primitive(z - 2. * PI)) / (C * WIDTH * WIDTH * OMEGA)
}

// One half of the autocorrelation. For one spot each of the two
// travelling waves has velocity E*b/2 and energy density (E*b/2)².
// Between spots only the forward wave reaches the other illuminated area.
fn coefficient(j: usize, n: usize) -> f64 {
    if j >= 5 {
        return 0.;
    }
    let offset = j as f64 * TAU;
    let h = TAU / n as f64;
    let panels = (5 - j) * n;
    (0..panels)
        .map(|i| {
            let t = (i as f64 + 0.5) * h;
            profile(t) * profile(t + offset)
        })
        .sum::<f64>()
        * h
        / 2.
}

// A check on the quadrature for integer multiples of TAU. Write G(z) as
// the sum of primitive(z - iπ) weighted by [1, 1, -2, -2, 1, 1].
// Integrating G(z) G(z + jπ) / (512π³) on the successive half periods
// yields a constant, an inverse square and a square term in π.
fn exact(j: usize) -> f64 {
    let (a, b, d) = match j {
        0 => (80210., 362430., 606.),
        1 => (51770., 92160., -450.),
        2 => (21240., -180180., 176.),
        3 => (9670., -92160., -30.),
        4 => (95., -1035., 1.),
        _ => return 0.,
    };
    (a + b / PI.powi(2) + d * PI.powi(2)) / 1_966_080.
}

fn main() {
    println!("gap,n,single,contrast");
    // Separation 2 corresponds to eight quarters of acoustic travel.
    for gap in GAPS_IN_QUARTERS {
        let g = gap as f64 * TAU;
        let lag = gap.abs_diff(8);
        for (n, tol) in [(2, 3e-7), (4, 1e-9), (8, 4e-12), (16, 2e-14)] {
            let single = coefficient(0, n);
            let contrast = coefficient(lag, n);
            assert!((single - exact(0)).abs() < tol);
            assert!((contrast - exact(lag)).abs() < tol);
            println!("{g:.16e},{n},{single:.16e},{contrast:.16e}");
        }
    }
}
