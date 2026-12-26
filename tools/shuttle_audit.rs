#![forbid(unsafe_code)]
//! Second calculation of the local clock, shutter and both echoes.
//! Standalone Rust. The archive supplies only cases and values
//! to compare. No workspace crates or recorded forcing functions.
use std::{fs, path::Path};

// An impulse crosses k times. Remove the pure flights, then evaluate
// the remaining k+1 exponential stages and their integrals as a
// positive series exp(-t) sum_j t^j (I+M)^j/j!. Rates are 1 and 2/5.
fn hand(t: f64, p: f64, g: f64, right: bool) -> f64 {
    let mut position = 0.;
    for k in ((right as usize)..80).step_by(2) {
        let z = t - (k - k % 2) as f64 - if right { p } else { 0. };
        if z <= 0. {
            break;
        }
        let mut state = [0.; 80];
        state[0] = 1.;
        let mut integral = 0.;
        let mut mass = (-z).exp();
        for j in 0..230 {
            let m = if right { 1.25 } else { 0.5 };
            position += mass * (2. * integral + 2. * m * state[k]);
            integral += state[k];
            for i in (1..=k).rev() {
                let rate = if i % 2 == 1 { 0.4 } else { 1. };
                state[i] = (1. - rate) * state[i] + g * rate * state[i - 1];
            }
            state[0] = 0.;
            mass *= z / (j + 1) as f64;
            if j > k + 10 && mass < 1e-19 {
                break;
            }
        }
    }
    position - if right { 0. } else { 1. }
}
fn fire(p: f64, right: bool) -> f64 {
    let (mut a, mut b) = (0., 5.);
    for _ in 0..52 {
        let t = (a + b) * 0.5;
        if hand(t, p, 0.999, right) < 1. {
            a = t
        } else {
            b = t
        }
    }
    b
}

