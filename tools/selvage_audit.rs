#![forbid(unsafe_code)]
//! A second route to the two named loads. Compile with rustc alone.
//! Use the analytic Whorl preparation, a lab-frame query, moving launch
//! labels, output positions and a fifth-order Dormand-Prince step.
use std::{
    f64::consts::{FRAC_PI_2, FRAC_PI_4, PI},
    fs,
};

type V = [f64; 2];
fn plus(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
fn times(s: f64, a: V) -> V {
    [s * a[0], s * a[1]]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn turn(a: V) -> V {
    [-a[1], a[0]]
}
fn rot(a: V, t: f64) -> V {
    let (s, c) = t.sin_cos();
    plus(times(c, a), times(s, turn(a)))
}

fn rk<const N: usize>(y: [f64; N], h: f64, f: impl Fn([f64; N]) -> [f64; N]) -> [f64; N] {
    let next = |terms: &[(f64, &[f64; N])]| {
        std::array::from_fn(|i| y[i] + h * terms.iter().map(|(s, k)| s * k[i]).sum::<f64>())
    };
    let a = f(y);
    let b = f(next(&[(1. / 5., &a)]));
    let c = f(next(&[(3. / 40., &a), (9. / 40., &b)]));
    let d = f(next(&[(44. / 45., &a), (-56. / 15., &b), (32. / 9., &c)]));
    let e = f(next(&[
        (19372. / 6561., &a),
        (-25360. / 2187., &b),
        (64448. / 6561., &c),
        (-212. / 729., &d),
    ]));
    let g = f(next(&[
        (9017. / 3168., &a),
        (-355. / 33., &b),
        (46732. / 5247., &c),
        (49. / 176., &d),
        (-5103. / 18656., &e),
    ]));
    next(&[
        (35. / 384., &a),
        (500. / 1113., &c),
        (125. / 192., &d),
        (-2187. / 6784., &e),
        (11. / 84., &g),
    ])
}

const HALF: f64 = PI / 20.;
const I: f64 = 0.07;
fn drive(mut z: [f64; 4], duration: f64, amplitude: f64) -> [f64; 4] {
    // Two physical positions R(theta)q, angle and spin.
    let n = (duration * 128.).ceil().max(1.) as usize;
    for _ in 0..n {
        z = rk(z, duration / n as f64, |[x, y, _, w]| {
            [
                amplitude - w * y,
                w * x,
                w,
                (-2. * y * amplitude - (x * x + y * y) * w) / I,
            ]
        })
    }
    z
}

struct Rays {
    sign: f64,
    middle: [f64; 4],
    end: [f64; 4],
}
impl Rays {
    fn new(reverse: bool) -> Self {
        let sign = if reverse { -1. } else { 1. };
        let middle = drive([0., 0., 0., 5.], HALF, 0.125);
        let end = drive(middle, HALF, sign * 0.125);
        Self { sign, middle, end }
    }
    fn ray(&self, arm: usize, part: usize, time: f64) -> V {
        if part == 0 {
            return [0.; 2];
        }
        let (theta, g) = if part == 1 {
            // No sampled table from the primary solver.
            let x = time.clamp(0., 8.) / 8.;
            let r = 1.2 * x * (1. - x);
            let w = 5. * (-60. * x.powi(3) + 195. * x.powi(4) - 204. * x.powi(5) + 70. * x.powi(6));
            let theta =
                40. * (-15. * x.powi(4) + 39. * x.powi(5) - 34. * x.powi(6) + 10. * x.powi(7));
            let k = 210. * I * 5. / 1.44;
            let psi = theta / 2. + k * x * (x / 2. - 3. / 7.);
            let speed = w / 2. + k * (x - 3. / 7.) / 8.;
            (theta, rot([r * (w - speed), 0.15 * (1. - 2. * x)], psi))
        } else {
            let t = time - 8.;
            let ([x, y, theta, w], a) = match part {
                2 => (drive([0., 0., 0., 5.], t.clamp(0., HALF), 0.125), 0.125),
                3 => (
                    drive(self.middle, (t - HALF).clamp(0., HALF), 0.125 * self.sign),
                    0.125 * self.sign,
                ),
                _ => {
                    let [x, y, h, w] = self.end;
                    let l = (x * x + y * y) / I;
                    let d = -(t - 2. * HALF).max(0.) * l;
                    let a = -w * d.exp_m1() / l;
                    let v = rot([x, y], a);
                    ([v[0], v[1], h + a, w * d.exp()], 0.)
                }
            };
            (theta, rot([w * x, w * y + a], -theta))
        };
        if arm == 0 {
            rot([0., g[0]], theta)
        } else {
            rot([-g[1], 0.], theta)
        }
    }
}

// Solve for k=ds/dt by Newton iteration instead of the speed quadratic.
fn slope(scale: f64, m: f64, input: V, recoil: V) -> f64 {
    let j = m / (scale * scale);
    let b = 1. + j * dot(input, input);
    let gain = j * scale * dot(recoil, recoil);
    let mut k = 1. / b;
    for _ in 0..5 {
        let den = 2. - scale * k;
        k -= (k * b + gain / den - 1.) / (b + scale * gain / (den * den))
    }
    assert!(k > 0. && k <= 1. + 1e-12);
    assert!((k * b + gain / (2. - scale * k) - 1.).abs() < 1e-12);
    k
}

// Retarded starts, two output displacements, angles, angular velocities,
// A, B, cross product and two work registers on a different termination.
type State = [f64; 15];
struct Bench {
    offset: V,
    mobility: V,
    u: f64,
    brake: f64,
    free: bool,
    angles: V,
}
impl Bench {
    fn rig(id: &str) -> Self {
        let mut b = Self {
            offset: [1., 1.],
            mobility: [0.25; 2],
            u: 0.,
            brake: 0.01,
            free: true,
            angles: [0.; 2],
        };
        match id {
            "free" => (),
            "damped" => b.brake = 0.075,
            "whorl" | "aligned" => {
                b.angles = [FRAC_PI_4, -FRAC_PI_2];
                if id == "whorl" {
                    b.free = false;
                    b.mobility = [0.; 2]
                }
            }
            "moving" | "twin" | "held" | "copy" | "fixed" | "fixed-copy" => {
                b.brake = 0.04;
                b.offset = [4. / 3., 4. / 5.];
                b.free = !matches!(id, "held" | "copy");
                b.u = if matches!(id, "moving" | "held" | "fixed") {
                    0.25
                } else {
                    0.
                };
                b.mobility = if id.starts_with("fixed") {
                    [0.; 2]
                } else if b.u == 0. {
                    [16. / 9., 16. / 25.]
                } else {
                    [1.; 2]
                };
            }
            _ => panic!("unknown rig"),
        }
        b
    }
    fn rate(&self, rays: &Rays, part: [usize; 2], y: State) -> State {
        let [s0, s1, x0, y0, x1, y1, a, b, w, spin, ..] = y;
        let (s, c) = a.sin_cos();
        let (p, q) = ([x0, y0], [x1, y1]);
        let unmix = |p, q| {
            (
                plus(times(c, p), times(-s, q)),
                plus(times(s, p), times(c, q)),
            )
        };
        let (_, z) = unmix(p, q);
        let (t0, t1) = (times(s, turn(z)), times(c, turn(z)));
        let h = times(0.5, plus(times(w, q), times(spin, t0)));
        let g = times(0.5, plus(times(-w, p), times(spin, t1)));
        let (d0, d1) = unmix(h, g);
        let f0 = rays.ray(0, part[0], s0);
        let f1 = rot(rays.ray(1, part[1], s1), b);
        let k0 = slope(1. - self.u, self.mobility[0], f0, d0);
        let k1 = slope(1. + self.u, self.mobility[1], f1, d1);
        let dp = plus(h, plus(times(c * k0, f0), times(s * k1, f1)));
        let dq = plus(g, plus(times(-s * k0, f0), times(c * k1, f1)));
        let inverse = if self.free { 10. } else { 0. };
        let dw = inverse * (dot(p, dq) - dot(q, dp) - self.brake * w);
        let dv = -inverse * (dot(t0, dp) + dot(t1, dq) + self.brake * spin);
        let u = dot(dp, dp);
        let v = dot(dq, dq);
        let power = u + v;
        let slow = power / (1. + 64. * power);
        [
            k0,
            k1,
            dp[0],
            dp[1],
            dq[0],
            dq[1],
            w,
            spin,
            dw,
            dv,
            u,
            v,
            dot(dp, dq),
            power - slow,
            slow,
        ]
    }
    fn solve(&self, reverse: bool, cut: f64) -> State {
        let r = Rays::new(reverse);
        let mut y = [0.; 15];
        y[0] = -self.offset[0];
        y[1] = -self.offset[1];
        y[6] = self.angles[0];
        y[7] = self.angles[1];
        let mut part = [0usize; 2];
        let edges = [0., 8., 8. + HALF, 8. + 2. * HALF, f64::INFINITY];
        let mut t = 0.;
        while t < cut {
            let mut h = (cut - t).min(if part == [4, 4] { 1. / 36. } else { 1. / 240. });
            let step = |dt: f64| rk(y, dt, |q| self.rate(&r, part, q));
            let mut z = step(h);
            // Shrink in proportion to the earlier launch interval.
            for _ in 0..16 {
                let ratio = (0..2)
                    .map(|i| (edges[part[i]] - y[i]) / (z[i] - y[i]))
                    .fold(1., f64::min);
                if ratio >= 1. - 1e-12 {
                    break;
                }
                h *= ratio;
                z = step(h);
            }
            for i in 0..2 {
                let gap = edges[part[i]] - z[i];
                assert!(gap > -1e-9);
                if gap <= 1e-10 {
                    part[i] += 1;
                }
            }
            assert!(t + h > t);
            t += h;
            y = z;
        }
        y
    }
}

fn main() {
    let mut worlds = 0;
    let mut peak = 0f64;
    let mut peak_angle = 0f64;
    for table in ["runs", "twins"] {
        let file = fs::read_to_string(format!("docs/selvage/{table}.csv")).unwrap();
        for row in file.lines().skip(1) {
            let r: Vec<_> = row.split(',').collect();
            let id = r[0];
            if r[1] != "plus"
                || !matches!(r[2], "level" | "reversed")
                || !matches!(
                    id,
                    "whorl"
                        | "aligned"
                        | "free"
                        | "damped"
                        | "moving"
                        | "twin"
                        | "held"
                        | "copy"
                        | "fixed"
                        | "fixed-copy"
                )
            {
                continue;
            }
            let number = |i: usize| r[i].parse::<f64>().unwrap();
            let b = Bench::rig(id);
            let v = b.solve(r[2] == "reversed", number(4));
            let error = |i: usize, j: usize| {
                let d = (v[i] - number(j)).abs();
                assert!(d.is_finite());
                d
            };
            peak_angle = peak_angle.max(error(6, 7)).max(error(7, 8));
            let diff = error(10, 18).max(error(11, 19)).max(error(12, 20));
            peak = peak.max(diff);
            let got = match (v[10] >= 1., v[11] >= 1.) {
                (true, false) => "A",
                (false, true) => "B",
                (false, false) => "none",
                _ => "both",
            };
            assert_eq!(got, r[24]);
            if id == "free" {
                let meters = fs::read_to_string("docs/selvage/meters.csv").unwrap();
                let mut paid = 0;
                for entry in meters.lines().skip(1) {
                    let a: Vec<_> = entry.split(',').collect();
                    if a[..3] != r[..3] || a[3] != "0.75" {
                        continue;
                    }
                    let cost = a[4].parse::<f64>().unwrap();
                    let bill = 0.75 + cost;
                    for k in 0..2 {
                        let d = (v[13 + k] * 0.75 / bill - a[5 + k].parse::<f64>().unwrap()).abs();
                        assert!(d.is_finite());
                        peak = peak.max(d);
                    }
                    let result = match (v[13] >= bill, v[14] >= bill) {
                        (true, false) => "fast",
                        (false, true) => "slow",
                        (false, false) => "none",
                        _ => "both",
                    };
                    assert_eq!(result, a[15]);
                    paid += 1;
                }
                assert_eq!(paid, 4);
            }
            worlds += 1;
            println!("{id:10} {:8} {got:5}  max work entry gap {diff:.3e}", r[2]);
        }
    }
    assert_eq!(worlds, 20);
    println!(
        "{worlds} worlds, 8 load pairs. Max work gap {peak:.3e}, bearing gap {peak_angle:.3e}"
    );
    assert!(peak < 1e-7 && peak_angle < 0.00001);
}
