#![forbid(unsafe_code)]
//! A finite sum that bounds infinitely many observation dates.
mod common;
use aether_murmur::{
    lab::{dot, scale},
    Chamber, Material, State, A, B, C, N, TIP,
};
use common::Run;
use std::{f64::consts::PI, fmt::Write};

struct Band {
    hop: usize,
    taper: Vec<f64>,
    cos: Vec<f64>,
}
impl Band {
    fn new(len: usize, hop: usize) -> Self {
        let mut v: Vec<_> = (0..len)
            .map(|j| (PI * (j + 1) as f64 / (len + 1) as f64).sin())
            .collect();
        scale(&mut v, 0.5);
        let taper = (0..len).map(|d| dot(&v[d..], &v[..len - d])).collect();
        let cos = (0..len)
            .map(|k| (2. * PI * k as f64 / len as f64).cos())
            .collect();
        Self { hop, taper, cos }
    }
    fn split(&self, w: &Chamber, x: &State) -> Vec<f64> {
        let mut y = x.clone();
        let n = self.taper.len();
        let mut corr = vec![2. * x.energy()];
        for &t in self.taper.iter().skip(1) {
            w.run(&mut y, self.hop);
            corr.push(2. * t * dot(x.values(), y.values()));
        }
        let powers: Vec<_> = (0..=n / 2)
            .map(|k| {
                let p = corr
                    .iter()
                    .enumerate()
                    .map(|(d, v)| v * self.cos[(k * d) % n])
                    .sum::<f64>()
                    / n as f64;
                assert!(p >= -1e-10);
                let copies = if k == 0 || k == n / 2 { 1. } else { 2. };
                copies * p.max(0.)
            })
            .collect();
        assert!((powers.iter().sum::<f64>() - 2. * x.energy()).abs() < 1e-9);
        powers
    }
}

fn main() {
    let run = Run::start();
    let mut out = String::from("rate,swap,len,corner,norm,bound,pad,ceiling\n");
    let mut graph = String::from("rate,swap,len,corner,bin,load,remainder\n");
    for rate in [32, 64, 128] {
        for swap in [false, true] {
            if run.small && (rate != 32 || swap) {
                continue;
            }
            let w = Chamber::new(Material::default(), rate, swap).unwrap();
            let mut z = w.pair(1, 1);
            w.run(&mut z, 32 * rate);
            w.rest(&mut z);
            let mut rest = z.values().to_vec();
            rest[w.bank(A)].fill(0.);
            rest[w.bank(C)].fill(0.);
            let rest = w.state(rest).unwrap();
            let norm = (2. * rest.energy()).sqrt();
            let pad = norm * w.tip_angles()[0];
            for len in [64, 256, 1024, 2048] {
                if run.small && len > 1024 {
                    continue;
                }
                let band = Band::new(len, rate / 4);
                let response = band.split(&w, &w.unit(TIP));
                for corner in 0..8 {
                    let mut u = rest.clone();
                    for j in 1..B {
                        if (corner >> (j - 1)) & 1 == 1 {
                            w.flip(&mut u, (1 << j) | (1 << (N - 1 - j)));
                        }
                    }
                    let v = band.split(&w, &u);
                    let bound = response
                        .iter()
                        .zip(&v)
                        .map(|(a, b)| (a * b).sqrt())
                        .sum::<f64>();
                    writeln!(
                        out,
                        "{rate},{swap},{len},{corner},{norm:.12},{bound:.12},{pad:.12},{:.12}",
                        bound + pad
                    )
                    .unwrap();
                    if rate == 32 && !swap && len == 256 {
                        for (k, (a, b)) in response.iter().zip(&v).enumerate() {
                            writeln!(graph, "{rate},{swap},{len},{corner},{k},{a:.12e},{b:.12e}")
                                .unwrap();
                        }
                    }
                }
            }
        }
    }
    run.write("ceiling", out);
    run.write("spectrum", graph);
}
