use super::{case, close, sign, table, Row, MARK, Q};
use std::collections::BTreeSet;

fn band(x: f64, r: f64) -> i8 {
    let (a, b) = (sign(x - r), sign(x + r));
    if a == b {
        a
    } else {
        9
    }
}

fn radii(d: f64, compliance: f64) -> f64 {
    (2. * (d * (1. + 1e-8) + 1e-30) * compliance).sqrt() + 1e-14
}

fn box_test(r: &Row) -> bool {
    if r.is("lo", "") {
        return false;
    }
    assert_eq!((r.u("B_slides"), r.u("C_slides")), (0, 0));
    let ends = [r.f("lo"), r.f("hi")];
    let h = 1. / (64 * r.u("q")) as f64;
    let z = if r.is("case", "absent") { 0. } else { 8. };
    let attached = matches!(r.s("case"), "attached" | "direct" | "silent");
    let mut positive = true;
    for j in 0..2 {
        let (m, f, k, x, v, port, key) = if j == 0 {
            (
                [0.5, 0.5, 0.125],
                [MARK; 2],
                [[18., -2.], [-2., 3.]],
                [r.f("Bx"), r.f("By")],
                r.f("Bv"),
                [0., z, 4.],
                "margin_B_box",
            )
        } else {
            (
                [1., 0.125, 0.03125],
                [6. * MARK, 4. * MARK],
                [[0.1875, -0.125], [-0.125, 0.375]],
                [r.f("Cx"), r.f("Cy")],
                r.f("Cv"),
                [if attached { 8. } else { 0. }, 0., 4.],
                "margin_C_box",
            )
        };
        assert!(v >= ends[0] && v <= ends[1]);
        let mass = m.iter().sum::<f64>();
        let mut slack = f64::INFINITY;
        for s in ends {
            for a in ends {
                for b in ends {
                    for c in ends {
                        let charge = port[0] * a + port[1] * b + port[2] * c;
                        let next = (2. * mass * s + h * charge)
                            / (2. * mass + h * port.iter().sum::<f64>());
                        assert!(next >= ends[0] - 1e-17 && next <= ends[1] + 1e-17);
                        for i in 0..2 {
                            let load = k[i][0] * x[0] + k[i][1] * x[1];
                            let force =
                                port[i] * ([a, b][i] - next) / 2. - m[i] * (next - s) / h - load;
                            slack = slack.min(f[i] - force.abs());
                        }
                    }
                }
            }
        }
        close(r.f(key), slack - 1e-14, 1e-14);
        positive &= slack > 1e-14;
    }
    positive
}

fn future() {
    let runs = table("runs");
    let mut done = BTreeSet::new();
    for r in table("future") {
        let name = r.s("case");
        let q = r.u("q");
        let origin = case(&runs, q, name);
        let joint = box_test(&r);
        let locked = joint || (!r.is("margin_C", "") && r.f("margin_C") > 0.);
        assert_eq!(locked, r.u("locked_C") == 1);
        if locked {
            assert_eq!(r.u("C_slides"), 0)
        }
        let mut decided = locked;
        if name == "only" {
            assert!(r.is("D", "") && r.u("t") >= origin.u("B_blank") + 512 * q);
            let [x, y] = [r.f("Cx"), r.f("Cy")];
            let acc = 4. * r.f("Cv").abs() / (2. * 1.15625 + 4. / (64 * q) as f64);
            let margin = (6. * MARK - (0.1875 * x - 0.125 * y).abs() - acc)
                .min(4. * MARK - (0.375 * y - 0.125 * x).abs() - 0.125 * acc);
            close(margin - 1e-14, r.f("margin_C"), 1e-18)
        } else {
            let d = r.f("D");
            assert!(d >= r.f("field") && r.f("field") >= 0.);
            for (key, center, code, factor) in [
                ("radius_B", r.f("center_B"), "B_band", 3. / 50.),
                ("radius_C", r.f("center_C"), "C_band", 48. / 7.),
                (
                    "radius_gap",
                    r.f("center_C") - r.f("center_R"),
                    "gap_band",
                    40. / 7.,
                ),
            ] {
                let size = radii(d, factor);
                close(size, r.f(key), 2e-16);
                assert_eq!(r.i(code), band(center, size));
            }
            decided = (locked || r.i("C_band") != 9 && r.i("gap_band") != 9)
                && (joint || r.i("B_band") != 9);
        }
        assert_eq!(r.u("decided") == 1, decided);
        if decided {
            done.insert((name.to_owned(), q));
            assert_eq!(sign(r.f("Cx")), sign(origin.f("C_end")));
            assert_eq!(sign(r.f("Cx") - r.f("Cy")), sign(origin.f("C_gap")));
            if name != "only" {
                assert_eq!(sign(r.f("Bx")), sign(origin.f("B_end")))
            }
        }
    }
    assert_eq!(done.len(), 87);
    let mut complete = BTreeSet::new();
    let turns = table("round");
    for r in table("bounds") {
        let q = r.u("q");
        let n = r.s("case");
        let main = case(&turns, q, n);
        let lock = !r.is("margin_C", "") && r.f("margin_C") > 0.;
        assert!(r.u("end") >= 64 * 64 * q);
        for (k, center, factor, b) in [
            ("radius_x", "z", 48. / 7., "x_band"),
            ("radius_g", "center", 40. / 7., "g_band"),
        ] {
            let radius = radii(r.f("D"), factor);
            close(radius, r.f(k), 2e-16);
            assert_eq!(band(r.f(center), radius), r.i(b))
        }
        let pass = lock || r.i("x_band") != 9 && r.i("g_band") != 9;
        assert_eq!(r.u("decided") == 1, pass);
        if lock {
            assert_eq!(r.u("sliding"), 0)
        }
        if pass {
            assert!(complete.insert((q, n.to_owned())));
            assert_eq!(sign(r.f("x")), sign(main.f("C")));
            assert_eq!(sign(r.f("x") - r.f("y")), sign(main.f("gap")));
        }
    }
    assert_eq!(complete.len(), 70);
    println!(
        "87 terminal tests and 70 return tests · checked radii, signs and no-slip box vertices"
    )
}

