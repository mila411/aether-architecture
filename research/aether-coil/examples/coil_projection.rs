#![forbid(unsafe_code)]
//! Weak return for material or moving span endpoints. Two equal, initially stationary
//! turning bodies each rotate the light through π/2 in 1/8 of a time unit.
//! All coordinates here are local to the illuminated material. The result
//! assumes half an acoustic circuit from entrance to entrance at rest.
//! The default is Material. The --free calculation was derived after the
//! moving-end simulations. Both use only the first trip from rest.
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

fn slope(t: f64) -> f64 {
    OMEGA * (OMEGA * t).sin() / W
}

// Primitive of F, linear beyond the trailing edge.
fn displacement(t: f64) -> f64 {
    let u = t.clamp(0., W);
    (0.5 * u * u + ((OMEGA * u).cos() - 1.) / OMEGA.powi(2)) / W + (t - W).max(0.)
}

// A ray enters the first corner at T and exits it at T+g. Integrate
// -ω cos(ωa) there and +ω sin(ωa) at the receiver, whose local clock
// starts at the first unperturbed arrival. Change a to g-a at launch.
// The time shift is E d(T)/M, the stretch is 1 + E d'(T)/M.
fn flight(t: f64, grid: &[f64], half: f64) -> (f64, f64) {
    let (mut d, mut rate) = (0., 0.);
    for (i, w) in grid.iter().enumerate() {
        let a = i as f64 * half;
        let wt = w * k(a) / C;
        d += wt * (displacement(t + a) + displacement(t - a));
        rate += wt * (fluence(t + a) + fluence(t - a));
    }
    (d, rate)
}

// Twice the even part of the combined projection, beyond the material
// term 2b/c². The odd part of d is (T-W/2)/c². Differentiate its product
// with the pulse and convolve independently with the analytic drive.
fn even_shift(z: f64, grid: &[f64], half: f64) -> f64 {
    grid.iter()
        .enumerate()
        .map(|(i, w)| {
            let t = i as f64 * half;
            w * (pulse(t) + (t - W / 2.) * slope(t)) * drive(z - t)
        })
        .sum::<f64>()
        / C.powi(2)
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
fn project(n: usize, free: bool) -> ([f64; 15], [f64; 6]) {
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
    let delays: Vec<_> = (0..=2 * n)
        .map(|j| {
            if free {
                flight(j as f64 * h, &corner, half)
            } else {
                (0., 0.)
            }
        })
        .collect();
    let full_grid = weights(4 * n, half);
    let wk = weights(n, h);
    let wt = weights(2 * n, h);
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
    let mut profiles = vec![[0.; 3]; 5 * n + 1];
    let (mut mean_delay, mut delay_symmetry) = (0., 0_f64);
    let (mut loss, mut price) = (0., 0.);
    let mut symmetry = 0_f64;
    for j in 1..2 * n {
        let t = j as f64 * h;
        let (d, rate) = delays[j];
        // Push forward a conserved slice of fluence. Its correction at fixed
        // arrival time is -(f d)'. The pressure of this pass has opposite sign.
        // Integrate over T with the analytic drive. This keeps the pulse
        // edges at panel boundaries even though f' has one-sided slopes.
        if free {
            let shift = slope(t) * d + pulse(t) * rate;
            for (index, p) in profiles.iter_mut().enumerate() {
                p[2] += 0.5 * wt[j] * shift * drive(index as f64 * h - t);
            }
        }
        mean_delay += wx[j] * d;
        if free {
            delay_symmetry =
                delay_symmetry.max((delays[2 * n - j].0 - d - (W - 2. * t) / C.powi(2)).abs());
        }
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
    let (mut area, mut moment, mut floor) = (0., 0., 0.);
    let wz = weights(5 * n, h);
    for (j, w) in wz.iter().enumerate() {
        let [g, v, l] = profiles[j];
        let [rg, rv, rl] = profiles[5 * n - j];
        let (v, rv) = (v + l, rv + rl);
        let z = j as f64 * h;
        area += 2. * w * l;
        moment += 2. * w * l * z;
        let even = 2. * wave[2 * j] / C.powi(2)
            + if free {
                even_shift(z, &full_grid, half)
            } else {
                0.
            };
        floor += 0.5 * w * even * even;
        odd_error = odd_error.max((g + rg).abs());
        even_error = even_error.max((v + rv - even).abs());
        even_square += 0.5 * w * (v + rv).powi(2);
        odd_square += 0.5 * w * (v - rv).powi(2);
    }
    let (mut ideal, mut cross, mut square, mut p0, mut pg) = (0., 0., 0., 0., 0.);
    for ([a, b, l], w) in profiles.into_iter().zip(wz) {
        let b = b + l;
        p0 += 2. * w * a;
        pg += 2. * w * b;
        ideal += 2. * w * a * a;
        cross += 4. * w * a * b;
        square += 2. * w * b * b;
    }
    let at = |m: f64| ideal + cross / m + square / (m * m);
    (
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
        ],
        [
            mean_delay,
            delays[2 * n].0 - delays[0].0,
            delay_symmetry,
            area,
            moment + 2. * mean_delay / C,
            floor,
        ],
    )
}

fn main() {
    let (mut free, mut fine) = (false, false);
    for flag in std::env::args().skip(1) {
        match flag.as_str() {
            "--free" => free = true,
            "--fine" => fine = true,
            _ => panic!("usage: coil_projection [--free] [--fine]"),
        }
    }
    let steps: &[usize] = if fine {
        &[8, 16, 32, 64, 128, 256]
    } else {
        &[8, 16, 32, 64]
    };
    print!("n,ideal,cross,square,m1,m4,m16,loss,steering,p0,pg,symmetry,g_odd_error,v_even_error,even_square,odd_square");
    if free {
        print!(",mean_delay,delay_span,delay_symmetry,shift_area,shift_moment_error,floor");
    }
    println!();
    // Drum's closed integral for the loss in one isolated half-turn.
    let first = (80_210. + 362_430. / PI.powi(2) + 606. * PI.powi(2)) / 1_966_080.;
    let mut previous: Option<[f64; 15]> = None;
    for &n in steps {
        let (result, extra) = project(n, free);
        let [ideal, cross, square, _, _, _, loss, price, p0, pg, symmetry, odd_error, even_error, even_square, odd_square] =
            result;
        // Quadrature checks on these nested grids. The n^-4 tolerances are
        // empirical. The limits follow from the pulse and momentum balances.
        let tol = 0.03 / (n as f64).powi(4);
        assert!((loss - first).abs() < tol);
        assert!((price - 2. / C.powi(2)).abs() < tol && symmetry < tol);
        assert!(p0.abs() < 1e-13 && (pg - 4. / C.powi(3)).abs() < tol);
        // Only the odd component can interfere with G. With a moving
        // span, compute the new even profile by a separate convolution.
        assert!(odd_error < 1e-13 && even_error < tol);
        let floor = if free {
            let [mean, span, asymmetry, area, moment_error, bound] = extra;
            assert!(mean > 0. && (span - W / C.powi(2)).abs() < tol);
            assert!(asymmetry < tol && area.abs() < tol && moment_error.abs() < tol);
            bound
        } else {
            4. * first / C.powi(4)
        };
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
        if free {
            for value in extra {
                print!(",{value:.16e}");
            }
        }
        println!();
    }
}
