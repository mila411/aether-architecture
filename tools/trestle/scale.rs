//! A one-coordinate calculation with the other slider held by friction.
use super::{close, one, sign, table, MARK, Q};

pub fn check() {
    let traces = table("scale");
    let twins = table("twins");
    for r in &twins {
        assert!(r.f("p_error") < 1e-16 && r.f("e_error") < 1e-20);
        let u = if r.is("charge", "rise") { 17. } else { -19. } / 8388608.;
        let p = if r.is("charge", "rise") {
            0.
        } else {
            1.125 * MARK
        };
        close(
            r.f("paid"),
            45. * u * u + 0.5 * p * p * (1.5 + r.f("k")),
            1e-22,
        );
        if r.f("k") != 1. {
            assert!(r.f("max_gap") > 0.);
        }
    }
    for q in Q {
        let h = 1. / (64 * q) as f64;
        for name in ["rise", "fall"] {
            let r = one(&twins, |r| {
                r.u("q") == q && r.is("charge", name) && r.f("k") == 1.
            });
            assert_eq!(r.u("held"), 1);
            for k in [
                "max_gap",
                "max_dry",
                "max_speed",
                "sign_conflicts",
                "first_shift",
            ] {
                assert_eq!(r.f(k), 0.)
            }
            let (p, u, f) = if name == "rise" {
                (0., 17., MARK)
            } else {
                (1.125 * MARK, -19., 2. * MARK)
            };
            let (mut w, mut x, y) = (10. * u / 8388608., p, -p);
            let mut dry = 0.;
            let mut error = 0.;
            let (mut mark, mut blank, mut last) = (None, None, 0);
            let mut rows = traces
                .iter()
                .filter(|a| a.is("charge", name) && a.f("k") == 1.);
            for i in 0..=6 * 64 * q {
                if i != 0 {
                    let p = 0.9 * w - h * (9. * x - y) / 8.;
                    let dw = (p - p.clamp(-h * f, h * f)) / (0.9 + h * h * 9. / 16.);
                    let reaction = (p - (0.9 + h * h * 9. / 16.) * dw) / h;
                    assert!((10. * y / 9. + reaction / 9.).abs() < f);
                    error += 0.45 * (w - dw).powi(2);
                    w = dw;
                    x += h * w;
                    dry += h * f * w.abs();
                }
                if w != 0. {
                    last = i
                }
                if sign(x - y) != 0 {
                    mark.get_or_insert(i);
                } else if mark.is_some() {
                    blank.get_or_insert(i);
                }
                if q == 4 {
                    let a = rows.next().unwrap();
                    assert_eq!(a.u("t"), i);
                    for (key, value) in [
                        ("hand", x),
                        ("scale", y),
                        ("other_hand", -y),
                        ("other_scale", -x),
                        ("gap", x - y),
                        ("relative_speed", w),
                        ("foot", (p - x) / 10.),
                        ("other_foot", (x - p) / 10.),
                    ] {
                        a.near(key, value);
                    }
                    for (k, l) in [
                        ("gap", "other_gap"),
                        ("relative_speed", "other_speed"),
                        ("dry", "other_dry"),
                    ] {
                        assert_eq!(a.f(k), a.f(l))
                    }
                    close(a.f("dry"), dry, 1e-20)
                }
            }
            if q == 4 {
                assert!(rows.next().is_none())
            }
            for j in [1, 2] {
                assert_eq!(r.u(&format!("mark_{j}")), mark.unwrap());
                assert_eq!(r.u(&format!("blank_{j}")), blank.unwrap());
                assert_eq!(r.u(&format!("stop_{j}")), last);
                r.near(&format!("end_{j}"), x - y);
            }
            close(r.f("numerical"), error, 1e-20);
            close(r.f("dry"), dry, 1e-20);
            assert!(x.abs() < MARK && w == 0.);
            r.near("hand_1", x);
            r.near("hand_2", p);
            let asym = one(&twins, |r| {
                r.u("q") == q && r.is("charge", name) && r.f("k") == 1.05
            });
            if q == 4 {
                let rows = traces
                    .iter()
                    .filter(|a| a.is("charge", name) && a.f("k") == 1.05);
                let mut changes = 0;
                for a in rows {
                    for (first, second, gap) in [
                        ("hand", "scale", "gap"),
                        ("other_hand", "other_scale", "other_gap"),
                    ] {
                        a.near(gap, a.f(first) - a.f(second));
                    }
                    changes += usize::from(sign(a.f("gap")) != sign(a.f("other_gap")));
                }
                assert_eq!(changes, asym.u("sign_conflicts"));
                assert_eq!(changes, if name == "rise" { 38 } else { 2 });
            }
        }
    }
    println!("Two independent scalar histories on seven meshes, with asymmetric controls")
}

