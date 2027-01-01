use super::{close, near, visit, Body, Rig};
pub fn amount(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>() / 2.
}
fn scale(x: &mut [f64], target: f64) {
    let a = (target / amount(x)).sqrt();
    x.iter_mut().for_each(|v| *v *= a);
}
fn starting_sphere(n: usize, seed: u64, e: f64, law: Option<([usize; 2], bool)>) -> Vec<f64> {
    let mut a = seed;
    let mut unit = || {
        a = a.wrapping_add(11400714819323198485);
        let mut x = (a ^ (a >> 30)).wrapping_mul(13787848793156543929);
        x = (x ^ (x >> 27)).wrapping_mul(10723151780598845931);
        ((((x ^ (x >> 31)) >> 12) as f64 + 0.5) / 2251799813685248.) - 1.
    };
    let mut z = Vec::with_capacity(n);
    while z.len() < n {
        let (u, v) = (unit(), unit());
        let d = u * u + v * v;
        if d > 0. && d < 1. {
            let s = (-2. * d.ln() / d).sqrt();
            z.extend([u * s, v * s]);
        }
    }
    scale(&mut z, e);
    if let Some((bonds, flipped)) = law {
        for (j, reverse) in bonds.into_iter().zip([false, flipped]) {
            let value = unit();
            let cut = if reverse { 1. / 3. } else { -1. / 3. };
            z[2 * j] = z[2 * j].abs() * if value < cut { 1. } else { -1. };
        }
    }
    z
}
pub fn old(w: &Rig, z: &[f64]) -> Vec<f64> {
    let mut x = w.state(z);
    for _ in 0..1024 {
        w.step(&mut x);
    }
    w.vector(&x)
}
pub fn signal(w: &Rig, name: &str, e: f64) -> Vec<f64> {
    let mut x = vec![0.; w.dim()];
    let (i, j, sign) = match name {
        "like" => (1, 17, 1.),
        "opposite" => (1, 17, -1.),
        "left" => (1, 17, 0.),
        "difference" => (21, 23, -1.),
        "common" => (21, 23, 1.),
        _ => unreachable!(),
    };
    x[i] = 1.;
    x[j] = sign;
    scale(&mut x, e);
    x
}
fn write(z: &mut [f64], name: &str, d: f64) {
    let (i, j, sign) = match name {
        "like" => (1, 17, 1.),
        "opposite" => (1, 17, -1.),
        "left" => {
            z[1] = (z[1] * z[1] + 2. * d).sqrt();
            return;
        }
        "difference" => (21, 23, -1.),
        "common" => (21, 23, 1.),
        _ => unreachable!(),
    };
    let u = ((z[i] + sign * z[j]).powi(2) + 4. * d).sqrt();
    let v = z[i] - sign * z[j];
    z[i] = 0.5 * (u + v);
    z[j] = sign * 0.5 * (u - v);
}
pub fn prepared(w: &Rig, name: &str, seed: u64) -> Vec<f64> {
    if name.starts_with("cold") {
        let mode = match name {
            "cold_opp" => "opposite",
            "cold_left" | "cold_half" => "left",
            "cold_difference" => "difference",
            "cold_common" => "common",
            _ => "like",
        };
        return signal(w, mode, if name == "cold_half" { 10. } else { 20. });
    }
    let mut z = starting_sphere(
        w.dim(),
        seed,
        if name == "control40" { 40. } else { 20. },
        None,
    );
    if name.starts_with("rest") {
        z[20..24].fill(0.);
        scale(&mut z, 20.);
    }
    match name {
        "blank" | "rest" | "control40" => (),
        "exchange" => {
            z.swap(20, 22);
            z.swap(21, 23);
        }
        "late" => return old(w, &z),
        "fixed" | "uncut" | "buried" => {
            let original = z.clone();
            z[1] += 20_f64.sqrt();
            z[17] += 20_f64.sqrt();
            if name != "fixed" {
                z = old(w, &z);
                if name == "buried" {
                    let end = w.dim() - 444;
                    z[..end].copy_from_slice(&old(w, &original)[..end]);
                }
            }
        }
        "rest_like" => write(&mut z, "like", 20.),
        "weak" => write(&mut z, "like", 0.02),
        "weak_fixed" => {
            z[1] += 0.02_f64.sqrt();
            z[17] += 0.02_f64.sqrt();
        }
        "medium" => write(&mut z, "like", 2.),
        "small" => write(&mut z, "like", 0.2),
        "both" => {
            write(&mut z, "like", 20.);
            write(&mut z, "difference", 20.);
        }
        x => write(&mut z, x, 20.),
    }
    z
}

