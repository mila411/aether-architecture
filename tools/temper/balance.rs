//! The two-end experiment was predicted from static strain.
//! Re-evaluate the predictions without reading the solver or fitting thresholds.
use super::{close, one, table, Row, KICK, Q};

fn balance() {
    let rows = table("balance");
    let mut touched = 0;
    for group in rows.chunks(3) {
        touched += 1;
        let a = &group[0];
        let ends = [a.f("a"), a.f("c")];
        let energy = [
            10. * ends[0].powi(2),
            (KICK * a.f("prior")).powi(2) / 2.,
            10. * ends[1].powi(2),
        ];
        let i = 2. * (ends[1] - ends[0]);
        let d = if a.is("design", "far") { 4.5 } else { 3. };
        let b = i / d;
        let floor = i * b / 2.;
        let mut total = a.f("lines");
        let mut cost = 0.;
        for (n, x) in group.iter().enumerate() {
            assert_eq!(x.u("head"), n);
            for k in [
                "design", "a", "c", "q", "prior", "time", "lines", "energy", "floor",
            ] {
                assert_eq!(x.s(k), a.s(k))
            }
            for k in ["d_mech", "d_heat", "d_line", "d_strain"] {
                assert!(x.f(k).abs() < 2e-9)
            }
            close(x.f("invariant"), i, 1e-12);
            close(x.f("floor"), floor, 1e-12);
            close(x.f("y") - x.f("e"), x.f("p"), 0.);
            assert_eq!(x.i("slide"), -1);
            let u = (x.f("y").powi(2) + x.f("v").powi(2) + 4. * x.f("e").powi(2)) * 0.5;
            let h = x.f("flow") + x.f("dry") + x.f("drag");
            close(h, x.f("heat"), 1e-9);
            close(h + u + x.f("numerical") - energy[n], x.f("work"), 1e-9);
            total += u;
            cost += x.f("numerical") + x.f("heat");
            let gap = x.f("energy") - floor + 1e-9 * (1. + x.f("energy"));
            close(x.f("radius").powi(2), 2. * gap, 1e-10);
            close(x.f("p_radius").powi(2), 2.5 * gap, 1e-10);
            if a.is("design", "sealed") {
                assert!(x.is("limit", ""));
                if n != 1 {
                    close(x.f("p"), 5. * ends[n / 2], 1e-10)
                }
                if a.i("prior") == 0 && n == 1 {
                    assert_eq!(x.u("entries"), 0)
                }
            } else {
                let centre = [-b / 2., b, b / 2.][n];
                close(x.f("limit"), centre, 1e-12);
                for k in ["y", "p"] {
                    assert_eq!(band(x.f(k)), band(centre));
                    assert!((x.f(k) - centre).abs() <= x.f("p_radius"));
                }
            }
        }
        close(total, a.f("energy"), 1e-12);
        close(total + cost, energy.iter().sum(), 2e-9);
    }
    assert_eq!(touched, 324 * 3);
    for (design, expect) in [
        ("near", [9, 15, 27]),
        ("skew", [9, 9, 27]),
        ("far", [9, 9, 23]),
    ] {
        for (i, time) in [128, 1024, 4096].into_iter().enumerate() {
            for q in [2, 4, 16] {
                let mut pairs = 0;
                let mut count = 0;
                for trio in rows.chunks(3).filter(|t| {
                    t[0].is("design", design) && t[0].u("q") == q && t[0].u("time") == time
                }) {
                    pairs += 1;
                    if trio
                        .iter()
                        .all(|r| (1. - r.f("limit").abs()).abs() > r.f("p_radius"))
                    {
                        count += 1
                    }
                }
                assert_eq!(pairs, 27);
                if q == 16 {
                    assert_eq!(count, expect[i])
                }
                if time == 4096 && q < 16 {
                    assert_eq!(count, 27)
                }
            }
        }
    }
    let centre = |design: &str| {
        one(&rows, |x| {
            x.is("design", design)
                && x.u("head") == 1
                && x.i("a") == -1
                && x.i("c") == 1
                && x.i("prior") == 0
                && x.u("q") == 16
                && x.u("time") == 4096
        })
    };
    let near = centre("near");
    let far = centre("far");
    assert_eq!(near.f("peak"), far.f("peak"));
    assert_eq!(near.u("first") + 3072, far.u("first"));
    assert_eq!(near.i("loss"), -1);
    assert_eq!(far.u("loss"), 15006);
    println!("Two ends · 27 inputs × 4 designs × 3 meshes · all 972 checkpoints balanced");
}
fn band(x: f64) -> i64 {
    i64::from(x >= 1.) - i64::from(x <= -1.)
}