type V = [f64; 2];
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(s: f64, a: V) -> V {
    [s * a[0], s * a[1]]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn norm(a: V) -> f64 {
    dot(a, a)
}
fn spin(a: V) -> V {
    [-a[1], a[0]]
}
fn turn(x: V, t: f64) -> V {
    add(mul(t.cos(), x), mul(t.sin(), spin(x)))
}

// Each trajectory is integrated using its own front subdivisions.
// An interval keeps the outgoing field at its two one-sided ends.
// An incoming signal is reconstructed by *linear* interpolation.
type State = [f64; 9]; // X, Z, angle, spin, slide, cumulative A and B
fn advance(x: State, k: State, h: f64) -> State {
    std::array::from_fn(|i| x[i] + h * k[i])
}
#[derive(Clone, Copy)]
struct Section {
    lo: f64,
    hi: f64,
    a: V,
    b: V,
}
struct Tape {
    time: f64,
    x: State,
    light: Vec<Section>,
    work: Vec<(f64, V)>,
}
impl Tape {
    fn new() -> Self {
        Self {
            time: 0.,
            x: [0.; 9],
            light: vec![],
            work: vec![(0., [0.; 2])],
        }
    }
    fn field(&self, t: f64, on_left: bool) -> V {
        if t < -1e-11 {
            return [0.; 2];
        }
        // On a jump, the end of an interval takes the left limit.
        let i = self
            .light
            .partition_point(|s| s.hi < t + if on_left { -1e-11 } else { 1e-11 });
        let s = self.light[i];
        let r = ((t - s.lo) / (s.hi - s.lo)).clamp(0., 1.);
        add(mul(1. - r, s.a), mul(r, s.b))
    }
    fn amount(&self, t: f64, i: usize) -> f64 {
        let j = self.work.partition_point(|(a, _)| *a < t);
        let (l, x) = self.work[j - 1];
        let (r, y) = self.work[j];
        x[i] + (y[i] - x[i]) * (t - l) / (r - l)
    }
    fn first(&self, d: f64, i: usize) -> f64 {
        let j = self.work.partition_point(|(_, v)| v[i] < d);
        let (l, x) = self.work[j - 1];
        let (r, y) = self.work[j];
        l + (r - l) * (d - x[i]) / (y[i] - x[i])
    }
}

struct Support {
    right: bool,
    u: f64,
    reference: f64,
    head: f64,
    lag: f64,
}
impl Support {
    fn new(u: f64, right: bool) -> Self {
        let sign = if right { -1. } else { 1. };
        let reference = 0.25 * sign;
        let head = fire(1. + u, right) + 1. / (1. - reference);
        Self {
            right,
            u: u * sign,
            reference,
            head,
            lag: 1. - sign * u,
        }
    }
    fn speed(&self, e: V, d: V) -> f64 {
        let (u, v) = (self.u, self.reference);
        let factor = (1. - u) / (1. - v);
        let gain = (1. + u) / (1. + v) / factor;
        let mut l = 0.;
        let mut r = 1. - u;
        let (i, j) = (norm(e) / (1. - u).powi(2), norm(d));
        if i + j == 0. {
            return 0.;
        }
        // Bisect the net stress including both pressure weights,
        // with no quadratic slide solution or finite-chord correction.
        for _ in 0..48 {
            let w = (l + r) * 0.5;
            let motion = (1. - u - w) * i + gain * j / (1. + u + gain * w);
            if motion * factor * factor > w {
                l = w
            } else {
                r = w
            }
        }
        (l + r) * 0.5
    }
    fn law(&self, x: State, p: V, lit: bool) -> (State, V) {
        let q = [x[0], x[1]];
        let z = [x[2], x[3]];
        let w = x[5];
        let a = x[4];
        let e = if !lit {
            [0.; 2]
        } else if self.right {
            turn([-1., 0.], 0.713)
        } else {
            [0., 1.]
        };
        let d = if self.right {
            add(mul(w / 2., spin(q)), mul(-1., turn(p, -a)))
        } else {
            mul(w / 2., z)
        };
        let slide = self.speed(e, d);
        let input = mul(1. - slide / (1. - self.u), e);
        let dx = add(input, mul(-1., d));
        let (out, dz, arm, loads) = if self.right {
            let y = turn(q, a);
            let wave = turn(add(input, mul(w / 2., spin(q))), a);
            (wave, [0.; 2], dot(spin(y), add(p, mul(-1., wave))), [0.; 2])
        } else {
            let wave = mul(w / 2., q);
            let h = add(input, d);
            let k = add(p, mul(-1., wave));
            let f = norm(add(mul(a.cos(), h), mul(a.sin(), k)));
            (
                wave,
                add(p, wave),
                dot(q, k) - dot(z, h),
                [f, norm(h) + norm(k) - f],
            )
        };
        (
            [
                dx[0],
                dx[1],
                dz[0],
                dz[1],
                w,
                10. * arm - 0.4 * w,
                slide,
                loads[0],
                loads[1],
            ],
            out,
        )
    }
    fn step(&self, y: &Tape, peer: &Tape, h: f64, lit: bool) -> (State, Section) {
        let t = y.time - self.lag;
        let missing = || [0.; 2];
        let read = |u: f64, left| {
            if u <= 0. {
                missing()
            } else {
                peer.field(u, left)
            }
        };
        let (a, f) = self.law(y.x, read(t, false), lit);
        let p = read(t + 0.5 * h, false);
        let (b, _) = self.law(advance(y.x, a, h / 2.), p, lit);
        let (c, _) = self.law(advance(y.x, b, h / 2.), p, lit);
        let last = read(t + h, true);
        let (d, _) = self.law(advance(y.x, c, h), last, lit);
        let next = std::array::from_fn(|i| y.x[i] + h * (a[i] + 2. * b[i] + 2. * c[i] + d[i]) / 6.);
        let (_, g) = self.law(next, last, lit);
        (
            next,
            Section {
                lo: y.time,
                hi: y.time + h,
                a: f,
                b: g,
            },
        )
    }
    fn integrate(&self, y: &mut Tape, peer: &Tape, to: f64) {
        // Each source turns on and off only once. No shared step
        // boundary. The far lamp's two fronts reappear one flight
        // later at the divider. Other reflected fields are continuous.
        while to - y.time > 1e-12 {
            let t = y.time;
            let k = t - self.head - y.x[6] / (1. - self.u);
            let lit = k >= -1e-11 && k < 1. - 1e-11;
            let mut h = to - t;
            if k < -1e-11 {
                h = h.min(-k)
            }
            if !self.right {
                // The transmitted stream from the twist can jump.
                let a = t - self.lag;
                if a >= 0. {
                    let j = peer.light.partition_point(|p| p.hi <= a + 1e-11);
                    let end = peer.light[j].hi;
                    h = h.min(end - a);
                }
            }
            let after = |d: f64, b: State| t + d - self.head - b[6] / (1. - self.u);
            let mut trial = self.step(y, peer, h, lit);
            if lit && after(h, trial.0) > 1. + 1e-11 {
                let (mut a, mut b) = (0., h);
                for _ in 0..45 {
                    let mid = 0.5 * (a + b);
                    if after(mid, self.step(y, peer, mid, true).0) < 1. {
                        a = mid
                    } else {
                        b = mid
                    }
                }
                h = b;
                trial = self.step(y, peer, h, true);
            }
            assert!(h > 1e-14);
            y.x = trial.0;
            y.light.push(trial.1);
            y.time = t + h;
            y.work.push((y.time, [y.x[7], y.x[8]]));
        }
        y.time = to;
    }
}
fn profile(u: f64, n: usize) -> Tape {
    let (a, b) = (Support::new(u, false), Support::new(u, true));
    let mut left = Tape::new();
    let mut right = Tape::new();
    for i in 1..=10 * n {
        let end = i as f64 / n as f64;
        b.integrate(&mut right, &left, end);
        a.integrate(&mut left, &right, end);
    }
    left
}
fn solve(u: f64, n: usize) -> [f64; 12] {
    let (a, b) = (Support::new(u, false), Support::new(u, true));
    let left = profile(u, n);
    let fee = 1. / 64.;
    let price = 3. / 8.;
    let total = price + fee;
    let l = left.first(total, 0);
    let r = left.first(total, 1) + b.lag;
    let xl = r + a.lag;
    let xr = l + b.lag;
    let sl = price * (left.amount(xl, 0) / total - 1.);
    let sr = price * (left.amount(xr - b.lag, 1) / total - 1.);
    let tail = |s: f64| -0.5 * (-1. / (128. * s)).ln_1p();
    let start = fire(1. + u, false);
    [
        start,
        fire(1. + u, true),
        l,
        r,
        xl,
        xr,
        sl,
        sr,
        l + 2. + tail(sr),
        r + 2. + tail(sl),
        hand(l, 1. + u, 0.999, false),
        hand(r, 1. + u, 0.999, true),
    ]
}

fn records(root: &Path, name: &str, mut f: impl FnMut(&[&str])) {
    let data = fs::read_to_string(root.join(format!("{name}.csv"))).unwrap();
    for row in data.lines().skip(1) {
        f(&row.split(',').collect::<Vec<_>>())
    }
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let root = Path::new(args.get(1).map(String::as_str).unwrap_or("docs/shuttle"));
    let mut worst = 0f64;
    let mut count = 0;
    records(root, "marks", |r| {
        let v = |i: usize| r[i].parse::<f64>().unwrap();
        if v(2) > 8. || v(1) < 0.99 {
            return;
        }
        for i in 0..2 {
            let error = (hand(v(3 + i), 1. + v(0), v(1), i == 1) - v(2)).abs();
            worst = worst.max(error);
            count += 1;
        }
    });
    println!("{count} clock marks, max position error {worst:.6e}");
    assert_eq!(count, 240);
    assert!(worst < 1e-5);
    let reference = solve(0.25, 1024);
    let coarse = solve(0.25, 512);
    let diff = |x: [f64; 12], y: [f64; 12]| {
        x.into_iter()
            .zip(y)
            .map(|(a, b)| (a - b).abs())
            .fold(0., f64::max)
    };
    println!(
        "step halving {:.5e}, reference {reference:.9?}",
        diff(reference, coarse)
    );
    let mut worlds = 0;
    let mut peak = 0f64;
    records(root, "races", |r| {
        if r[1] != "1024" || r[3] != "0.015625" {
            return;
        }
        let u = r[0].parse::<f64>().unwrap();
        let result = solve(u, 1024);
        let archive = [6, 7, 10, 11, 13, 14, 15, 16, 17, 18, 19, 20]
            .map(|i: usize| r[i].parse::<f64>().unwrap());
        let gap = diff(archive, result);
        peak = peak.max(gap);
        println!(
            "U={u:7.4} difference {:.9}  max gap {gap:.6e}",
            result[3] - result[2]
        );
        assert!((result[3] - result[2]).signum() == (archive[3] - archive[2]).signum());
        worlds += 1;
    });
    assert_eq!(worlds, 7);
    assert!(diff(reference, coarse) < 1e-5);
    assert!(peak < 2e-6);
    // The extra lamp is released only on the third local pitch.
    // For these prices both strokes predate its first possible
    // arrival. Reuse the uncoupled load history for any fee.
    let near = profile(0.25, 4096);
    let other = profile(0.25, 2048);
    let mut ties = 0;
    let mut miss = 0.0_f64;
    records(root, "nulls", |r| {
        if r[0] != "0.25" || r[2] != "4096" || r[3] != "8192" {
            return;
        }
        let d = 0.375 + r[1].parse::<f64>().unwrap();
        let lag = |p: &Tape| (p.first(d, 1) + 1.25 - p.first(d, 0)) * 0.5;
        let reference = lag(&near);
        let truth = r[10].parse::<f64>().unwrap();
        miss = miss.max((truth - reference).abs());
        assert!(hand(near.first(d, 0), 1.25, 0.999, false) < 3.);
        assert!(hand(near.first(d, 1) + 1.25, 1.25, 0.999, false) < 3.);
        assert!(reference * truth > 0. && (reference - lag(&other)).abs() < 1e-7);
        if r[1] == "0.027487" {
            println!(
                "Near tie in round trips {reference:.11}, half mesh {:.11}",
                lag(&other)
            );
        }
        ties += 1;
    });
    assert_eq!(ties, 8);
    assert!(miss < 1e-7);
    println!("{ties} fee settings, largest lag gap {miss:.6e}");
}
