#![forbid(unsafe_code)]
//! Free skin, opposite incidence at the antipodes one half-circuit apart.
//! Direct continuum quadrature of the second-order pressure. No time evolution.
//! The baseline uses equal incident energies E. At each site the second pulse sees both complete
//! first waves plus its own opposite partial response. The linear velocities
//! at the two sites in local time therefore sum to the full waveform A.
//! The pressure defect Q at order E² contains k(a) times
//!     μ(a) A(T+a)/c - ∫₀ᵃ k(u) A(T+u) du
//! for each local entrance T. Its half projection C on either characteristic
//! gives residual momentum 2E² ∫C and energy 2E⁴ ∫C² to leading order.
//! With --copies add the pressure corrections for three preparations at
//! the first outgoing energy, using the retarded motion on the first pass.

use std::f64::consts::PI;

const C: f64 = 8.;
const W: f64 = 0.5;
const TAU: f64 = 0.25;
const D: f64 = 2. * W + TAU;

#[derive(Clone, Copy)]
enum Law {
    Cosine,
    Linear,
}

impl Law {
    // Axial projection and unit pressure k = -mu'/c at material age a.
    fn at(self, a: f64) -> (f64, f64) {
        match self {
            Self::Cosine => ((PI * a / TAU).cos(), PI * (PI * a / TAU).sin() / (TAU * C)),
            Self::Linear => (1. - 2. * a / TAU, 2. / (TAU * C)),
        }
    }
}

fn weights(n: usize, h: f64) -> Vec<f64> {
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
            h * w / 3.
        })
        .collect()
}

// Unit fluence f over [0,W]. Space and time have the same shape.
fn f(x: f64) -> f64 {
    (1. - (2. * PI * x / W).cos()) / W
}

// The integral of f(x) f(t-x) over their common support.
fn pair(t: f64) -> f64 {
    let s = t.min(2. * W - t);
    if s <= 0. {
        return 0.;
    }
    let z = 2. * PI * s / W;
    (s + 0.5 * s * z.cos() - 0.75 * W / PI * z.sin()) / (W * W)
}

// Weak fractional loss of the field entering at X=i*h, T=j*h. The
// half-step mesh puts every cusp at Y=X on a Simpson panel boundary.
// First convolve the temporal intensity with k, then correlate with k
// at each lag, then delay the result by |X-Y|. No simulation input.
fn cell_loss(law: Law, n: usize) -> Vec<Vec<f64>> {
    let step = TAU / (2 * n) as f64;
    let kernel: Vec<_> = weights(2 * n, step)
        .into_iter()
        .enumerate()
        .map(|(a, w)| w * law.at(a as f64 * step).1)
        .collect();
    let light: Vec<_> = (0..=4 * n).map(|j| f(j as f64 * step)).collect();
    // The offset 4n includes negative lags down to -W.
    let drive: Vec<f64> = (0..=10 * n)
        .map(|j| {
            if j < 4 * n {
                return 0.;
            }
            kernel
                .iter()
                .enumerate()
                .filter_map(|(a, w)| light.get((j - 4 * n).checked_sub(a)?).map(|x| w * x))
                .sum()
        })
        .collect();
    let reception: Vec<f64> = (0..=8 * n)
        .map(|u| kernel.iter().zip(&drive[u..]).map(|(w, v)| w * v).sum())
        .collect();
    let spatial: Vec<_> = weights(4 * n, step)
        .into_iter()
        .zip(light)
        .map(|(w, x)| 0.5 * w * x)
        .collect();
    let mut loss = vec![vec![0.; 2 * n + 1]; 2 * n + 1];
    for i in 1..=n {
        for j in 1..2 * n {
            let t = 4 * n + 2 * j;
            let v = spatial
                .iter()
                .enumerate()
                .map(|(y, w)| w * reception[t - (2 * i).abs_diff(y)])
                .sum();
            loss[i][j] = v;
            loss[2 * n - i][j] = v;
        }
    }
    loss
}

struct Projection {
    base: [f64; 5],
    matched: [f64; 7],
}

