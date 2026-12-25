#![forbid(unsafe_code)]
//! Archive checks and a second numerical work calculation in arrival
//! coordinates. Compile directly with rustc. No solver imports, process
//! invocations, local secrets or external data.
use std::{
    collections::{BTreeMap, BTreeSet},
    f64::consts::PI,
    fs,
    path::Path,
};

const FILES:&[(&str,usize,&str,u64)]=&[
    ("arrivals",2052,"history,age,primary,echo",0x558e15e82a9a619c),
    ("bounds",96,"region,case,steps,scale,early_lo,early_hi,a_lo,a_hi,b_lo,b_hi,c_lo,c_hi,bare_lo,bare_hi",0x27ca898f7575b8b4),
    ("constant",64,"delay,b,c,loss,scale,b_lo,b_hi,c_lo,c_hi,short_c_hi,long_b_lo",0xe68bd31f7637e0a8),
    ("corners",128,"route,delay,drag,storage,share,overlap,a,b,c",0x46ed4d7d3953fdf7),
    ("delivery",108,"region,route,channel,a,b,c,physical,received,reply",0x2d5ea5473e15ec31),
    ("drag",96,"drag,short,long,lag_at_front,one,two,heat",0xb88c941ae9f80f0),
    ("echo",48,"history,fraction,steps,front,path,dose,recirculated,drag,primary,echo,motor,balance,feed_gap",0xacd03b0dc340fef8),
    ("emitters",257,"x,launch,first,second,joined,side",0x8e247a438138b852),
    ("ends",75,"case,steps,a,b,c,pass_a,pass_b,pass_c,path_b,path_c,drag_work,spring,kinetic,remainder,error",0x712a3dd8f6c6270d),
    ("equivalence",14,"first,second,radius,steps,peak_drift,clock_drift,extension_gap,heat_gap,order_first,order_second",0x1c36368b85b46b7d),
    ("lengths",24,"case,steps,short,long,first_lag,one,two,stored_one,stored_two,pending,heat,balance",0xa6d933e1529aaf6e),
    ("map",961,"drag,storage,b,c,path,drag_work",0xc807fc9ad6241a37),
    ("masses",28,"first,second,mass,steps,start,last,peak,rms,balance",0xdd706ead38ef5eee),
    ("orders",108,"history,matched,leak,ideal_input,input,returned,heat,signal,advance,positive,negative,travel,charge,unused,leaked,imbalance",0x33e5bdae4bbdf8e3),
    ("pinned",202,"history,age,old_store,store,old_travel,travel",0x446897c16b544c74),
    ("ports",12,"history,matched,primary,signal,reply",0xf69e2b9f2955535),
    ("profiles",1028,"history,x,launch,incident,arrival,primary,length,speed,witness,charge1,charge2,positive,negative",0xfc1752668a744c14),
    ("projection",205,"route,projection,a,b,c,path_b,path_c,drag_work",0xaa4c3d1bd013f295),
    ("race",6,"metric,b_lo,b_hi,c_lo,c_hi,scale",0x98b843ad5f6f0472),
    ("replica",315,"steps,mark,delay_b,delay_c,moving_b,moving_c,fixed_b,fixed_c,pass_b,pass_c,static_b,static_c",0xd52a4e15803705e5),
    ("response",132,"parameter,value,steps,b,c,path,peak_path,drag_work,taken,remainder",0xbdca79fb6b006b6c),
    ("responses",960,"case,age,lag,short,long,power_one,power_two,store_one,store_two,turn_one,turn_two,heat,absorbed,pending",0x492120df4adb8239),
    ("turns",2895,"case,age,a,b,c,path_b,path_c,launch_b,launch_c,drag_work,spring,kinetic,outbound,inbound,stores,source,escaped",0x4546d13615768939),
    ("wall",1284,"case,launch,wall,arrival,speed,incident,primary,signal,taken",0x3c744acbd8a5eee6),
];