fn scale() {
    let cases = table("unwind");
    let levels = table("scale");
    for group in levels.chunks(81) {
        let q = group[0].u("q");
        let item = one(&cases, |x| {
            x.u("q") == q && x.is("mode", "full") && x.u("held") == 0 && x.u("time") == 28
        });
        let delay = 256 * q as i64;
        for (j, x) in group.iter().enumerate() {
            assert_eq!(x.u("q"), q);
            close(x.f("level"), (j + 160) as f64 / 200., 0.);
            let cut = x.i("cut");
            let loss = x.i("a_loss");
            for (key, back) in [("y_sent", "b_back"), ("p_sent", "p_back")] {
                if x.i(back) > 0 {
                    assert_eq!(x.i(key), x.i(back) - delay)
                }
            }
            let matches = x.i("a_first") < cut
                && x.i("a_first") >= 0
                && loss > cut
                && x.i("h_loss") == -1
                && x.i("h_entries") == 1
                && x.i("h_p_entries") == 1
                && ["b_loss", "p_loss"]
                    .iter()
                    .all(|s| (0..cut).contains(&x.i(s)))
                && ["b_opposite", "p_opposite"].iter().all(|s| x.i(s) == -1)
                && ["y_sent", "p_sent"]
                    .iter()
                    .all(|s| x.i(s) > cut && x.i(s) < loss);
            assert_eq!(matches, x.u("match_case") == 1);
            if j == 40 {
                assert_eq!(x.i("late_input"), loss + delay + 1);
                for (date, base) in [("late_y", "b_back"), ("late_p", "b_p_back")] {
                    assert_eq!(x.i(date), item.i(base));
                    assert!(x.i(date) < x.i("late_input"));
                }
            } else {
                assert_eq!(x.i("late_input"), -1)
            }
        }
    }
    let common: Vec<_> = (0..81)
        .filter(|&i| levels.chunks(81).all(|t| t[i].u("match_case") == 1))
        .collect();
    assert_eq!(common, (17..=48).collect::<Vec<_>>());
    println!("Shared levels · 32 tested values from 0.885 through 1.040");
}

fn horizon() {
    let focus = table("focus");
    let horizons = table("horizon");
    for q in Q {
        let find = |r: &Row| r.u("q") == q && r.is("name", "cross") && r.is("held", "0");
        let base = one(&focus, find);
        for prior in [-1, 0, 1] {
            let t = one(&horizons, |x| x.u("q") == q && x.i("prior") == prior);
            let diff = if prior == 0 { 9 } else { 6 };
            assert_eq!(t.u("shared"), 6 * 64 * q);
            assert_eq!(t.u("unequal_a"), (diff + 6) * 64 * q + 1);
            for k in ["unequal_c", "unequal_b", "unequal_work"] {
                assert_eq!(t.u(k), diff * 64 * q + 1)
            }
            close(t.f("short_limit"), 4. / 3., 1e-11);
            close(t.f("long_limit"), 8. / 9., 1e-11);
            if prior == 1 {
                for k in ["first", "loss", "back", "p_first", "p_loss", "p_back"] {
                    assert_eq!(t.u(k), base.u(&format!("b_{k}")));
                    assert!(t.u(k) < t.u("shared"));
                }
            }
        }
    }
}
fn extension() {
    let base = table("balance");
    let rows = table("beyond");
    for t in rows.chunks(6) {
        let mut previous = f64::INFINITY;
        for (k, x) in t.iter().enumerate() {
            let time = x.u("time");
            assert_eq!(time, [128, 4096, 8192, 16384, 32768, 65536][k]);
            close(
                x.f("energy") + x.f("heat") + x.f("loss"),
                20. + KICK.powi(2) / 2.,
                2e-8,
            );
            close(x.f("floor"), 16. / 9., 1e-11);
            let width = x.f("p_radius");
            close(
                width.powi(2),
                2.5 * (x.f("energy") - 16. / 9. + 1e-9 * (1. + x.f("energy"))),
                1e-10,
            );
            assert!(width < previous);
            assert_eq!(width < 1. / 9., k >= 3);
            assert_eq!(x.u("entries"), 6);
            assert_eq!(x.u("p_entries"), t[0].u("p_entries"));
            for key in ["d_mech", "d_heat", "d_line", "d_strain"] {
                assert!(x.f(key).abs() < 6e-9)
            }
            previous = width;
            if k <= 1 {
                let y = one(&base, |v| {
                    v.is("design", "far")
                        && v.u("head") == 1
                        && ["a", "c", "q", "prior", "time"]
                            .iter()
                            .all(|&s| v.s(s) == x.s(s))
                });
                for f in [
                    "entries",
                    "p_entries",
                    "p",
                    "y",
                    "energy",
                    "floor",
                    "p_radius",
                    "radius",
                ] {
                    assert_eq!(x.s(f), y.s(f))
                }
            }
        }
    }
}
pub(super) fn check() {
    balance();
    scale();
    horizon();
    extension();
}