pub fn check() {
    let runs = table("runs");
    let turns = table("round");
    for r in table("costs") {
        let e = r.f("initial_E");
        let p = r.f("initial_P");
        close(
            e,
            if r.is("case", "balanced") { 1. } else { 0.5 } * r.f("speed").powi(2),
            1e-20,
        );
        close(
            p,
            if r.is("case", "balanced") {
                0.
            } else {
                r.f("speed")
            },
            1e-18,
        );
        let loss = ["dry", "slip", "numerical", "removed"].map(|k| r.f(k));
        assert!(loss.iter().all(|&x| x >= 0.) && r.f("field") <= r.f("end_E") + 1e-20);
        close(e, r.f("end_E") + loss.iter().sum::<f64>(), 5e-19);
        close(p, r.f("end_P") + r.f("diverted"), 5e-16);
        assert!(r.f("force") < 1e-16 && r.f("local") < 1e-19)
    }
    for r in table("boost") {
        assert_eq!(r.u("disagreement"), 0);
        for k in [
            "error_x",
            "error_v",
            "error_origin",
            "error_slip",
            "error_dry",
            "error_numerical",
        ] {
            assert!(r.f(k) < 1e-12)
        }
        if !r.is("choice", "common") {
            r.near(&format!("delta_{}", r.s("choice")), 0.)
        }
    }
    for q in Q {
        let t = case(&runs, q, "cut");
        assert_eq!((t.u("release"), t.u("lift")), (172 * q, 180 * q));
        assert_eq!(
            (
                t.u("sent"),
                t.u("terminal"),
                t.u("arrival"),
                t.u("received")
            ),
            (168 * q + 1, 680 * q + 1, 680 * q + 1, 0)
        );
        assert_eq!(
            (t.u("B_entries"), t.u("C_entries"), t.u("C_blank")),
            (1, 1, 0)
        );
        for (n, x) in [
            ("cut", -1),
            ("only", -1),
            ("omit", 0),
            ("reverse", 1),
            ("split", 0),
            ("absent", -1),
            ("balanced", -1),
            ("direct", 0),
        ] {
            let c = case(&runs, q, n);
            assert_eq!(sign(c.f("C_end")), x, "{n} at q={q}");
            if x == 0 {
                assert_eq!(c.u("C_first"), 0)
            }
        }
        let a = case(&turns, q, "round");
        let b = case(&turns, q, "no_return");
        let t0 = 680 * q + 1;
        let t2 = t0 + 1024 * q;
        assert_eq!(
            (a.u("return_C"), a.u("B_changes"), a.u("wave_changes")),
            (t0, t0 + 512 * q, t2)
        );
        assert!(
            a.u("first_C") < t2
                && t2 <= a.u("gap_changes")
                && a.u("gap_changes") < a.u("first_gap")
        );
        assert_eq!(a.u("first_gap"), a.u("sign_changes"));
        assert_eq!(a.f("pre_low"), b.f("pre_low"));
        assert!(a.f("pre_low") > -MARK && a.f("gap") < -MARK && b.f("C") < -MARK);
        for n in [
            "no_return",
            "negative_return",
            "bridge",
            "two_lines",
            "line_alone",
            "no_retreat",
        ] {
            assert_eq!(case(&turns, q, n).u("first_gap"), 0);
        }
        close(case(&turns, q, "opposite").f("gap"), -a.f("gap"), 1e-17);
        let muted = case(&turns, q, "quiet_line");
        assert!(muted.f("gap") < -MARK && muted.u("first_gap") < t2);
        assert!(case(&turns, q, "drop").u("first_gap") > t2);
    }
    for r in turns {
        assert!(r.f("dE").abs() < 1e-18 && r.f("dP").abs() < 1e-15)
    }
    future()
}
