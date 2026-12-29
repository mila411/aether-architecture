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

#[derive(Clone)]
struct Waves {
    r: Vec<Wide>,
    l: Vec<Wide>,
    e: Wide,
    p: Wide,
}

struct Stage {
    outgoing: Vec<Vec<Wide>>,
    input: Wide,
    output: Wide,
    de: f64,
    dp: f64,
}

impl Waves {
    // At the second spot, both x-t and x+t mod L agree with the first
    // at the same local time. Only the two compact profiles are needed.
    fn pass(&mut self, g: Grid, angle: &[Face], values: &[Vec<Wide>], s: Wide) -> Check<Stage> {
        let h = Wide(g.h(), 0.);
        let (w, m) = (values.len(), angle.len());
        let mut depth = vec![vec![ZERO; m]; w];
        let mut outgoing = vec![vec![ZERO; w]; w];
        let mut input = ZERO;
        let mut output = ZERO;
        for j in 0..w + m - 1 {
            for (i, col) in depth.iter_mut().enumerate() {
                if let Some(plane) = values.get(j) {
                    col[0] = plane[i];
                    input = input + col[0] * h;
                }
                let (a, b) = (i + w + m - 2 - j, i + j);
                let (k, emitted) = bend(s * (self.r[a] + self.l[b]), col, angle)?;
                output = output + emitted * h;
                if j + 1 >= m {
                    outgoing[j + 1 - m][i] = emitted;
                } else {
                    assert_eq!(emitted.0, 0.)
                }
                self.r[a] = self.r[a] + s * k * HALF;
                self.l[b] = self.l[b] + s * k * HALF;
            }
        }
        assert!(depth.iter().flatten().all(|x| x.0 == 0. && x.1 == 0.));
        let e = self
            .r
            .iter()
            .chain(&self.l)
            .fold(ZERO, |q, &x| q + x * x * h);
        let p = self.r.iter().chain(&self.l).fold(ZERO, |q, &x| q + x * h);
        let de = (e - self.e + output - input).0.abs();
        let dp = (p - self.p - s * (output + input) / C).0.abs();
        self.e = e;
        self.p = p;
        assert!(de < 1e-25 && dp < 1e-25);
        Ok(Stage {
            outgoing,
            input,
            output,
            de,
            dp,
        })
    }
}
fn run(
    n: usize,
    kind: &str,
    linear: bool,
    dose: f64,
    base: &mut csv::Table,
    replay: &mut csv::Table,
) -> Check {
    let g = Grid::new(n)?;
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
    for (j, row) in values.iter_mut().enumerate() {
        for (i, a) in row.iter_mut().enumerate() {
            let u = light.value(g, coord(i) - 0.25, coord(j)) * g.h().sqrt();
            *a = Wide(u * u, 0.);
        }
    }

    let span = 2 * w + m - 2;
    let mut seed = Waves {
        r: vec![ZERO; span],
        l: vec![ZERO; span],
        e: ZERO,
        p: ZERO,
    };
    let first = seed.pass(g, &angle, &values, Wide(1., 0.))?;
    assert!(seed.e.0 > 0.);
    let factor = first.output / first.input;
    // All continuations start from the very same first wave. Preparation
    // is external, including any reversal in the order of the planes.
    for label in ["equal", "scaled", "profile", "backward"] {
        let mut state = seed.clone();
        let mut next = if matches!(label, "profile" | "backward") {
            first.outgoing.clone()
        } else {
            values.clone()
        };
        if label == "scaled" {
            for a in next.iter_mut().flatten() {
                *a = *a * factor;
            }
        }
        if label == "backward" {
            next.reverse();
        }
        let second = state.pass(g, &angle, &next, Wide(-1., 0.))?;
        let (k, p) = (state.e, state.p);
        let (de, dp) = (first.de.max(second.de), first.dp.max(second.dp));
        assert!(k.0 > 0.);
        if label == "equal" {
            assert!(p.0 < 0.);
            row!(
                base,
                n,
                kind,
                dose,
                first.input.0,
                seed.e.0,
                k.0,
                p.0,
                k.0 / dose.powi(4),
                de,
                dp
            );
        } else {
            let miss = (first.output - second.input).0;
            let edge = state.r[span - 1].0;
            let price = |e: Wide| e + (e * e) / Wide(512., 0.);
            let charge = (price(first.input) + price(second.input)).0;
            let net = (second.input - first.input) / C;
            assert!(miss.abs() < 1e-25);
            if label == "scaled" {
                assert!(edge > 0.)
            }
            row!(
                replay,
                label,
                n,
                kind,
                dose,
                first.input.0,
                first.output.0,
                second.input.0,
                second.output.0,
                charge,
                net.0,
                miss,
                k.0,
                p.0,
                edge,
                k.0 / dose.powi(4),
                de,
                dp
            );
        }
    }
    Ok(())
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

        let mut replay = csv::table(
            dir,
            if name == "wide" { "relaunch" } else { "shapes" },
            "case,n,bend,dose,a,left,b,right,price,recoil,mismatch,k,p,edge,quartic,de,dp",
        )?;
        for &n in grid {
            for (kind, linear) in [("cosine", false), ("linear", true)] {
                for dose in [0.25, 1. / 1024., 1. / 16384.] {
                    run(n, kind, linear, dose, &mut out, &mut replay)?;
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
