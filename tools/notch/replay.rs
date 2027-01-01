//! Physical replay at the original rate, including event dates.
use super::{bench::Bench, close, near, prepare, visit, Row};
fn follow(x: &mut Bench, t: usize) {
    assert!(t >= x.time && t <= 4096);
    while x.time < t {
        x.step();
    }
}
fn array(x: &Bench) -> [f64; 4] {
    [x.f(), x.speed(), x.x(), x.p()]
}

pub fn pairs() {
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut u = Vec::new();
    let mut v = Vec::new();
    let mut flips = 0;
    visit("states", |r| {
        let site = r.u("site");
        assert_eq!(site * 2, a.len());
        a.extend([r.f("q_a"), r.f("p_a")]);
        b.extend([r.f("q_b"), r.f("p_b")]);
        let (l, m) = (r.f("final_p_a"), r.f("final_p_b"));
        u.extend([r.f("final_q"), l]);
        v.extend([r.f("final_q"), m]);
        assert_eq!(l.abs(), m.abs());
        if l != m {
            assert!(
                (49..85).contains(&site)
                    || (124..160).contains(&site)
                    || (199..235).contains(&site)
            );
            flips += 1;
        }
    });
    assert_eq!(flips, 61);
    let (d, prior) = prepare::scene("past", "record");
    for (j, k) in a.iter().zip(&prior) {
        near(*j, *k);
    }
    for z in [&mut a, &mut b, &mut u, &mut v] {
        z.extend([0., 0.]);
    }
    let mut x = Bench::new(d, &a);
    let mut y = Bench::new(d, &b);
    assert!(x.ink() < 0.28125 && y.ink() < 0.28125 && x.x().abs() < 0.75 && y.x().abs() < 0.75);
    visit("witness", |r| {
        for (z, key) in [(&mut x, "a"), (&mut y, "b")] {
            follow(z, r.u("tick"));
            for (s, f) in ["f", "v", "x", "p"].into_iter().zip(array(z)) {
                near(r.f(&format!("{s}_{key}")), f);
            }
            assert_eq!(z.ridges, r.u(&format!("ridges_{key}")));
            assert_eq!(z.first, r.i(&format!("first_{key}")));
            near(z.work(), r.f(&format!("work_{key}")));
        }
    });
    assert_eq!((x.first, x.first_ridge), (370, 1049));
    assert!(x.max_work() > 0.7 && y.max_work() < 0.18 && y.swept < 0.984);
    let mut worst = 0.0_f64;
    for (bench, end) in [(x, u), (y, v)] {
        assert_eq!(bench.time, 4096);
        for (p, q) in bench.vector().into_iter().zip(end) {
            near(p, q);
            worst = worst.max((p - q).abs());
        }
    }
    println!("Two counterhistories in physical coordinates, largest final residual {worst:.3e}");
}

fn check_row(r: Row<'_>, x: &Bench) {
    near(x.f(), r.f("f"));
    near(x.speed(), r.f("v"));
    near(x.x(), r.f("x"));
    near(x.p(), r.f("p"));
    near(x.work(), r.f("work"));
    near(x.ink(), r.f("ink"));
    near(x.peak, r.f("peak"));
    near(x.swept, r.f("swept"));
    assert_eq!(x.ridges, r.u("crossings"));
}
pub fn tracks() {
    let mut current = None;
    let mut label = String::new();
    let mut seen = 0;
    visit("passage", |r| {
        if r.u("tick") == 0 {
            let (d, z) = prepare::scene(r.s("scene"), r.s("load"));
            current = Some(Bench::new(d, &z));
            label = format!("{}-{}", r.s("scene"), r.s("load"));
            seen += 1;
        }
        let x = current.as_mut().unwrap();
        assert_eq!(label, format!("{}-{}", r.s("scene"), r.s("load")));
        follow(x, r.u("tick"));
        check_row(r, x);
        if x.time == 4096 {
            let mut found = 0;
            visit("resolution", |e| {
                if e.s("scene") == r.s("scene")
                    && e.s("load") == r.s("load")
                    && e.s("source") != "opposite"
                    && e.s("ends") == "Turned"
                    && e.u("rate") == 32
                    && !e.yes("probe")
                    && !e.yes("inside")
                {
                    found += 1;
                    assert_eq!(x.first, e.i("first"));
                    assert_eq!(x.first_ridge, e.i("first_ridge"));
                    near(x.max_work(), e.f("max_work"));
                }
            });
            assert_eq!(found, 1);
        }
    });
    assert_eq!(seen, 30);
}
pub fn outputs() {
    let mut engines = None;
    let mut seen = 0;
    let mut base = 0.;
    visit("relay", |r| {
        if r.u("tick") == 0 {
            let (d, z) = prepare::relay(r.u("seed") as u64, r.s("source"), false);
            let a = Bench::new(d, &z);
            base = a.output();
            let b = Bench::new(super::bench::Apparatus { plain: true, ..d }, &z);
            engines = Some((a, b));
            seen += 1;
        }
        let (x, y) = engines.as_mut().unwrap();
        follow(x, r.u("tick"));
        follow(y, r.u("tick"));
        near(x.f(), r.f("f"));
        near(x.x(), r.f("x"));
        near(x.p(), r.f("p"));
        near(x.z(), r.f("z"));
        near(x.s(), r.f("s"));
        near(x.output() - base, r.f("gain"));
        near(x.ink(), r.f("ink"));
        near(y.z(), r.f("plain_z"));
        near(y.f(), r.f("plain_f"));
        near(y.output() - base, r.f("plain_gain"));
        close(0.5 * r.f("v").powi(2), r.f("kinetic"), 2e-11);
        assert_eq!(x.ridges, r.u("crossings"));
    });
    assert_eq!(seen, 3);
}