fn integrate(law: Law, n: usize, extra: bool) -> Projection {
    let h = TAU / n as f64;
    let pulse: Vec<_> = (0..=2 * n).map(|i| f(i as f64 * h)).collect();
    let shape: Vec<_> = (0..=2 * n).map(|i| law.at(i as f64 * h * 0.5)).collect();
    // b = f * f * k, the acoustic projection of one unit pressure.
    // Store half steps to integrate histories ending at odd grid knots.
    let wa = weights(2 * n, h * 0.5);
    let b: Vec<f64> = (0..=10 * n)
        .map(|j| {
            wa.iter()
                .enumerate()
                .map(|(a, w)| w * shape[a].1 * pair((j as f64 - a as f64) * h * 0.5))
                .sum()
        })
        .collect();
    let wx = weights(2 * n, h);
    let wk = weights(n, h);
    let mut defect = vec![0.; 5 * n + 1];
    let loss = extra.then(|| cell_loss(law, n));
    let mut mass = 0.;
    let mut delta = vec![[0.; 2]; defect.len()];
    for i in 1..2 * n {
        for j in 1..2 * n {
            // X=i*h, T=j*h are shifted position and entrance time. The
            // two first-order world velocities sum to the complete wave A.
            let left = 2 * (i + j);
            let right = 2 * (2 * n - i + j);
            let ak = |l: usize| 0.5 * (b[left + l] + b[right + l]) * shape[l].1;
            let scale = 0.5 * wx[i] * pulse[i] * pulse[j];
            if let Some(r) = &loss {
                mass += 2. * scale * wx[j] * r[i][j];
            }
            let mut past = 0.;
            for (a, &w) in wk.iter().enumerate() {
                let l = a * 2;
                if a > 0 {
                    past += h * (ak(l - 2) + 4. * ak(l - 1) + ak(l)) / 6.;
                }
                // At fixed z=T+a+W-X integrate dX da, with no extra
                // weight for T. The terms are recoil and the energy already
                // spent by this part of the incident field, respectively.
                let q = shape[l].0 * ak(l) / C - shape[l].1 * past;
                let z = 2 * n - i + j + a;
                defect[z] += scale * w * q;
                if let Some(r) = &loss {
                    let incoming = scale * w * shape[l].1;
                    delta[z][0] += incoming * r[i][j];
                    delta[z][1] += incoming * r[i][2 * n - j];
                }
            }
        }
    }
    let mut single = 0.;
    let mut momentum = 0.;
    let mut quartic = 0.;
    let mut l1 = 0.;
    for (j, w) in weights(5 * n, h).into_iter().enumerate() {
        single += 0.5 * w * b[2 * j].powi(2);
        momentum += 2. * w * defect[j];
        quartic += 2. * w * defect[j].powi(2);
        l1 += 2. * w * defect[j].abs();
    }
    let mut matched = [0.; 7];
    if extra {
        let mut energies = [0.; 3];
        let mut momenta = [0.; 3];
        let mut cross = 0.;
        let mut reversal = 0_f64;
        for (j, w) in weights(5 * n, h).into_iter().enumerate() {
            let [copy, back] = delta[j];
            reversal = reversal.max((back - delta[5 * n - j][0]).abs());
            cross += 4. * w * defect[j] * (back - copy);
            for (a, correction) in [single * b[2 * j] / 2., copy, back].into_iter().enumerate() {
                let c = defect[j] + correction;
                momenta[a] += 2. * w * c;
                energies[a] += 2. * w * c * c;
            }
        }
        let max_p = momenta.into_iter().map(f64::abs).fold(0., f64::max);
        let [scaled, copy, back] = energies;
        matched = [mass, max_p, reversal, scaled, copy, back, cross];
    }
    Projection {
        base: [
            single,
            momentum,
            quartic,
            (2. * single / C).powi(2) / (2. * D),
            l1 * l1 / (2. * D),
        ],
        matched,
    }
}

fn main() {
    let extra = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--copies" => true,
        _ => panic!("usage: drum_quartic [--copies]"),
    };
    if extra {
        println!("bend,n,loss,max_p,reversal,scaled,profile,backward,cross");
    } else {
        println!("profile,n,single,momentum,quartic,bound,l1_bound");
    }
    for (name, law) in [("cosine", Law::Cosine), ("linear", Law::Linear)] {
        let mut prior: Option<[f64; 5]> = None;
        for n in [8, 16, 32, 64, 128, 256] {
            let Projection {
                base: values,
                matched,
            } = integrate(law, n, extra);
            let [single, momentum, quartic, bound, l1_bound] = values;
            let r = n as f64;
            assert!((momentum + 2. * single / C).abs() < 0.008 / r.powi(4));
            assert!(0. < bound && bound < l1_bound && l1_bound < quartic);
            if let Some(old) = prior {
                // The absolute value has a corner at a sign change of C.
                assert!((quartic - old[2]).abs() < 0.02 / r.powi(4));
                assert!((l1_bound - old[4]).abs() < 2e-5 / r.powi(2));
            }
            if extra {
                let [mass, max_p, reversal, scaled, copy, back, cross] = matched;
                assert!((mass - single).abs() < 0.021 / r.powi(4));
                assert!(max_p < 0.007 / r.powi(4));
                assert!(reversal < 2e-14);
                assert!(copy > 0. && copy < scaled && scaled < back && back < quartic);
                assert!((back - copy - cross).abs() < 1e-15);
            }
            prior = Some(values);
            print!("{name},{n}");
            for value in if extra { &matched[..] } else { &values[..] } {
                print!(",{value:.16e}");
            }
            println!();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn causal_loss_resolves_the_order_of_a_relaunch() {
        for law in [Law::Linear, Law::Cosine] {
            let grid = cell_loss(law, 16);
            // At the centre a later element of the pulse samples motion
            // that a wave from the edge has had time to reach.
            assert!(grid[16][24] > grid[16][8]);
            let a = integrate(law, 16, true);
            let b = integrate(law, 32, true);
            let [mass, p, reverse, scaled, copy, back, cross] = b.matched;
            assert_eq!(b.base, integrate(law, 32, false).base);
            assert!(p < a.matched[1] / 12. && reverse < 1e-13);
            assert!((mass - b.base[0]).abs() < 2e-8);
            assert!(copy > 0. && copy < scaled && scaled < back);
            assert!((back - copy - cross).abs() < 1e-15);
        }
    }
}
