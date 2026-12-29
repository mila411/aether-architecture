#![forbid(unsafe_code)]
//! Weak return on a fixed flight path. Two equal, initially stationary
//! turning bodies each rotate the light through π/2 in 1/8 of a time unit.
//! All coordinates here are local to the illuminated material. The result
//! assumes a delay of exactly half an acoustic circuit from entrance to entrance.
//! Only integrals of the incident profile occur. No ring solver or saved data.
use std::f64::consts::PI;

const C: f64 = 8.;
const W: f64 = 0.5;
const TURN: f64 = 0.25;
const CORNER: f64 = 0.125;
const OMEGA: f64 = PI / TURN; // Also π/(2 CORNER) and 2π/W.

fn weights(n: usize, step: f64) -> Vec<f64> {
    assert!(n > 0 && n % 2 == 0);
    (0..=n)
        .map(|i| {
            let w = if i == 0 || i == n {
                1.
            } else if i % 2 == 1 {
                4.
            } else {
                2.
            };
            w * step / 3.
        })
        .collect()
}

// Raised cosine on [0,W] and its cumulative fluence.
fn pulse(t: f64) -> f64 {
    (1. - (OMEGA * t).cos()) / W
}
fn fluence(t: f64) -> f64 {
    let u = t.clamp(0., W);
    (u - (OMEGA * u).sin() / OMEGA) / W
}

// Common velocity over the width and depth of each corner. The dot
// product of two direction derivatives at age difference u is ω² cos(ωu).
// At fixed u the available age interval has length CORNER-|u|. Terms
// at +u and -u share this weight. The factor two counts the two corners.
fn steering(t: f64, grid: &[f64], half: f64) -> f64 {
    let sum: f64 = grid
        .iter()
        .enumerate()
        .map(|(i, weight)| {
            let u = i as f64 * half;
            weight * (CORNER - u) * (OMEGA * u).cos() * (fluence(t + u) + fluence(t - u))
        })
        .sum();
    2. * (OMEGA / C).powi(2) * sum
}

// Pressure kernel k = -μ'/c of the half-turn.
fn k(a: f64) -> f64 {
    OMEGA * (OMEGA * a).sin() / C
}

// Analytic convolution of the temporal pulse with k. Integrate
// (1 - cos(ωt-b)) sin b over the allowed ages b = ωa.
fn drive(t: f64) -> f64 {
    if t <= 0. || t >= W + TURN {
        return 0.;
    }
    let (s, c) = (OMEGA * t).sin_cos();
    let at = |b: f64| -b.cos() - 0.5 * (c * b.sin().powi(2) + s * (b - b.sin() * b.cos()));
    (at(OMEGA * t.min(TURN)) - at(OMEGA * (t - W).max(0.))) / (W * C)
}

