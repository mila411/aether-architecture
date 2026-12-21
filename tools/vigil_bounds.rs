#![forbid(unsafe_code)]
//! Independent enclosure for the ideal real-valued Vigil law. No CSV,
//! compiled simulator, dependencies or fitted correction. Requires
//! correctly rounded binary64 +, -, *, / and sqrt and gradual underflow.
//! A center is just a binary point. Its local truncation error is enclosed
//! from scratch every time. No assertion of bit exactness for a long run.
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy)]
struct I(f64, f64);
fn pt(x: f64) -> I {
    I(x, x)
}
fn up(x: f64) -> f64 {
    assert!(x.is_finite());
    x.next_up()
}
fn dn(x: f64) -> f64 {
    assert!(x.is_finite());
    x.next_down()
}
impl Add for I {
    type Output = I;
    fn add(self, b: I) -> I {
        I(dn(self.0 + b.0), up(self.1 + b.1))
    }
}
impl Sub for I {
    type Output = I;
    fn sub(self, b: I) -> I {
        I(dn(self.0 - b.1), up(self.1 - b.0))
    }
}
impl Mul for I {
    type Output = I;
    fn mul(self, b: I) -> I {
        let a = self.0 * b.0;
        let c = self.0 * b.1;
        let d = self.1 * b.0;
        let e = self.1 * b.1;
        I(dn(a.min(c).min(d).min(e)), up(a.max(c).max(d).max(e)))
    }
}
impl I {
    fn inverse(self) -> I {
        assert!(self.0 > 0.);
        I(dn(1. / self.1), up(1. / self.0))
    }
    fn sqrt(self) -> I {
        assert!(self.1 >= 0.);
        I(dn(self.0.max(0.).sqrt()).max(0.), up(self.1.sqrt()))
    }
    fn sq(self) -> I {
        self * self
    }
    fn middle(self) -> f64 {
        let x = (self.0 + self.1) * 0.5;
        assert!(self.0 <= x && x <= self.1);
        x
    }
    fn abs_bound(self) -> f64 {
        (-self.0).max(self.1)
    }
}