type Row = Vec<String>;
type Tables = BTreeMap<String, Vec<Row>>;
fn get(r: &Row, i: usize) -> f64 {
    let v = r[i].parse::<f64>().expect("number");
    assert!(v.is_finite());
    v
}
fn close(a: f64, b: f64, e: f64) {
    assert!((a - b).abs() <= e, "{a} vs {b}, allowed {e}")
}
fn collect(root: &Path, fresh: Option<&Path>) -> Tables {
    let mut out = Tables::new();
    let expected = FILES
        .iter()
        .map(|&(key, _, _, _)| format!("{key}.csv"))
        .collect::<BTreeSet<_>>();
    for dir in std::iter::once(root).chain(fresh) {
        let seen = fs::read_dir(dir)
            .unwrap()
            .map(|s| s.unwrap().file_name().into_string().unwrap())
            .filter(|s| s.ends_with(".csv"))
            .collect::<BTreeSet<_>>();
        assert_eq!(expected, seen)
    }
    for &(key, n, header, tag) in FILES {
        let file = format!("{key}.csv");
        let s = fs::read_to_string(root.join(&file)).unwrap();
        let hash = s.bytes().fold(0xcbf29ce484222325u64, |a, c| {
            (a ^ u64::from(c)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(hash, tag, "archive regression in {key}");
        assert!(s.is_ascii() && s.ends_with('\n'));
        if let Some(d) = fresh {
            let b = fs::read_to_string(d.join(file)).unwrap();
            if b != s {
                let j = b
                    .lines()
                    .zip(s.lines())
                    .position(|(v, w)| v != w)
                    .map(|j| j + 1);
                panic!("fresh {key} differs. First differing shared line {j:?}")
            }
        }
        let mut lines = s.lines();
        assert_eq!(lines.next(), Some(header));
        let m = header.split(',').count();
        let body: Vec<Row> = lines
            .map(|l| {
                let fields = l.split(',').map(String::from).collect::<Row>();
                assert_eq!(fields.len(), m);
                assert!(fields.iter().all(|q| !q.is_empty()));
                fields
            })
            .collect();
        assert_eq!(body.len(), n);
        out.insert(key.to_owned(), body);
    }
    let rows = out.values().map(Vec::len).sum::<usize>();
    assert_eq!(rows, 11098);
    println!(
        "{} tables, {rows} rows. {}",
        FILES.len(),
        if fresh.is_some() {
            "Fresh run agrees byte for byte."
        } else {
            "Archived records only."
        }
    );
    out
}
fn light(data: &Tables) {
    for group in data["profiles"].chunks_exact(514) {
        let (a, b) = group.split_at(257);
        let mut counts = [0, 0];
        for (j, t) in [a, b].into_iter().enumerate() {
            for w in t.windows(3) {
                if get(&w[1], 3) > get(&w[0], 3) && get(&w[1], 3) > get(&w[2], 3) {
                    counts[j] += 1
                }
                assert!(get(&w[0], 2) < get(&w[1], 2) && get(&w[1], 4) < get(&w[2], 4))
            }
            for r in t {
                let u = get(r, 3);
                let root = u + u.recip();
                let v = 2. / (root + (root * root + 4.).sqrt());
                let speed = u * v;
                close(get(r, 5), v, 2e-10);
                close(get(r, 7), speed, 2e-10);
                close(get(r, 4), get(r, 2) + get(r, 6), 2e-10);
                close(get(r, 8), speed.powi(2) / (1. + speed), 3e-10);
            }
        }
        for (x, y) in a.iter().zip(b) {
            close(get(x, 4), get(y, 4), 1e-9);
            close(get(x, 5), get(y, 5), 2e-11);
        }
        let gap = if a[0][0] == "one" {
            assert_eq!(counts, [1, 2]);
            PI
        } else {
            assert_eq!(counts, [3, 3]);
            0.
        };
        close(get(&a[256], 6) - get(&b[256], 6), gap, 2e-9)
    }
    for r in &data["emitters"] {
        close(
            get(r, 2).powi(2) + get(r, 3).powi(2),
            get(r, 4).powi(2) + get(r, 5).powi(2),
            2e-9,
        );
        let x = get(r, 0);
        let u = 2. / (1. + x * x);
        close(get(r, 4), u.min(1. / u), 1e-10);
    }
    for r in &data["orders"] {
        let expected = match &r[0][..] {
            "one" => 2. * PI,
            "two" => PI,
            _ => 2. * PI + 44. / 15.,
        };
        close(get(r, 3), expected, 1e-9);
        close(get(r, 4), expected, 1.1e-4);
        close(get(r, 4), get(r, 5) + get(r, 6) + get(r, 7), 1e-8);
        close(get(r, 8) * 2., get(r, 4) + get(r, 5), 1e-8);
        close(get(r, 9) - get(r, 10), get(r, 11), 1e-8);
        close(
            get(r, 5) + get(r, 7),
            (9..=14).filter(|&i| i != 11).map(|i| get(r, i)).sum(),
            1e-8,
        );
        assert!(get(r, 15) < 1e-9);
        if get(r, 1) > 0. && get(r, 2) < 1. {
            match &r[0][..] {
                "one-two" => assert!(get(r, 11) < 0.),
                "two-one" => assert!(get(r, 11) > 0.),
                _ => close(get(r, 11), 0., 1e-8),
            }
        }
    }
    for r in &data["equivalence"] {
        assert!(get(r, 4) < 1e-14 && get(r, 5) < 1e-9);
        close(get(r, 6), if r[0] == "one" { PI / 2. } else { 0. }, 1e-9);
        close(get(r, 6), get(r, 7), 1e-9)
    }
    for pair in data["masses"].chunks_exact(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(get(a, 6) > 0. && get(a, 8) < 1e-8);
        for j in [6, 7] {
            close(get(a, j), get(b, j), 2e-6)
        }
    }
    for pair in data["echo"].chunks_exact(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(get(a, 11).abs() < 2e-9);
        close(get(a, 10), get(b, 10), 3e-7);
        close(
            get(b, 5),
            get(b, 7) + get(b, 8) + get(b, 9) + get(b, 12),
            1e-8,
        );
        assert!(get(b, 12) >= 0. && get(b, 12) < 0.00002);
        if get(a, 1) == 0. || get(a, 1) == 1. {
            close(get(a, 10), 0., 1e-10)
        }
    }
    let samples = &data["arrivals"];
    for (j, g) in samples.chunks_exact(1026).enumerate() {
        let mut difference: f64 = 0.;
        for (p, q) in g[..513].iter().zip(&g[513..]) {
            close(get(p, 1), get(q, 1), 0.);
            let d = (get(p, 3) - get(q, 3)).abs();
            difference = difference.max(d);
            if j == 1 || get(p, 1) < 29. {
                close(d, 0., 1e-8);
                close(get(p, 2), get(q, 2), 1e-8)
            }
        }
        if j == 0 {
            assert!(difference > 0.05)
        }
    }
}

// Feed an independent rectangular rule into a sliding end. The only
// analytic load used here is b. Advance Hf as a held forcing on each
// fine panel. Integrate the actual squared mixture over the receiving
// cell, including the initially unopposed travel. There is no addition
// of a lifetime cross term as in the primary solver.
#[derive(Clone, Copy)]
struct Rig<'a> {
    route: &'a str,
    delay: f64,
    drag: f64,
    beta: f64,
    share: f64,
    cosine: f64,
}
fn normal(route: &str) -> Rig<'_> {
    Rig {
        route,
        delay: 4.,
        drag: 0.15,
        beta: 0.75,
        share: 0.41,
        cosine: 0.9,
    }
}
fn lamp(t: f64) -> [f64; 2] {
    let y = t + 0.5;
    let p = (-0.4 * y).exp() / 5.;
    [
        y * y * p,
        ((4. / 15.) * t.powi(3) - 0.6 * t * t - 0.8 * t - 0.25) * p,
    ]
}
fn independent(z: Rig, n: usize) -> [f64; 5] {
    by_age(z, n, f64::INFINITY)
}
fn by_age(z: Rig, n: usize, cut: f64) -> [f64; 5] {
    let h = 1. / n as f64;
    let mix = |i: usize, left: f64, right: f64| {
        if i == 0 {
            left
        } else {
            left + z.beta * (right - left)
        }
    };
    let mut work = [0.; 2];
    let before = cut.min(z.delay);
    for j in 0..(before * n as f64).ceil() as usize {
        let width = h.min(before - j as f64 * h);
        let [b, c] = lamp(j as f64 * h + width / 2.);
        for (i, w) in work.iter_mut().enumerate() {
            *w += width * z.share * mix(i, b * b, c * c)
        }
    }
    let mut clock = [z.delay; 2];
    let mut x = 0.;
    let mut a = 0.;
    let keep = (-0.4 * h).exp();
    for j in 0..36 * n {
        if clock[0] >= cut && clock[1] >= cut {
            break;
        }
        let u = (j as f64 + 0.5) * h;
        let va = 0.5 * ((1. + 8. * u.powi(4) * (-2. * u).exp()).sqrt() - 1.);
        let f = va / std::f64::consts::SQRT_2;
        let end = keep * x + (1. - keep) * f;
        let hf = x + end - f;
        x = end;
        a += h * va;
        let incident = [f * f, mix(1, f * f, hf * hf)];
        for i in 0..2 {
            let power = if z.route == "twins" {
                incident[i]
            } else {
                incident[0] + incident[1]
            };
            let t = 2. * power / z.drag;
            let k = 2. / (1. + t + (1. + 6. * t + t * t).sqrt());
            let (step, attenuation) = match z.route {
                "pinned" => (h, 1.),
                "matched" => (h, k.sqrt()),
                "diverted" => (h, 0.),
                _ => (h / k, k),
            };
            let span = step.min((cut - clock[i]).max(0.));
            let [b, c] = lamp(clock[i] + span * 0.5);
            let drive = |l: f64, r: f64| {
                let primary = z.share.sqrt() * l;
                let reaction = (1. - z.share).sqrt() * attenuation * r;
                (primary - z.cosine * reaction).powi(2)
                    + (1. - z.cosine * z.cosine) * reaction * reaction
            };
            work[i] += span * mix(i, drive(b, f), drive(c, hf));
            clock[i] += step;
        }
    }
    [a, work[0], work[1], clock[0] - 36., clock[1] - 36.]
}

fn constant(t: &Tables) {
    let moving = t["ends"]
        .iter()
        .find(|r| r[0] == "shared" && r[1] == "512")
        .unwrap();
    let rows = &t["constant"];
    for (index, r) in rows.iter().enumerate() {
        let delay = get(r, 0);
        close(delay, (index + 1) as f64 / 4., 0.);
        close(get(r, 3), get(moving, 10), 2e-9);
        let q = Rig {
            delay,
            ..normal("matched")
        };
        let [_, b, c, ..] = independent(q, 256);
        close(b, get(r, 1), 2e-5);
        close(c, get(r, 2), 2e-5);
        let bound = |j| get(r, j) / get(r, 4);
        assert!(b > bound(5) && b < bound(6));
        assert!(c > bound(7) && c < bound(8));
        assert!(bound(9) < 1. && bound(10) > 1.);
        assert_eq!(r[9..], rows[0][9..]);
        if delay <= 5.5 {
            assert!(bound(8) <= bound(9))
        }
        if delay >= 5.5 {
            assert!(b >= bound(10))
        }
        if delay == 4. {
            assert!(bound(6) < 1.)
        }
        if delay == 7. {
            assert!(bound(7) > 1.)
        }
    }
    // The two outputs can use different extra delays downstream of
    // the same absorber. Reproduce the two marks with a stationary pair.
    assert!(get(&rows[15], 1) < 1. && get(&rows[27], 2) > 1.);
}

// Independent integrations of all four histories at the reported
// crossings. Times are laboratory checks. The observable is order.
fn race(t: &Tables) {
    let rows = &t["race"];
    let edge = |i: usize, j: usize| get(&rows[i], j) / get(&rows[i], 5);
    for (i, name) in ["moving", "delay", "left", "right", "at_10.5", "at_11.3125"]
        .iter()
        .enumerate()
    {
        assert_eq!(rows[i][0], *name);
    }
    let line = |delay| Rig {
        delay,
        ..normal("matched")
    };
    let inside = |i, j, x: f64| assert!((edge(i, j)..=edge(i, j + 1)).contains(&x));
    let shared = normal("shared");
    let base = independent(shared, 512);
    let early = by_age(shared, 512, 10.5);
    for k in 0..2 {
        let j = 2 * k + 1;
        assert!(edge(2, j + 1) < edge(0, j) && edge(0, j + 1) < edge(3, j));
        inside(0, j, base[k + 1]);
        inside(4, j, early[k + 1]);
        for l in 0..=8 {
            let d = edge(1, j) + (edge(1, j + 1) - edge(1, j)) * (l as f64 / 8.);
            let z = line(d);
            if l == 0 || l == 8 {
                inside(if l == 0 { 2 } else { 3 }, j, independent(z, 512)[k + 1]);
            }
            inside(5, j, by_age(z, 512, 11.3125)[k + 1]);
        }
    }
    assert!(edge(4, 1) > 0.9 && edge(4, 4) < 0.9 && edge(5, 2) < 0.9 && edge(5, 3) > 0.9);
    for r in &t["replica"] {
        let q = get(r, 1);
        inside(1, 1, get(r, 2));
        inside(1, 3, get(r, 3));
        for k in 0..2 {
            close(get(r, 4 + k), get(r, 6 + k), 2e-10);
            close(get(r, 4 + k), base[k + 1], 2e-6);
            for j in [8 + k, 10 + k] {
                if r[j] == "none" {
                    assert!(q > get(r, 4 + k));
                } else {
                    let z = if j < 10 { shared } else { line(get(r, k + 2)) };
                    let t = get(r, j);
                    let y = by_age(z, 256, t);
                    close(y[k + 1], q, 5e-5);
                }
            }
        }
        if q == 0.9 {
            assert!(get(r, 8) < get(r, 9) && get(r, 10) > get(r, 11))
        }
    }
}

fn shafts(t: &Tables) {
    for r in &t["turns"] {
        let total: f64 = [2, 3, 4, 9, 10, 11, 12, 13, 14, 15, 16]
            .map(|j| get(r, j))
            .iter()
            .sum();
        close(total, 4. + 2797. / 320. * (-0.4_f64).exp(), 9e-9);
        for j in [7, 8] {
            if r[j] != "none" {
                assert!(get(r, j) < get(r, 1))
            }
        }
    }
    for r in &t["wall"] {
        let (s, m, a, v, i) = (get(r, 1), get(r, 2), get(r, 3), get(r, 4), get(r, 5));
        close(2. * m, s + a, 3e-9);
        assert!(m > s && a > m && v.abs() < 1.);
        let k = (1. - v) / (1. + v);
        let g = if r[0] == "meter" { 0.30 } else { 0.15 };
        close(get(r, 6), k * k * i, 2e-9);
        close(get(r, 7), 0.5 * g * v * v / (1. + v), 2e-9);
        if r[0] != "massive" {
            let restore = if r[0] == "elastic" {
                0.04 * (m - s - 2.)
            } else {
                0.
            };
            close(2. * k * i, v * g + restore, 3e-9)
        }
    }
    let mut checks = 0;
    for r in &t["ends"] {
        assert!(get(r, 14) < 3e-7);
        if r[1] != "512" {
            continue;
        }
        let mut z = normal(&r[0]);
        match &r[0][..] {
            "shared" | "pinned" | "matched" | "twins" | "diverted" => {}
            "soft" => z.drag = 0.05,
            "stiff" => z.drag = 0.5,
            "meter" => z.drag = 0.30,
            "direct" => z.beta = 0.,
            "positive" | "negative" => {
                z.delay = 7.;
                z.share = 0.33;
                z.drag = 0.035;
                if r[0] == "negative" {
                    z.cosine = -0.9
                }
            }
            _ => continue,
        }
        let y = independent(z, 2048);
        for (v, j) in y.into_iter().zip([2, 3, 4, 8, 9]) {
            close(v, get(r, j), 1e-6)
        }
        checks += 1;
    }
    assert_eq!(checks, 11);
    let mut histogram = [0; 4];
    let mut worst: f64 = 0.;
    let mut minimum: f64 = 1.;
    for r in &t["map"] {
        let s = Rig {
            drag: get(r, 0),
            beta: get(r, 1),
            ..normal("shared")
        };
        let b = get(r, 2);
        let c = get(r, 3);
        let margin = (b - 1.).abs().min((c - 1.).abs());
        minimum = minimum.min(margin);
        let [_, x, y, ..] = independent(s, if margin < 0.002 { 1024 } else { 128 });
        worst = worst.max((x - b).abs()).max((y - c).abs());
        assert_eq!((x > 1., y > 1.), (b > 1., c > 1.));
        histogram[usize::from(x > 1.) * 2 + usize::from(y > 1.)] += 1;
    }
    println!("{} points. [neither, C, B, both] {histogram:?}, tightest margin {minimum:.3e}, max discrepancy {worst:.3e}",t["map"].len());
    assert_eq!(histogram, [505, 280, 0, 176]);
    assert!(worst < 0.0002);
    for r in &t["projection"] {
        let z = Rig {
            delay: 7.,
            drag: 0.035,
            share: 0.33,
            cosine: get(r, 1),
            ..normal(&r[0])
        };
        let y = independent(z, 128);
        for (v, j) in y.into_iter().zip([2, 3, 4, 5, 6]) {
            close(v, get(r, j), 0.0002)
        }
    }
    for r in &t["corners"] {
        let z = Rig {
            route: &r[0],
            delay: get(r, 1),
            drag: get(r, 2),
            beta: get(r, 3),
            share: get(r, 4),
            cosine: get(r, 5),
        };
        let y = independent(z, 128);
        let cert = t["bounds"]
            .iter()
            .find(|a| a[0] == "Box" && a[1] == r[0] && a[2] == "512")
            .unwrap();
        for j in 0..3 {
            close(y[j], get(r, j + 6), 0.0001);
            let m = y[j] * get(cert, 3);
            assert!(m > get(cert, 6 + 2 * j) && m < get(cert, 7 + 2 * j))
        }
    }
    for r in &t["response"] {
        assert!(get(r, 8) >= 0. && get(r, 8) <= get(r, 7) + 1e-9);
        if r[0] == "matched" {
            close(get(r, 8), get(r, 7) * get(r, 1), 2e-9);
            close(get(r, 4), 1.051615892, 1e-8)
        }
        if r[0] == "added" {
            let d = get(r, 1);
            close(get(r, 8), get(r, 7) * d / (d + 0.15), 2e-9)
        }
    }
}

fn arms(t: &Tables) {
    for r in &t["pinned"] {
        close(get(r, 2), get(r, 3), 1e-9);
        close(get(r, 4), get(r, 5), 1e-9);
    }
    for r in &t["lengths"] {
        assert!(get(r, 11).abs() < 1e-7);
        if r[0] != "unequal" {
            close(get(r, 3) - get(r, 2), PI / 3., 1e-9)
        }
    }
    for r in &t["responses"] {
        let a = get(r, 2);
        close(a, get(r, 4) - get(r, 3), 3e-9);
        close(
            get(r, 11) + get(r, 12) + get(r, 13),
            1.5 * PI / 2_f64.ln(),
            2e-8,
        )
    }
    // Reconstruct the two launch ages directly from receiver time,
    // without the analytic primitive in the solver.
    for r in &t["drag"] {
        let drag = get(r, 0);
        let field = |s: f64| {
            let p = 0.75 * 2_f64.powf(-s / PI);
            let z = 2. * p / drag;
            let k = 2. / (1. + z + (1. + 6. * z + z * z).sqrt());
            (k, k * p.sqrt())
        };
        let mut u = [0.; 2];
        let mut sum = [0.; 2];
        for j in 0..(128 + 1) * 256 {
            let pre = j < 256;
            let h = if pre { PI / (3. * 256.) } else { 1. / 256. };
            let mut mid = [0.; 2];
            let mut a = [0.; 2];
            for i in 0..=usize::from(!pre) {
                mid[i] = u[i] + 0.5 * h * field(u[i]).0;
                let (k, v) = field(mid[i]);
                u[i] += k * h;
                a[i] = v
            }
            if !pre {
                for (j, m) in [2., 1.].into_iter().enumerate() {
                    sum[j] += 2. * h * a[0] * a[1] * (m * (mid[0] - mid[1])).cos()
                }
            }
        }
        close(get(r, 4), sum[0], 1e-5);
        close(get(r, 5), sum[1], 1e-5);
    }
}

fn reports(t: &Tables) {
    for r in &t["ports"] {
        assert_eq!(
            r[4],
            if get(r, 2) > get(r, 3) {
                "left"
            } else {
                "right"
            }
        );
    }
    let n = |s: &str| if s == "none" { 0 } else { s.split(' ').count() };
    for r in &t["delivery"] {
        let locked = r[1] == "locked";
        let bare = locked || r[1] == "diverted";
        let cert = t["bounds"]
            .iter()
            .find(|a| {
                a[0].eq_ignore_ascii_case(&r[0])
                    && a[1] == if bare { "shared" } else { r[1].as_str() }
                    && a[2] == "512"
            })
            .unwrap();
        let scale = cert[3].parse::<i128>().unwrap();
        let ticks = |j: usize| {
            let (lo, hi) = (
                cert[j].parse::<i128>().unwrap(),
                cert[j + 1].parse::<i128>().unwrap(),
            );
            assert!(lo >= 0 && lo <= hi && lo / scale == hi / scale && lo % scale > 0);
            (lo / scale) as usize
        };
        let one = if locked { 0 } else { ticks(6) };
        let two = ticks(if bare { 12 } else { 8 });
        let three = ticks(if bare { 12 } else { 10 });
        assert_eq!(
            [one, two, three],
            [3, 4, 5].map(|j| r[j].parse::<usize>().unwrap())
        );
        let turns = one + two + three;
        assert_eq!(n(&r[6]), turns);
        let count = match r[2].as_str() {
            "faithful" => turns,
            "drop" => turns.saturating_sub(1),
            "repeat" => 2 * turns,
            _ => unreachable!(),
        };
        assert_eq!(n(&r[7]), count);
        let reply = if count == 0 {
            "none".into()
        } else {
            format!("original{}", " duplicate".repeat(count - 1))
        };
        assert_eq!(reply, r[8])
    }
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert!(
        args.len() <= 1,
        "supply one fresh measurement directory or no arguments"
    );
    let tables = collect(Path::new("docs/crease"), args.first().map(Path::new));
    light(&tables);
    arms(&tables);
    shafts(&tables);
    constant(&tables);
    race(&tables);
    reports(&tables);
    println!("Checked optical pairs, feedback, arm motion, receiving loads, fixed delays, races, corner trials and physical receipts.");
}