fn trajectory(bridge: bool) {
    let w = Rig::new(if bridge { 0.5 } else { 0. });
    let mut name = String::new();
    let mut x = w.state(&vec![0.; w.dim()]);
    let mut start = x.clone();
    let mut t = 0;
    let mut total = 0.;
    visit(if bridge { "follower" } else { "path" }, |r| {
        if name != r.s("case") {
            name = r.s("case").to_owned();
            let init = prepared(&w, &name, 0);
            total = amount(&init);
            x = w.state(&init);
            start = x.clone();
            t = 0;
            assert_eq!(r.u("tick"), 0);
        }
        while t < r.u("tick") {
            w.step(&mut x);
            t += 1;
        }
        assert_eq!(t, r.u("tick"));
        w.verify(&x, total);
        let uv = x.uv();
        for (key, value) in ["u", "u_v", "v", "v_v"].into_iter().zip(uv) {
            near(r.f(key), value);
        }
        if bridge {
            let f = x.follower(0.5);
            near(f[0], r.f("f"));
            near(f[1], r.f("f_v"));
            near(amount(&f), r.f("energy"));
            near(x.rise, r.f("forward"));
            near(x.fall, r.f("reverse"));
            near(x.sent - x.back, r.f("port"));
            near(x.rise - x.fall, r.f("net"));
            near(amount(&f) - amount(&start.follower(0.5)), r.f("net"));
            near(
                0.25 * ((uv[0] - uv[2]).powi(2) + (uv[1] - uv[3]).powi(2)),
                r.f("relative"),
            );
        } else {
            for (key, v) in ["hand", "hand_v", "probe", "probe_v"]
                .into_iter()
                .zip(x.local())
            {
                near(r.f(key), v);
            }
            near(x.sent, r.f("out"));
            near(x.back, r.f("back"));
            near(x.sent - x.back, r.f("net"));
            near(x.sent - x.back, r.f("inferred"));
            let p = start.uv();
            for (j, k, h) in [(0, "u_work", "u_kin"), (2, "v_work", "v_kin")] {
                near(amount(&uv[j..j + 2]) - amount(&p[j..j + 2]), r.f(k));
                near((uv[j + 1].powi(2) - p[j + 1].powi(2)) * 0.5, r.f(h));
            }
        }
    });
}
fn reverse(x: &Body, y: &Body, w: &Rig) {
    let v = w.vector(x);
    let u = w.vector(y);
    for (j, (a, b)) in v.iter().zip(u).enumerate() {
        close(*a, if j % 2 == 0 { b } else { -b }, 2e-10);
    }
}
fn concealed() {
    let w = Rig::new(0.);
    let (mut l, mut r) = (vec![], vec![]);
    visit("initial", |v| {
        assert_eq!(l.len(), v.u("coordinate"));
        l.push(v.f("one"));
        r.push(v.f("two"));
    });
    let (mut x, mut y) = (w.state(&l), w.state(&r));
    let pair = (x.clone(), y.clone());
    let mut t = 0;
    let mut peak = 0f64;
    visit("blind", |row| {
        assert_eq!(t, row.u("tick"));
        assert_eq!(t % 128 == 0, row.yes("seen"));
        if t > 0 {
            w.step(&mut x);
            w.step(&mut y);
        }
        for (j, b) in [(1, &x), (2, &y)] {
            w.verify(b, 20.);
            for (key, v) in ["b", "bv", "x", "xv"].into_iter().zip(b.local()) {
                near(v, row.f(&format!("{key}{j}")));
            }
            for key in ["w", "i"] {
                near(b.sent - b.back, row.f(&format!("{key}{j}")));
            }
        }
        let gap = x
            .local()
            .into_iter()
            .zip(y.local())
            .map(|(u, v)| (u - v).abs())
            .fold(0., f64::max);
        peak = peak.max(gap);
        if row.yes("seen") {
            close(gap, 0., 1e-10);
            for (a, b) in x.local().into_iter().zip(y.local()) {
                assert_eq!((a * 1e6).round(), (b * 1e6).round());
            }
        }
        t += 1;
    });
    assert_eq!(t, 513);
    assert!(peak > 0.89 && x.sent - x.back > 1.72 && y.sent - y.back < -1.72);
    reverse(&x, &pair.1, &w);
    reverse(&y, &pair.0, &w);
}
pub fn check() {
    trajectory(false);
    trajectory(true);
    concealed();
    changing();
    changed_mark();
    println!("Replayed both machines, the reversed pair and the two nonlinear joints in physical displacements");
}
fn changing() {
    for name in ["blank", "like", "opposite", "difference"] {
        one_law(name);
    }
}
fn one_law(name: &str) {
    let w = Rig::new(0.5);
    let mut x = w.state(&vec![0.; w.dim()]);
    let mut t = 0;
    let mut balance = 0.;
    visit("mixing", |row| {
        if row.s("case") != name {
            return;
        }
        let law = row.s("law");
        let turned = law == "turned";
        let a = if law == "linear" { None } else { Some(turned) };
        if row.u("tick") == 0 {
            t = 0;
            let cold = row.yes("cold");
            let mut z = if cold {
                vec![0.; w.dim()]
            } else {
                starting_sphere(w.dim(), 0, 20., a.map(|rev| (w.joints(), rev)))
            };
            if row.s("case") != "blank" {
                write(&mut z, row.s("case"), 20.);
            }
            balance = amount(&z);
            if law != "linear" {
                for (i, reverse) in w.joints().into_iter().zip([false, turned]) {
                    let k: f64 = if (z[2 * i] > 0.) == reverse { 2. } else { 8. };
                    z[2 * i] *= 2. / k.sqrt();
                }
            }
            x = w.state(&z);
        }
        while t < row.u("tick") {
            w.road_step(&mut x, a);
            t += 1;
        }
        let [u, v] = w.lengths(&x);
        near(u, row.f("a"));
        near(v, row.f("c"));
        near(x.local()[0], row.f("hand"));
        near(x.local()[2], row.f("probe"));
        let f = x.follower(0.5);
        near(f[0], row.f("f"));
        near(f[1], row.f("f_v"));
        near(x.sent - x.back, row.f("port"));
        near(x.rise - x.fall, row.f("net"));
        let mut linear = balance;
        if law != "linear" {
            for (y, inverted) in [(u, false), (v, turned)] {
                let k = if (y > 0.) == inverted { 2. } else { 8. };
                linear += 0.5 * (4. - k) * y * y;
            }
        }
        w.verify(&x, linear);
    });
}

