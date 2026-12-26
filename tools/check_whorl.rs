#![forbid(unsafe_code)]
//! Independent lab-frame checks for Whorl. Compile directly with rustc.
//! No dependency on the workspace or the numerical integrator under test.
mod compare_tables;
use std::{
    f64::consts::{FRAC_1_SQRT_2 as H, PI},
    fs,
    process::ExitCode,
};
const TABLES: &[(&str, usize)] = &[
    ("runs", 54),
    ("trace", 580),
    ("bodies", 520),
    ("compare", 20),
    ("bounds", 18),
    ("map", 561),
    ("release", 60),
    ("loads", 120),
    ("road", 112),
    ("residue", 6),
    ("errors", 42),
    ("receipts", 6),
    ("delivery", 8),
];
const J: f64 = 0.07;
const WIDTH: f64 = PI / 10.;

fn compare(name: &str, key: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x.is_empty() || y.is_empty() {
        return Err("empty cell");
    }
    if name == "bounds" || matches!(key, "n" | "i" | "j" | "exponent" | "at" | "part") {
        return if x == y {
            Ok(0.)
        } else {
            Err("discrete value changed")
        };
    }
    match (x.parse::<f64>(), y.parse::<f64>()) {
        (Ok(a), Ok(b)) if a.is_finite() && b.is_finite() => {
            let err = (a - b).abs();
            let tol = match key {
                "dark_wait" | "alone_age" | "with_query_age" => 2e-7 * a.abs() + 2e-8,
                "scaled_wait" => 2e-7,
                "decay" => 3e-7 * a.abs() + 1e-18,
                "amplitude" => 2e-10,
                "spin_error" | "energy_error" | "angular_error" | "peak_energy_error"
                | "peak_angular_error" => 1e-11,
                _ => 2e-8,
            };
            if err > tol {
                Err("numerical change")
            } else {
                Ok(err)
            }
        }
        (Err(_), Err(_)) if x == y => Ok(0.),
        _ => Err("changed label, missing value or nonfinite number"),
    }
}

fn rows(name: &str, mut f: impl FnMut(usize, &[&str])) {
    let a = fs::read_to_string(format!("docs/whorl/{name}.csv")).unwrap();
    for (i, l) in a.lines().skip(1).enumerate() {
        f(i, &l.split(',').collect::<Vec<_>>())
    }
}
fn x(s: &str) -> f64 {
    let a = s.parse::<f64>().unwrap();
    assert!(a.is_finite());
    a
}
fn close(u: f64, v: f64, tol: f64) {
    assert!((u - v).abs() <= tol, "{u} versus {v}, tolerance {tol}");
}

// Physical slides in lab coordinates R(angle)q, heading, speed, two
// work integrals, two mixed exits and the witness. The main solver
// evolves signed slide coordinates in the rotating frame instead.
type State = [f64; 9];
type Light = [f64; 2];
const ZERO: State = [0.; 9];
fn rate(y: State, [a, b]: Light, j: f64, l: f64) -> State {
    let [u, v, t, w, ..] = y;
    let (s, c) = t.sin_cos();
    let radial = [c * a + s * b, c * b - s * a];
    let g = (c * u + s * v) * w - radial[1];
    let h = (c * v - s * u) * w + radial[0];
    [
        a - w * v,
        b + w * u,
        w,
        (2. * (u * b - v * a) - (u * u + v * v + l * l) * w) / j,
        radial[0].powi(2),
        radial[1].powi(2),
        0.5 * (g + h).powi(2),
        0.5 * (g - h).powi(2),
        (l * w).powi(2),
    ]
}

// Two-stage implicit Gauss-Legendre collocation. Refuse an unconverged stage.
fn step(y: State, h: f64, j: f64, l: f64, field: impl Fn(f64) -> Light) -> State {
    let d = 3f64.sqrt() / 6.;
    let (a, b) = (field(0.5 - d), field(0.5 + d));
    let (mut p, mut q) = (ZERO, ZERO);
    for _ in 0..16 {
        let u = rate(
            std::array::from_fn(|k| y[k] + h * (0.25 * p[k] + (0.25 - d) * q[k])),
            a,
            j,
            l,
        );
        let v = rate(
            std::array::from_fn(|k| y[k] + h * ((0.25 + d) * p[k] + 0.25 * q[k])),
            b,
            j,
            l,
        );
        if (0..9).all(|k| h * ((u[k] - p[k]).abs() + (v[k] - q[k]).abs()) < 1e-15) {
            return std::array::from_fn(|i| y[i] + h * (u[i] + v[i]) * 0.5);
        }
        (p, q) = (u, v);
    }
    panic!("unresolved implicit stage")
}

