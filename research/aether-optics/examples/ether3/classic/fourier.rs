//! Unnormalised forward FFT. Negative exponent is the forward transform.
//! The same butterfly operates on all three Cartesian components.
use super::{add, mul, sub, TAU, V};

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Field {
    pub re: V,
    pub im: V,
}

impl Field {
    pub fn scaled_add(self, b: Self, f: f64) -> Self {
        Self {
            re: add(self.re, mul(b.re, f)),
            im: add(self.im, mul(b.im, f)),
        }
    }
}

pub(super) struct Transform {
    n: usize,
    swaps: Vec<(usize, usize)>,
    roots: Vec<[f64; 2]>,
    line: Vec<Field>,
}

impl Transform {
    pub fn new(n: usize) -> Self {
        assert!(n.is_power_of_two() && n > 1);
        let swaps = (0..n)
            .filter_map(|i| {
                let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
                (i < j).then_some((i, j))
            })
            .collect();
        let roots = (0..n / 2)
            .map(|i| {
                let (s, c) = (TAU * i as f64 / n as f64).sin_cos();
                [c, s]
            })
            .collect();
        Self {
            n,
            swaps,
            roots,
            line: vec![Field::default(); n],
        }
    }

    fn line(&mut self, a: &mut [Field], start: usize, step: usize, inverse: bool) {
        let n = self.n;
        let w = &mut self.line;
        for (i, v) in w.iter_mut().enumerate() {
            *v = a[start + i * step];
        }
        for &(i, j) in &self.swaps {
            w.swap(i, j);
        }
        let mut len = 2;
        let sign = if inverse { 1. } else { -1. };
        while len <= n {
            for block in w.chunks_exact_mut(len) {
                let (lo, hi) = block.split_at_mut(len / 2);
                for (k, (p, q)) in lo.iter_mut().zip(hi).enumerate() {
                    let [c, s] = self.roots[k * (n / len)];
                    let re = sub(mul(q.re, c), mul(q.im, s * sign));
                    let im = add(mul(q.re, s * sign), mul(q.im, c));
                    q.re = sub(p.re, re);
                    q.im = sub(p.im, im);
                    p.re = add(p.re, re);
                    p.im = add(p.im, im);
                }
            }
            len *= 2;
        }
        let scale = if inverse { 1. / n as f64 } else { 1. };
        for (i, v) in w.iter().enumerate() {
            a[start + i * step] = Field {
                re: mul(v.re, scale),
                im: mul(v.im, scale),
            };
        }
    }

    pub fn apply(&mut self, a: &mut [Field], inverse: bool) {
        let n = self.n;
        for i in 0..n * n {
            self.line(a, i * n, 1, inverse);
        }
        for k in 0..n {
            for i in 0..n {
                self.line(a, k * n * n + i, n, inverse);
            }
        }
        for i in 0..n * n {
            self.line(a, i, n * n, inverse);
        }
    }
}

#[test]
fn transforms_have_the_expected_phase_and_normalization() {
    let n = 8;
    let mut f = Transform::new(n);
    let mut cube = vec![Field::default(); n * n * n];
    for (i, s) in cube.iter_mut().enumerate() {
        let theta = TAU * ((i % n) + 2 * (i / n % n) + 3 * (i / n / n)) as f64 / n as f64;
        s.re = [theta.sin(), 0., theta.cos()];
        s.im = [0., theta.sin(), 0.];
    }
    let input = cube.clone();
    f.apply(&mut cube, false);
    let pos = cube[1 + 2 * n + 3 * n * n];
    assert!((pos.im[0] + 256.).abs() < 1e-10);
    assert!((pos.re[1] - 256.).abs() < 1e-10);
    assert!((pos.re[2] - 256.).abs() < 1e-10);
    f.apply(&mut cube, true);
    for (x, y) in cube.iter().zip(input) {
        for i in 0..3 {
            assert!((x.re[i] - y.re[i]).abs() < 1e-13);
            assert!((x.im[i] - y.im[i]).abs() < 1e-13);
        }
    }
}