fn changed_mark() {
    let mut chosen = Vec::new();
    let mut cases = 0;
    visit("search", |r| {
        let seed = r.u("seed");
        assert_eq!(cases, seed);
        cases += 1;
        let a = r.f("blank").abs() >= 1.;
        let b = r.f("old").abs() >= 1.;
        assert_eq!(a, r.i("first_blank") >= 0);
        assert_eq!(b, r.i("first_old") >= 0);
        assert_eq!(a && !b, r.yes("lost"));
        assert_eq!(!a && b, r.yes("added"));
        if a && !b {
            chosen.push(seed);
        }
    });
    assert_eq!(cases, 512);
    assert_eq!(chosen, [159, 402]);
    visit("refinement", |r| {
        if r.u("seed") != 159 {
            return;
        }
        let expected = match r.s("case") {
            "blank" => !(r.u("rate") == 16 && r.yes("swap")),
            "opposite" => false,
            "like" | "reverse" => true,
            _ => unreachable!(),
        };
        assert_eq!(r.f("peak").abs() >= 1., expected);
        assert_eq!(r.i("first") >= 0, expected);
    });
    let w = Rig::new(0.5);
    let mut x = w.state(&vec![0.; w.dim()]);
    let mut t = 0;
    let mut initial = 0.;
    visit("edge", |row| {
        let name = row.s("case");
        if row.u("tick") == 0 {
            let mut z =
                starting_sphere(w.dim(), row.u("seed") as u64, 20., Some((w.joints(), true)));
            if name == "reverse" {
                let u = -((z[1] - z[17]).powi(2) + 80.).sqrt();
                let v = z[1] + z[17];
                z[1] = 0.5 * (v + u);
                z[17] = 0.5 * (v - u);
            } else if name != "blank" {
                write(&mut z, name, 20.);
            }
            convert(&w, &mut z, true);
            x = w.state(&z);
            initial = amount(&x.follower(0.5));
            t = 0;
        }
        while t < row.u("tick") {
            w.road_step(&mut x, Some(true));
            t += 1;
        }
        let f = x.follower(0.5);
        near(f[0], row.f("f"));
        near(f[1], row.f("f_v"));
        near(amount(&f) - initial, row.f("net"));
    });
    for seed in chosen {
        for name in ["blank", "opposite"] {
            let mut z = starting_sphere(w.dim(), seed as u64, 20., Some((w.joints(), true)));
            if name == "opposite" {
                write(&mut z, name, 20.);
            }
            convert(&w, &mut z, true);
            let mut y = w.state(&z);
            let mut peak = 0_f64;
            for _ in 0..4096 {
                w.road_step(&mut y, Some(true));
                let v = y.follower(0.5)[0];
                if v.abs() > peak.abs() {
                    peak = v;
                }
            }
            visit("search", |r| {
                if r.u("seed") == seed {
                    near(peak, r.f(if name == "blank" { "blank" } else { "old" }));
                }
            });
        }
    }
}

fn convert(w: &Rig, z: &mut [f64], turned: bool) {
    for (i, reverse) in w.joints().into_iter().zip([false, turned]) {
        let k: f64 = if (z[2 * i] > 0.) == reverse { 2. } else { 8. };
        z[2 * i] *= 2. / k.sqrt();
    }
}
