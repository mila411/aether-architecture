#![forbid(unsafe_code)]
//! Independent finite-grid characteristic calculation. No calls to the
//! reflector, the continuum integral or the recorder. The three factors
//! are a column of incident power, one temporal profile and a whole turn.
use std::f64::consts::PI;

fn convolve(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut c = vec![0.; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            c[i + j] += x * y;
        }
    }
    c
}

fn impulse(n: usize, linear: bool) -> Vec<f64> {
    let m = n / 4;
    let d = PI / m as f64;
    let f: Vec<_> = (0..2 * m)
        .map(|j| {
            let a = d * (j as f64 + 0.5);
            (1. - a.cos()) / (2 * m) as f64
        })
        .collect();
    let k: Vec<_> = (0..m)
        .map(|j| {
            if linear {
                2. / (8 * m) as f64
            } else {
                2. * (d * (j as f64 + 0.5)).sin() * (0.5 * d).sin() / 8.
            }
        })
        .collect();
    convolve(&convolve(&f, &k), &f)
}

fn main() {
    println!("n,bend,offset,points,weight,coefficient");
    for n in [16, 32, 64, 128, 256, 512] {
        for linear in [false, true] {
            let q = impulse(n, linear);
            assert_eq!(q.len(), 5 * n / 4 - 2);
            let weight = q.iter().sum::<f64>();
            assert!((weight - 0.25).abs() < 1e-14);
            let bend = if linear { "linear" } else { "cosine" };
            for k in 0..=10 {
                let skip = k * n / 8;
                let offset = k as f64 / 8.;
                let points = q.len().saturating_sub(skip);
                let r = q
                    .iter()
                    .zip(q.iter().skip(skip))
                    .map(|(x, y)| x * y)
                    .sum::<f64>()
                    * (n as f64 / 2.);
                assert_eq!(points == 0, r == 0.);
                println!("{n},{bend},{offset:.16e},{points},{weight:.16e},{r:.16e}");
            }
        }
    }
}