fn past(t: f64, extra: f64) -> Light {
    let z = t / 8.;
    let h = 40. * z.powi(4) * (z - 1.) * (10. * z * z - 24. * z + 15.);
    let w = 5. * z.powi(3) * (((70. * z - 204.) * z + 195.) * z - 60.);
    let r = 1.2 * z * (1. - z);
    let p = 0.15 - 0.3 * z;
    let q = r * (w + (7350. / 576.) * (z - 3. / 7.)) / 2.;
    let (s, c) = (1.5 * h + (1225. / 48.) * z * (z - 6. / 7.) + extra).sin_cos();
    [p * c - q * s, p * s + q * c]
}
fn birth(j: f64, l: f64, at: f64, tilt: f64, last: f64) -> State {
    let mut y = ZERO;
    for i in 0..(last * 1024.).round() as usize {
        y = step(y, 1. / 1024., j, l, |a| {
            let t = (i as f64 + a) / 1024.;
            past(t, if t >= at { tilt } else { 0. })
        })
    }
    y
}
fn query(mut y: State, amp: f64, width: f64, flip: bool, rotate: bool, l: f64) -> State {
    let n = 1024;
    for i in 0..n {
        let a = if flip && i >= n / 2 { -amp } else { amp };
        y = step(y, width / n as f64, J, l, |_| {
            if rotate {
                [H * a, H * a]
            } else {
                [a, 0.]
            }
        })
    }
    y
}
fn exits(y: State, l: f64) -> (f64, f64, f64, f64) {
    let [u, v, t, w, ..] = y;
    let (s, c) = t.sin_cos();
    let d = u * u + v * v + l * l;
    let cross = ((c * c - s * s) * 2. * u * v + (v * v - u * u) * 2. * c * s) / d;
    let k = 0.5 * J * w * w;
    let a = y[6] + 0.5 * k * (1. - l * l / d + cross);
    let b = y[7] + 0.5 * k * (1. - l * l / d - cross);
    let time = if a > 1. || b > 1. {
        let (f, p) = if a > 1. { (a, y[6]) } else { (b, y[7]) };
        J / (2. * d) * ((f - p) / (f - 1.)).ln()
    } else {
        f64::INFINITY
    };
    (a, b, time, 2. * d / J)
}
fn verify(y: State, l: f64, r: &[&str], t: f64) {
    let (a, b, time, _) = exits(y, l);
    close(a, x(r[0]), t);
    close(b, x(r[1]), t);
    assert!(a + b < 2. && y[6].max(y[7]) < 1.);
    assert_eq!(
        r[2],
        if a > 1. {
            "sum"
        } else if b > 1. {
            "difference"
        } else {
            "none"
        }
    );
    if time.is_finite() {
        close(time, x(r[3]), t * time.max(1.) * 5.)
    } else {
        assert_eq!(r[3], "NA")
    }
}
fn grid() {
    let mut p = ZERO;
    let mut worst = 0f64;
    rows("map", |i, r| {
        let j = (48 + i / 33) as f64 / 800.;
        let gap = PI * (i % 33) as f64 / 160.;
        close(j, x(r[2]), 1e-12);
        close(gap, x(r[3]), 1e-11);
        if i % 33 == 0 {
            p = birth(j, 0., 8., 0., 8.)
        }
        // Analytic dark coast with q fixed in the body frame.
        let mut y = p;
        let z = -(p[0] * p[0] + p[1] * p[1]) * gap / j;
        let angle = p[3] * gap * if z == 0. { 1. } else { z.exp_m1() / z };
        let (s, c) = angle.sin_cos();
        y[0] = p[0] * c - p[1] * s;
        y[1] = p[1] * c + p[0] * s;
        y[2] += angle;
        y[3] *= z.exp();
        close(y[3], x(r[4]), 2e-7);
        close(y[2], x(r[5]), 2e-7);
        assert!(y[4].max(y[5]) < 1.);
        let mut names = String::new();
        for k in 1..=500 {
            let old = y;
            y = step(y, 0.002, j, 0., |_| [H, H]);
            let mut hits = vec![];
            for (i, port) in [(4, 'B'), (5, 'C')] {
                if old[i] < 1. && y[i] >= 1. {
                    hits.push(((1. - old[i]) / (y[i] - old[i]), port))
                }
            }
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, port) in hits {
                names.push(port)
            }
            if k == 150 || k == 500 {
                let index = if k == 150 { 6 } else { 9 };
                for d in 0..2 {
                    worst = worst.max((x(r[index + d]) - y[4 + d]).abs())
                }
                assert_eq!(r[index + 2], names, "map row {}", i + 2);
            }
        }
    });
    println!("561 inertia and delay settings, both cuts agree, max travel error {worst:.3e}");
    assert!(worst < 2e-7)
}
fn dark_trials() {
    let mut p = birth(J, 0., 8., 0., 8.);
    for (v, target) in p[..4].iter_mut().zip([0., 0., 0., 5.]) {
        close(*v, target, 1e-9);
        // Independent evaluation at the analytic initial point, only
        // for the exact nominal closed excursion, after the check.
        *v = target;
    }
    rows("release", |_, r| {
        let e = x(r[3]);
        let width = if r[1] == "orbit" { 4. * WIDTH } else { WIDTH };
        let mut y = query(p, e, width, r[1] == "reversed", false, 0.);
        if r[0] == "minus" {
            y[1] = -y[1];
            y[2] = -y[2];
            y[3] = -y[3];
            y.swap(6, 7)
        }
        close(x(r[4]), 2. * width * e * e, 1e-12);
        close(y[4], x(r[8]), 1e-8);
        close(y[5], x(r[9]), 1e-8);
        close(y[6], x(r[10]), 1e-8);
        close(y[7], x(r[11]), 1e-8);
        close(exits(y, 0.).3, x(r[13]), 2e-6 * x(r[13]));
        let (a, b, t, decay) = exits(y, 0.);
        close(a, x(r[14]), 1e-6);
        close(b, x(r[15]), 1e-6);
        assert_eq!(r[16], if a > 1. { "sum" } else { "difference" });
        close(t, x(r[17]), 2e-6 * t);
        close(
            t * e.powi(if r[1] == "orbit" { 6 } else { 2 }),
            x(r[18]),
            3e-6,
        );
        assert!(decay > 0.);
        if e <= 0.125 {
            assert!(x(r[19]) + x(r[20]) < 1.)
        }
    });
    rows("loads", |_, r| {
        let (e, l) = (x(r[3]), x(r[4]));
        let y = if l == 0. { p } else { birth(J, l, 8., 0., 8.) };
        close(y[8], x(r[8]), 2e-9);
        let y = query(y, e, WIDTH, r[0] == "reversed", r[1] == "rotate", l);
        let (_, _, _, decay) = exits(y, l);
        close(y[8] + l * l * y[3] * y[3] / decay, x(r[13]), 3e-6);
        verify(y, l, &[r[11], r[12], r[14], r[15]], 2e-6);
    });
    rows("road", |_, r| {
        let k = x(r[2]);
        let v = x(r[4]);
        let wall = r[1] == "wall";
        if wall {
            close((1. - v) / (1. + v), k, 2e-10);
            if v > 0. {
                close((1. - k) / (1. + k) * x(r[3]), k / 16., 6e-12)
            }
            close(x(r[5]), WIDTH * (1. / k - 1.), 2e-11);
        }
        close(x(r[6]) + x(r[7]), WIDTH / 32., 2e-11);
        let y = query(
            p,
            -0.125 * if wall { k } else { k.sqrt() },
            if wall { WIDTH / k } else { WIDTH },
            r[0] == "reversed",
            false,
            0.,
        );
        verify(y, 0., &r[12..16], 2e-6)
    });
    rows("errors", |_, r| {
        let a = birth(J, 0., x(r[0]), x(r[1]), 8.);
        close(a[4] + a[5], x(r[2]) / 2., 1e-8);
        verify(a, 0., &r[9..13], 1e-6)
    });
    rows("receipts", |_, r| {
        let (a, u) = if r[0] == "truncated" {
            (birth(J, 0., 8., 0., 8. - 1. / 128.), 8. - 1. / 128.)
        } else {
            (birth(J, 0., 7., 0.001, 8.), 8.)
        };
        let b = query(p, x(r[3]), WIDTH, r[2] == "reversed", false, 0.);
        let mut ages = [0.; 2];
        for (i, (y, start)) in [(a, u), (b, 8. + WIDTH)].into_iter().enumerate() {
            let (s, d, t, _) = exits(y, 0.);
            assert!(s.max(d) > 1. && s.min(d) < 1. && y[4].max(y[5]) < 1.);
            assert_eq!(r[4], if s > 1. { "sum" } else { "difference" });
            close(x(r[i + 7]), 2. * (y[4] + y[5]), 2e-8);
            ages[i] = start + t;
            close(x(r[i + 5]), ages[i], 3e-7 * ages[i]);
        }
        close(ages[0], ages[1], 3e-7 * ages[0]);
    });
    println!("Checked work after light, competing loads, moving guides and old strokes");
}
fn observations() {
    rows("runs", |_, r| {
        close(x(r[17]), 2. * (x(r[8]) + x(r[9])), 1e-8);
        close(
            x(r[17]) / 2.,
            x(r[18]) + x(r[19]) + x(r[20]) + x(r[23]),
            1e-7,
        );
        close(x(r[19]) + x(r[20]), x(r[21]) + x(r[22]), 1e-8);
        assert!(x(r[25]) < 1e-7 && x(r[26]) < 1e-7)
    });
    rows("bodies", |_, r| {
        let (s, c) = x(r[5]).sin_cos();
        close(x(r[3]) * c + x(r[4]) * s, x(r[7]), 1e-10);
        close(x(r[4]) * c - x(r[3]) * s, x(r[8]), 1e-10);
        close(1., x(r[3]).hypot(x(r[4])), 1e-10);
    });
    rows("trace", |_, r| {
        close(
            x(r[11]),
            x(r[9]) + x(r[10]) + x(r[12]) + x(r[13]) + x(r[14]),
            1e-8,
        );
        close(x(r[12]), J * x(r[6]).powi(2) / 2., 1e-9);
    });
    rows("compare", |_, r| {
        if x(r[1]) >= 512. {
            assert!(x(r[2]) > 1. && x(r[5]) > 1. && x(r[6]) < 1e-12 && x(r[7]) > 1.);
            if matches!(r[0], "copy" | "follow") {
                assert!(x(r[3]) < 1e-8 && x(r[4]) < 1e-8)
            } else {
                assert!(x(r[3]) > 1.)
            }
            if r[0] == "follow" {
                assert!(x(r[8]) < 1e-12 && x(r[9]) < 1e-12 && x(r[10]) > 4.)
            }
        }
    });
    rows("bounds", |_, r| {
        let a = r[2].parse::<i128>().unwrap();
        let b = r[3].parse::<i128>().unwrap();
        assert!(a <= b && r[4] == "100000000000000");
        let s = 100_000_000_000_000i128;
        match (r[0], r[1]) {
            ("constant", "plus") => assert!(b < 0),
            ("constant", "minus") => assert!(a > 0),
            ("short", "plus_B" | "minus_C") | ("long", _) | ("weak", "selected_floor") => {
                assert!(a > s && b < 2 * s)
            }
            _ => assert!(a > 0 && b < s),
        }
    });
    rows("residue", |_, r| {
        close(
            x(r[4]) * (-(-2e8 * x(r[1]).powi(2) / J).exp_m1()),
            x(r[5]),
            2e-15,
        );
    });
    rows("delivery", |_, r| {
        assert_eq!(
            r[4],
            match r[3] {
                "W" => "original",
                "WW" => "original+duplicate",
                "TW" => "copy+duplicate",
                "WT" => "original+wait",
                _ => panic!("unexpected client"),
            }
        );
    })
}
fn main() -> ExitCode {
    let status = compare_tables::check("whorl", TABLES, compare);
    if status == ExitCode::SUCCESS {
        observations();
        grid();
        dark_trials();
    }
    status
}