// In the symmetric instrument both relative displacements are the
// same. Integrate one slider and one foot using the recorded incident
// wave. This check covers the dense interval before any echo.
pub fn common() {
    let rows = table("common");
    let grid = table("pairs");
    let times = table("hidden");
    let mut count = 0;
    for r in &rows {
        assert!(r.f("dE").abs() < 1e-15 && r.f("dP").abs() < 1e-12);
        if r.s("case").starts_with("tilt") {
            assert!(r.f("gap_max") > 0.);
            continue;
        }
        assert_eq!(r.f("gap_max"), 0.);
        assert_eq!(r.f("rate_max"), 0.);
        assert_eq!(r.f("x"), r.f("y"));
        if !matches!(r.s("proof"), "apart" | "open") {
            assert!(r.f("slack") > 0.)
        }
        if r.u("q") != 4 {
            continue;
        }
        let name = r.s("case");
        let past = r.s("past");
        if matches!(name, "level" | "level_cut") {
            let a = one(&grid, |s| {
                s.is("past", past)
                    && s.is("route", if name == "level" { "round" } else { "cut" })
                    && s.f("mass") == 0.03125
                    && s.f("drag") == 0.75
            });
            a.near("x64", r.f("x64"));
            assert_eq!(a.u("first"), r.u("first"))
        }
        let m = 1. / 32.;
        let h = 1. / 256.;
        let d = 3. * m + 2. * h;
        let mut first = 0;
        let mut blank = 0;
        let mut x = 0.;
        let (mut v, mut u, mut p) = (0., 0., 0.);
        let dense = times.iter().filter(|s| {
            s.is("case", name) && s.is("past", past) && (2700..=3150).contains(&s.u("t"))
        });
        for (j, s) in dense.enumerate() {
            let i = j + 2700;
            assert_eq!(i, s.u("t"));
            let impulse = m * (2. * v + u) + h * 4. * s.f("incident");
            let load = m * (v - impulse / d) - h * x / 16.;
            let cap = h * 0.75 * MARK;
            let w = (load - load.clamp(-cap, cap)) / (m - 2. * m * m / d + h * h / 32.);
            u = (impulse - 2. * m * w) / d;
            v = w + u;
            x += h * w;
            p += h * u;
            s.near("p", p);
            s.near("x", x);
            s.near("y", x);
            assert_eq!(s.f("gap"), 0.);
            if sign(x) != 0 && first == 0 {
                first = i
            }
            if sign(x) == 0 && first != 0 && blank == 0 {
                blank = i
            }
            count += 1;
        }
        assert_eq!(r.u("first"), first);
        assert_eq!(r.u("blank"), blank);
    }
    assert_eq!(count, 8 * 451);
    for q in Q {
        let get = |n: &str, h: &str| {
            one(&rows, |r| {
                r.u("q") == q && r.is("case", n) && r.is("past", h)
            })
        };
        let all = get("level_cut", "bare");
        let only = get("level_only", "bare");
        let omit = get("level_omit", "bare");
        assert_eq!(
            (all.u("entries"), only.u("entries"), omit.u("entries")),
            (1, 1, 0)
        );
        assert!(all.u("blank") > all.u("first") && only.u("blank") == 0 && omit.u("first") == 0);
        assert_eq!(
            (sign(all.f("x")), sign(only.f("x")), sign(omit.f("x"))),
            (0, -1, 0)
        );
        assert!(only.is("proof", "quiet"));
        if q == 4 {
            assert!(all.is("proof", "box") && omit.is("proof", "box"))
        }
        let b = get("level", "bare");
        let l = get("level", "late");
        assert!(b.f("x") < -MARK && b.u("blank") == 0 && l.u("first") == 0);
        for n in ["live", "once"] {
            let a = get("level", n);
            assert!(a.u("entries") > 1 && a.u("blank") != 0);
        }
    }
    println!("Reconstructed {count} common motion samples · three histories at zero separation")
}
