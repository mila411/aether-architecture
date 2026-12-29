#![forbid(unsafe_code)]
//! A precision cross-check on the aligned opposed exposures. Freeze the
//! binary64 energy cells and direction cosines. Carry a second word through
//! each operation and unfold the compact acoustic support at the antipode.
#[macro_use]
#[path = "support/csv.rs"]
mod csv;
use aether_drum::field::{Grid, Spot};
use csv::Check;
use std::{
    env,
    f64::consts::PI,
    fs,
    ops::{Add, Div, Mul, Sub},
    path::Path,
};

#[derive(Default, Clone, Copy, Debug)]
struct Wide(f64, f64);
const C: Wide = Wide(8., 0.);
const HALF: Wide = Wide(0.5, 0.);
const ZERO: Wide = Wide(0., 0.);

fn two_sum(a: f64, b: f64) -> Wide {
    let x = a + b;
    let hi = x - a;
    Wide(x, (a - (x - hi)) + (b - hi))
}
impl Add for Wide {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        let s = two_sum(self.0, b.0);
        let t = two_sum(self.1, b.1);
        let u = two_sum(s.0, s.1 + t.0);
        two_sum(u.0, u.1 + t.1)
    }
}
impl Sub for Wide {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + Wide(-b.0, -b.1)
    }
}
impl Mul for Wide {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let x = self.0 * b.0;
        let e = self.0.mul_add(b.0, -x);
        let w = self.0 * b.1 + self.1 * b.0;
        two_sum(x, e + (w + self.1 * b.1))
    }
}
impl Div for Wide {
    type Output = Self;
    fn div(self, b: Self) -> Self {
        let a = Wide(self.0 / b.0, 0.);
        let r = self - b * a;
        let d = Wide(r.0 / b.0, 0.);
        let tail = r - b * d;
        a + (d + Wide(tail.0 / b.0, 0.))
    }
}

#[derive(Clone, Copy)]
struct Face {
    mu: Wide,
    next: Wide,
}
fn bend(v: Wide, col: &mut [Wide], angles: &[Face]) -> Check<(Wide, Wide)> {
    // Prescribed entrance velocity and a whole simultaneous contact.
    // Stop only after the impulse stabilises in the second word.
    let mut j = ZERO;
    for _ in 0..28 {
        let speed = v + j * HALF;
        let mut total = ZERO;
        for (&e, law) in col.iter().zip(angles) {
            total = total + e * (law.mu - law.next) / (C - law.next * speed);
        }
        if (total - j).0.abs() <= 1e-29 * total.0.abs() {
            let mut carry = ZERO;
            for (e, law) in col.iter_mut().zip(angles) {
                let x = *e * (C - law.mu * speed) / (C - law.next * speed);
                *e = carry;
                carry = x;
            }
            return Ok((total, carry));
        }
        j = total;
    }
    Err("wide iteration did not settle".into())
}

fn run(n: usize, linear: bool, dose: f64) -> Check<[f64; 7]> {
    let g = Grid::new(n)?;
    let h = Wide(g.h(), 0.);
    let (m, w) = (n / 4, n / 2);
    let mu = |k: usize| {
        let a = k as f64 / m as f64;
        Wide(if linear { 1. - 2. * a } else { (PI * a).cos() }, 0.)
    };
    let angle: Vec<_> = (0..m)
        .map(|k| Face {
            mu: mu(k),
            next: mu(k + 1),
        })
        .collect();
    let light = Spot::new(0., 0., dose.sqrt());
    let coord = |i: usize| (i as f64 + 0.5) * g.h();
    let mut values = vec![vec![ZERO; w]; w];
    let mut incoming = ZERO;
    for (j, row) in values.iter_mut().enumerate() {
        for (i, a) in row.iter_mut().enumerate() {
            let u = light.value(g, coord(i) - 0.25, coord(j)) * g.h().sqrt();
            *a = Wide(u * u, 0.);
            incoming = incoming + *a * h;
        }
    }
    // At the second spot, both x-t and x+t mod L agree with the first
    // at the same local time. Only the two compact profiles are needed.
    let span = 2 * w + m - 2;
    let (mut r, mut l) = (vec![ZERO; span], vec![ZERO; span]);
    let (mut e, mut p, mut de, mut dp) = (ZERO, ZERO, 0_f64, 0_f64);
    let mut first = ZERO;
    for s in [Wide(1., 0.), Wide(-1., 0.)] {
        let mut depth = vec![vec![ZERO; m]; w];
        let mut out = ZERO;
        for j in 0..w + m - 1 {
            for (i, col) in depth.iter_mut().enumerate() {
                if let Some(plane) = values.get(j) {
                    col[0] = plane[i];
                }
                let (a, b) = (i + w + m - 2 - j, i + j);
                let (k, emitted) = bend(s * (r[a] + l[b]), col, &angle)?;
                out = out + emitted * h;
                r[a] = r[a] + s * k * HALF;
                l[b] = l[b] + s * k * HALF;
            }
        }
        assert!(depth.iter().flatten().all(|x| x.0 == 0. && x.1 == 0.));
        let skin_e = r.iter().chain(&l).fold(ZERO, |q, &x| q + x * x * h);
        let skin_p = r.iter().chain(&l).fold(ZERO, |q, &x| q + x * h);
        de = de.max((skin_e - e + out - incoming).0.abs());
        dp = dp.max((skin_p - p - s * (out + incoming) / C).0.abs());
        if s.0 > 0. {
            first = skin_e;
        }
        e = skin_e;
        p = skin_p;
    }
    assert!(first.0 > 0. && e.0 > 0. && p.0 < 0.);
    assert!(de < 1e-25 && dp < 1e-25);
    Ok([incoming.0, first.0, e.0, p.0, e.0 / dose.powi(4), de, dp])
}

fn main() -> Check {
    let args: Vec<_> = env::args().collect();
    let [_, p, mode] = &args[..] else {
        return Err("expected DIRECTORY core|extend|all".into());
    };
    if !matches!(mode.as_str(), "core" | "extend" | "all") {
        return Err("unknown suite".into());
    }
    let dir = Path::new(p);
    fs::create_dir_all(dir)?;
    for (name, grid) in [("wide", &[16, 32, 64][..]), ("precision", &[128, 256][..])] {
        if (name == "wide" && mode == "extend") || (name == "precision" && mode == "core") {
            continue;
        }
        let mut out = csv::table(dir, name, "n,bend,dose,input,loss,k,p,quartic,de,dp")?;
        for &n in grid {
            for (kind, linear) in [("cosine", false), ("linear", true)] {
                for dose in [0.25, 1. / 1024., 1. / 16384.] {
                    let [a, loss, k, p, r, de, dp] = run(n, linear, dose)?;
                    row!(out, n, kind, dose, a, loss, k, p, r, de, dp);
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn low_words_survive_cancellation() {
        let a = Wide(1., 0.);
        let x = Wide(2_f64.powi(-75), 0.);
        assert_eq!((a + x).0, a.0);
        assert_eq!(((a + x) - a).0, x.0);
        let y = Wide(2_f64.powi(-40), 0.);
        assert_eq!(((a + y) * (a - y) - a).0, -y.0 * y.0);
        let u = Wide(3., 0.);
        assert!(((a / u) * u - a).0.abs() < 1e-31);
    }
}
