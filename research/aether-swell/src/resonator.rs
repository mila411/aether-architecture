//! Two initially superposed preparations on one guide. All modes
//! evolve by decay. The contact has a two-component velocity h with
//! h' = 2 f - 4 h, through wave u = f - 2 h and side wave 2 h.
//! The polynomials below solve that equation with h(0) = 0.

use crate::{crossing::power, source::valid_age, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Port {
    Input,
    Through,
    Side,
}
#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub input: [f64; 2],
    pub through: [f64; 2],
    pub side: [f64; 2],
}
#[derive(Debug, Clone, Copy)]
pub struct Dose {
    pub input: f64,
    pub through: f64,
    pub side: f64,
    pub held: f64,
}

/// Polynomial coefficients in exp(-age), multiplied by three.
/// The first six powers and the last two belong to the same line.
const A: [i32; 8] = [0, 0, 0, 0, 0, 0, 36, -33];
const B: [i32; 8] = [0, 3, -6, 3, 0, 0, 0, 0];
const OUT_A: [i32; 8] = [0, 0, 0, 0, -28, 0, 108, -77];
const OUT_B: [i32; 8] = [0, -1, 6, -9, 4, 0, 0, 0];

type Spectrum = [[f64; 2]; 8];
fn sample(coeff: &Spectrum, t: f64) -> [f64; 2] {
    let x = (-t).exp();
    coeff
        .iter()
        .rev()
        .fold([0.; 2], |[l, r], [a, b]| [l * x + a, r * x + b])
}
fn dose(coeff: &Spectrum, t: Option<f64>) -> f64 {
    let mut result = 0.;
    for (i, [a, b]) in coeff.iter().enumerate().skip(1) {
        for (j, [c, d]) in coeff.iter().enumerate().skip(1) {
            let k = (i + j) as f64;
            result += (a * c + b * d) * t.map_or(1., |t| -(-t * k).exp_m1()) / k;
        }
    }
    result
}

#[derive(Debug, Clone, Copy)]
pub struct Contact {
    input: Spectrum,
    through: Spectrum,
    side: Spectrum,
}
impl Contact {
    /// First preparation along axis zero, next one polarized [re,im].
    pub fn new(first: f64, re: f64, im: f64) -> Result<Self> {
        if [first, re, im]
            .iter()
            .any(|x| !x.is_finite() || x.abs() > 8.)
        {
            return Err("invalid amplitudes");
        }
        let line = |a: [i32; 8], b: [i32; 8]| -> Spectrum {
            std::array::from_fn(|i| {
                let term = f64::from(b[i]) / 3.;
                [first * f64::from(a[i]) / 3. + re * term, im * term]
            })
        };
        let input = line(A, B);
        let through = line(OUT_A, OUT_B);
        let side = std::array::from_fn(|i| std::array::from_fn(|j| input[i][j] - through[i][j]));
        Ok(Self {
            input,
            through,
            side,
        })
    }

    pub fn at(self, t: f64) -> Result<Field> {
        valid_age(t)?;
        Ok(Field {
            input: sample(&self.input, t),
            through: sample(&self.through, t),
            side: sample(&self.side, t),
        })
    }

    pub fn budget(self, t: Option<f64>) -> Result<Dose> {
        let held = match t {
            Some(t) => power(self.at(t)?.side) * 0.25,
            None => 0.,
        };
        Ok(Dose {
            input: dose(&self.input, t),
            through: dose(&self.through, t),
            side: dose(&self.side, t),
            held,
        })
    }

    /// The same contact with the useful port closed has h'=2 f - 2 h.
    /// Its entire incident dose eventually leaves by the through port.
    pub fn closed_through(self, t: f64) -> Result<[f64; 2]> {
        valid_age(t)?;
        let mut out = sample(&self.input, t);
        for (i, c) in self.input.iter().enumerate().skip(1) {
            let e = (-2. * t).exp();
            let k = i as f64 - 2.;
            let response = if i == 2 {
                t * e
            } else {
                (e - (-(i as f64) * t).exp()) / k
            };
            for (y, z) in out.iter_mut().zip(c) {
                *y -= 4. * z * response
            }
        }
        Ok(out)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Extremum {
    pub age: f64,
    pub maximum: bool,
    pub power: f64,
}

fn choose(n: usize, k: usize) -> i128 {
    (0..k).fold(1, |a, i| a * (n - i) as i128 / (i + 1) as i128)
}

// Descartes' rule after x=(lo+hi*z)/(2+2*z), z>0. This is
// an upper bound, never used as the observed number of roots.
fn bound(d: &[i128; 14], lo: i128, hi: i128) -> usize {
    let mut coeff = [0i128; 14];
    for (i, a) in d.iter().enumerate() {
        for j in 0..=i {
            let term = a
                * choose(i, j)
                * lo.pow((i - j) as u32)
                * hi.pow(j as u32)
                * 2i128.pow((13 - i) as u32);
            for k in 0..=13 - i {
                coeff[j + k] += term * choose(13 - i, k);
            }
        }
    }
    let signs: Vec<_> = coeff
        .into_iter()
        .filter(|x| *x != 0)
        .map(i128::signum)
        .collect();
    signs.windows(2).filter(|s| s[0] != s[1]).count()
}

/// Laboratory only. Isolate every stationary point of the power for
/// the family first=1 and re=im=n/12. Fail if the sign brackets cannot
/// certify completeness. No age or extremum is fed back into the model.
pub fn extrema(n: i32, port: Port) -> Result<Vec<Extremum>> {
    if !(1..=48).contains(&n) || port == Port::Side {
        return Err("use 1..48 and a main port");
    }
    let (a, b) = if port == Port::Input {
        (A, B)
    } else {
        (OUT_A, OUT_B)
    };
    let c: [(i128, i128); 8] = std::array::from_fn(|i| {
        let v = i128::from(n * b[i]);
        (12 * i128::from(a[i]) + v, v)
    });
    // d/dx of 36^2 times the power. All signs are tested at exact
    // dyadic points first. f64 is used only to print root locations.
    let mut d = [0i128; 14];
    for (i, (u, v)) in c.iter().enumerate().skip(1) {
        for (j, (w, z)) in c.iter().enumerate().skip(1) {
            d[i + j - 1] += (i + j) as i128 * (u * w + v * z);
        }
    }
    let sign = |p: i128| {
        d.iter()
            .enumerate()
            .map(|(i, a)| a * p.pow(i as u32) * 64i128.pow((13 - i) as u32))
            .sum::<i128>()
            .signum()
    };
    if sign(32) == 0 {
        return Err("root on partition");
    }
    let upper = bound(&d, 0, 1) + bound(&d, 1, 2);
    let scale = f64::from(n) / 12.;
    let line = Contact::new(1., scale, scale)?;
    let mut out = Vec::new();
    for j in 1..64 {
        let left = sign(j);
        let right = sign(j + 1);
        if left * right >= 0 {
            continue;
        }
        let (mut l, mut r) = (j as f64 / 64., (j + 1) as f64 / 64.);
        for _ in 0..50 {
            let x = (l + r) * 0.5;
            let y = d.iter().rev().fold(0., |y, a| y * x + *a as f64);
            if y * left as f64 > 0. {
                l = x
            } else {
                r = x
            }
        }
        let age = -((l + r) * 0.5).ln();
        let f = line.at(age)?;
        let power = power(if port == Port::Input {
            f.input
        } else {
            f.through
        });
        out.push(Extremum {
            age,
            maximum: left > 0,
            power,
        });
    }
    if out.len() != upper {
        return Err("uncertified stationary points");
    }
    out.reverse();
    Ok(out)
}