type Z = [I; 4];
type Point = [f64; 8];
fn norm<const N: usize>(a: [I; N]) -> I {
    a.into_iter().fold(pt(0.), |p, x| p + x.sq()).sqrt()
}
fn turn(x: Z) -> Z {
    let h = pt(20.).inverse() + x.into_iter().fold(pt(0.), |p, t| p + t.sq()) * pt(1. / 16.);
    let inv = (pt(1.) + h.sq()).inverse();
    let c = (pt(1.) - h.sq()) * inv;
    let s = pt(2.) * h * inv;
    let [a, b, u, v] = x;
    [c * a - s * b, s * a + c * b, c * u - s * v, s * u + c * v]
}
struct Law {
    a: I,
    b: I,
    c: I,
    s: I,
    f: I,
}
impl Default for Law {
    fn default() -> Self {
        Self {
            a: pt(7. / 8.).sqrt(),
            b: pt(31. / 32.).sqrt(),
            c: pt(63. / 64.).sqrt(),
            s: pt(1. / 8.),
            f: pt(1. / 8.).sqrt(),
        }
    }
}
const LO: usize = 35;
const HI: usize = 38;
const WIDTH: usize = 2 * (HI - LO + 1);
const DEPTH: u32 = 4;
const LIMIT: usize = 80;
const R: f64 = 0.00085;
const FLOOR: f64 = 1. / 4096.;
impl Law {
    fn powers(&self) -> [I; LIMIT + 1] {
        let Self { a, b, c, s, .. } = *self;
        let mut n = [pt(1.); LIMIT + 1];
        let (mut x, mut y, mut u, mut v) = (pt(1.), pt(0.), pt(0.), pt(1.));
        for value in n.iter_mut().skip(1) {
            (x, y, u, v) = (
                c * a * x + s * u,
                c * a * y + s * v,
                b * (c * u - s * a * x),
                b * (c * v - s * a * y),
            );
            // Largest eigenvalue of (M^k)^T M^k.
            let (p, q, r) = (x.sq() + u.sq(), y.sq() + v.sq(), x * y + u * v);
            *value = ((p + q + ((p - q).sq() + pt(4.) * r.sq()).sqrt()) * pt(0.5)).sqrt();
        }
        n
    }
    /// Return the next center, an upper bound on its one-step rounding
    /// defect and the larger site norm just before the two material turns.
    fn step(&self, z: Point, input: usize) -> (Point, I, f64) {
        let x: Z =
            std::array::from_fn(|j| self.a * pt(z[j]) + if j == input { self.f } else { pt(0.) });
        let y: Z = std::array::from_fn(|j| pt(z[j + 4]));
        let amp = norm(x).1.max(norm(y).1);
        let (u, v) = (turn(x), turn(y));
        let out: [I; 8] = std::array::from_fn(|j| {
            if j < 4 {
                self.c * u[j] + self.s * v[j]
            } else {
                self.b * (self.c * v[j - 4] - self.s * u[j - 4])
            }
        });
        let mid = out.map(I::middle);
        let defect = norm::<8>(std::array::from_fn(|j| out[j] - pt(mid[j])));
        (mid, pt(defect.1), amp)
    }
}
#[derive(Default)]
struct Runs {
    min: usize,
    max: usize,
    n: usize,
}
impl Runs {
    fn add(&mut self, i: usize) {
        if self.n == 0 {
            self.min = i;
        }
        self.max = i;
        self.n += 1;
    }
}
struct Check {
    law: Law,
    norms: [I; LIMIT + 1],
    tested: usize,
    edges: usize,
    max_radius: f64,
    margin: f64,
}
impl Check {
    fn history(
        &mut self,
        mut z: Point,
        prev: usize,
        x: usize,
        mut edge: impl FnMut(usize, Point) -> Point,
    ) {
        self.tested += 1;
        let expected = if prev == 4 || prev == x {
            0.
        } else if x == 2 {
            1.
        } else {
            -1.
        };
        let mut forced = Runs::default();
        let mut possible = Runs::default();
        let mut d = pt(R);
        let mut rem = [pt(0.); LIMIT + 1];
        for i in 1..=LIMIT {
            let (next, defect, amp) = self.law.step(z, if i == 1 { x } else { 4 });
            z = next;
            let g = (pt(amp) + d).sq() * pt(1. / 16.);
            rem[i] = defect + pt(6.) * g * d;
            let mut e = self.norms[i] * pt(R);
            for j in 0..i {
                e = e + self.norms[j] * rem[i - j];
            }
            let single = self.norms[1] * (pt(1.) + pt(4.) * g) * d + defect;
            d = pt(e.1.min(single.1));
            if (LO..=HI).contains(&i) {
                let target = edge(i, z);
                let shift = norm::<8>(std::array::from_fn(|j| pt(z[j]) - pt(target[j])));
                let radius = (d + shift).1;
                assert!(radius < R, "motion escaped at {i}: {radius}");
                self.edges += 1;
                self.max_radius = self.max_radius.max(radius);
            }
            // Tap = -far/sqrt(31). The operator norm of the pressure form
            // before dividing by 31 is one. Include the entire ball of radius d.
            let far: Z = std::array::from_fn(|j| pt(z[j + 4]));
            let [a, b, c, u] = far;
            let p = pt(2.) * (b * c - a * u) * pt(31.).inverse();
            let spread = (d * (pt(2.) * norm(far) + d) * pt(31.).inverse()).1;
            let range = p + I(-spread, spread);
            let signed = range * pt(expected);
            let worst = if expected == 0. || i >= LO {
                range.abs_bound()
            } else {
                -signed.0
            };
            assert!(worst < FLOOR, "a wrong or late pulse remains possible");
            self.margin = self.margin.min(dn(FLOOR - worst));
            if signed.1 > FLOOR {
                possible.add(i);
            }
            if signed.0 > FLOOR {
                forced.add(i);
            }
            // After the last possible new input, a passive continuation can
            // tap at most 1/32 of the remaining energy at every later contact.
            if i >= HI && ((norm(z.map(pt)) + d).sq() * pt(1. / 32.)).1 < FLOOR {
                if expected != 0. {
                    assert!(forced.n > 0);
                    assert_eq!(forced.min + forced.n, forced.max + 1);
                    assert!(possible.min + 1 >= forced.min && possible.max <= forced.max + 1);
                }
                return;
            }
        }
        panic!("unresolved tail");
    }
}

fn main() {
    let law = Law::default();
    let norms = law.powers();
    let mut check = Check {
        law,
        norms,
        tested: 0,
        edges: 0,
        max_radius: 0.,
        margin: FLOOR,
    };
    let mut states = vec![([0.; 8], 4)];
    for depth in 0..=DEPTH {
        let mut next = Vec::new();
        for (idx, &(center, last)) in states.iter().enumerate() {
            for axis in [0, 2] {
                check.history(center, last, axis, |gap, z| {
                    let digit = axis / 2 * (HI - LO + 1) + gap - LO;
                    let key = idx * WIDTH + digit;
                    if depth < DEPTH {
                        assert_eq!(key, next.len());
                        next.push((z, axis));
                        z
                    } else {
                        // Remove only the oldest digit. Its motion is still inside the ball.
                        let (target, orientation) = states[key % WIDTH.pow(DEPTH)];
                        assert_eq!(orientation, axis);
                        target
                    }
                });
            }
        }
        states = next;
    }
    assert_eq!((check.tested, check.edges), (9362, 37448));
    assert!(check.max_radius < dn(0.000780));
    assert!(check.margin > up(0.0000145));
    println!("35..38   {} tests   {} transitions including startup   radius < 0.000780   excluded-arm margin > 0.0000145",
        check.tested, check.edges);
}