// Coefficients of the fractional losses E r(X,T) on the first pass and
// E r_g(T)/M in steering. The cusp at Y=X is on a Simpson panel boundary.
fn project(n: usize) -> [f64; 15] {
    let h = TURN / n as f64;
    let half = 0.5 * h;
    let corner = weights(n, half);
    let skin = weights(2 * n, half);
    let x_weights: Vec<_> = weights(4 * n, half)
        .iter()
        .enumerate()
        .map(|(i, w)| w * pulse(i as f64 * half))
        .collect();
    // H(u) = ∫ k(a) drive(u+a) da, including negative u down to -W.
    let reception: Vec<f64> = (0..=8 * n)
        .map(|u| {
            skin.iter()
                .enumerate()
                .map(|(i, w)| {
                    let a = i as f64 * half;
                    w * k(a) * drive(u as f64 * half - W + a)
                })
                .sum()
        })
        .collect();
    // b = f * drive is the complete wave projected onto either characteristic.
    let wave: Vec<f64> = (0..=10 * n)
        .map(|j| {
            x_weights
                .iter()
                .enumerate()
                .map(|(i, w)| w * drive((j as f64 - i as f64) * half))
                .sum()
        })
        .collect();
    let route: Vec<_> = (0..=2 * n)
        .map(|j| steering(j as f64 * h, &corner, half))
        .collect();
    let wk = weights(n, h);
    let wx: Vec<_> = weights(2 * n, h)
        .iter()
        .enumerate()
        .map(|(i, w)| w * pulse(i as f64 * h))
        .collect();
    let shape: Vec<_> = (0..=2 * n)
        .map(|i| {
            let a = i as f64 * half;
            (k(a), (OMEGA * a).cos())
        })
        .collect();
    let mut profiles = vec![[0.; 2]; 5 * n + 1];
    let (mut loss, mut price) = (0., 0.);
    let mut symmetry = 0_f64;
    for j in 1..2 * n {
        price += wx[j] * route[j];
        symmetry = symmetry.max((route[j] + route[2 * n - j] - 4. / (C * C)).abs());
        for i in 1..2 * n {
            let r: f64 = 0.5
                * x_weights
                    .iter()
                    .enumerate()
                    .map(|(y, w)| w * reception[4 * n + 2 * j - (2 * i).abs_diff(y)])
                    .sum::<f64>();
            loss += wx[i] * wx[j] * r;
            // At aligned opposite incidence the two first-order velocities
            // sum to the complete wave A. ak gives A times k at optical age l.
            let ak = |l: usize| {
                0.5 * (wave[2 * (i + j) + l] + wave[2 * (2 * n - i + j) + l]) * shape[l].0
            };
            let mut past = 0.;
            let scale = 0.5 * wx[i] * pulse(j as f64 * h);
            for (a, w) in wk.iter().enumerate() {
                let l = 2 * a;
                if a > 0 {
                    past += h * (ak(l - 2) + 4. * ak(l - 1) + ak(l)) / 6.;
                }
                let (kernel, mu) = shape[l];
                let q = mu * ak(l) / C - kernel * past;
                // At fixed z = T + age + W - X the measure is dX d(age).
                let p = &mut profiles[2 * n - i + j + a];
                p[0] += scale * w * (q + kernel * r);
                p[1] += scale * w * kernel * route[j];
            }
        }
    }
    // Under (X,T,a) -> (W-X,W-T,TURN-a), μ changes sign and the two
    // partial integrals of k A join to r(X,T)+r(X,W-T). Hence G is odd.
    // The steering identity gives V(z)+V(D-z)=2 b(z)/c², D=2W+TURN.
    let (mut odd_error, mut even_error) = (0_f64, 0_f64);
    let (mut even_square, mut odd_square) = (0., 0.);
    let wz = weights(5 * n, h);
    for (j, w) in wz.iter().enumerate() {
        let [g, v] = profiles[j];
        let [rg, rv] = profiles[5 * n - j];
        odd_error = odd_error.max((g + rg).abs());
        even_error = even_error.max((v + rv - 2. * wave[2 * j] / C.powi(2)).abs());
        even_square += 0.5 * w * (v + rv).powi(2);
        odd_square += 0.5 * w * (v - rv).powi(2);
    }
    let (mut ideal, mut cross, mut square, mut p0, mut pg) = (0., 0., 0., 0., 0.);
    for ([a, b], w) in profiles.into_iter().zip(wz) {
        p0 += 2. * w * a;
        pg += 2. * w * b;
        ideal += 2. * w * a * a;
        cross += 4. * w * a * b;
        square += 2. * w * b * b;
    }
    let at = |m: f64| ideal + cross / m + square / (m * m);
    [
        ideal,
        cross,
        square,
        at(1.),
        at(4.),
        at(16.),
        loss,
        price,
        p0,
        pg,
        symmetry,
        odd_error,
        even_error,
        even_square,
        odd_square,
    ]
}

fn main() {
    let steps: &[usize] = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => &[8, 16, 32, 64],
        [flag] if flag == "--fine" => &[8, 16, 32, 64, 128, 256],
        _ => panic!("usage: coil_projection [--fine]"),
    };
    println!("n,ideal,cross,square,m1,m4,m16,loss,steering,p0,pg,symmetry,g_odd_error,v_even_error,even_square,odd_square");
    // Drum's closed integral for the loss in one isolated half-turn.
    let first = (80_210. + 362_430. / PI.powi(2) + 606. * PI.powi(2)) / 1_966_080.;
    let mut previous: Option<[f64; 15]> = None;
    for &n in steps {
        let result = project(n);
        let [ideal, cross, square, _, _, _, loss, price, p0, pg, symmetry, odd_error, even_error, even_square, odd_square] =
            result;
        // Quadrature checks on these nested grids. The n^-4 tolerances are
        // empirical. The limits follow from the pulse and momentum balances.
        let tol = 0.03 / (n as f64).powi(4);
        assert!((loss - first).abs() < tol);
        assert!((price - 2. / C.powi(2)).abs() < tol && symmetry < tol);
        assert!(p0.abs() < 1e-13 && (pg - 4. / C.powi(3)).abs() < tol);
        // The even profile b/c² survives every choice of M. It costs
        // 4 R(0)/(c⁴ M²). Only the odd component can interfere with G.
        assert!(odd_error < 1e-13 && even_error < tol);
        let floor = 4. * first / C.powi(4);
        assert!((even_square - floor).abs() < tol);
        assert!((even_square + odd_square - square).abs() < 1e-14);
        assert!(cross * cross <= 4. * ideal * odd_square);
        assert!(cross * cross <= 4. * ideal * (square - floor));
        // Remove the constant component of the steering profile before
        // Cauchy-Schwarz. The ideal profile has zero signed integral.
        let spread = square - pg * pg / (2. * (2. * W + TURN));
        assert!(cross * cross <= 4. * ideal * spread);
        if let Some(old) = previous {
            for i in 0..6 {
                assert!((result[i] - old[i]).abs() < tol);
            }
        }
        previous = Some(result);
        print!("{n}");
        for value in result {
            print!(",{value:.16e}");
        }
        println!();
    }
}
