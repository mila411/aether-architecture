use super::{close, one, sign, table, Row, MARK as T, Q};
const E: f64 = T * T;
fn screens() {
    for (name, counts) in [("fall", [77, 64, 172, 121]), ("strong", [0; 4])] {
        let mut got = [0usize; 4];
        for (i, r) in table(name).into_iter().enumerate() {
            assert_eq!(i + 1, r.u("id"));
            let good = ["H_rest", "R_rest", "free_rest", "other_rest"]
                .iter()
                .all(|k| r.u(k) > 0)
                && r.u("quiet") == 1
                && r.u("H_touch") > r.u("H_loss")
                && r.u("H_loss") > 0
                && r.u("H_entries") == 1
                && r.u("R_loss") == 0
                && r.f("H_d") <= -1.
                && r.f("R_d").abs() < 1.
                && r.u("g_differences") == 0
                && r.i("free_x") == 0
                && r.i("other_x") == 1;
            let back = r.f("H_x") >= 1.
                && r.u("H_rest") > 0
                && r.u("H_loss") > 0
                && r.u("H_touch") > r.u("H_loss")
                && r.u("H_next") > r.u("H_open")
                && r.u("H_open") > 0
                && r.u("H_again") > r.u("H_next")
                && r.u("cut_entries") == 1
                && r.i("cut_band") == 0
                && r.u("free_entries") == 1
                && r.i("free_x") == 0;
            let settled = back && r.u("cut_rest") > 0 && r.u("free_rest") > 0;
            assert_eq!(r.u("read"), good as usize);
            assert_eq!(r.u("return"), back as usize);
            assert_eq!(r.u("settled"), settled as usize);
            if back {
                assert!(r.f("min_before") > 0.4436)
            }
            if name == "strong" {
                assert_eq!(r.u("free_entries"), 2)
            }
            for (s, k) in got.iter_mut().zip([
                good,
                good && r.u("H_touch") > r.u("H_g_loss") && r.u("H_g_loss") > 0,
                back,
                settled,
            ]) {
                *s += k as usize
            }
        }
        assert_eq!(got, counts)
    }
}
fn turns() {
    let mut blocked = 0;
    let mut restored = 0;
    for (q, g) in Q.into_iter().zip(table("direction").chunks_exact(65)) {
        let mut split = false;
        for (i, r) in g.iter().enumerate() {
            assert_eq!(r.u("step"), 80 * q);
            for k in ["x0", "d0"] {
                assert_eq!(sign(r.f(k)), 0)
            }
            let x = r.f("x0");
            let y = r.f("y0");
            let beta = (i as f64 - 32.) / 32.;
            assert_eq!(r.f("factor"), beta);
            close(
                r.f("heat"),
                0.45 * (1. - beta * beta) * r.f("rel").powi(2),
                1e-11 * E,
            );
            close(r.f("E0") + r.f("heat"), g[0].f("E0"), 1e-11 * E);
            close(r.f("P0"), 0., 1e-17);
            assert_eq!(sign(x - y), 0);
            assert!((1.125 * y - 0.125 * T).abs() < 2. * T);
            let cost = 0.5 * (E + y * y + 0.125 * (T - y).powi(2)) + 2. * T * (T - x);
            if cost > r.f("E0") {
                blocked += 1;
                assert_eq!(r.u("first"), 0);
            }
            restored += usize::from(r.u("first") > 0);
            assert!(r.u("g_first") > 0 && r.u("rest") > 0);
            if (r.u("first") > 0) != (g[64 - i].u("first") > 0) {
                split = true
            }
        }
        assert!(split);
    }
    assert_eq!((blocked, restored), (305, 113))
}
fn twin<'a>(r: &'a [Row], name: &str, mode: &str, q: usize, side: usize) -> &'a Row {
    one(r, |a| {
        a.is("name", name) && a.is("mode", mode) && a.u("q") == q && a.u("side") == side
    })
}
fn twins() {
    let sides = table("twins");
    let diffs = table("comparison");
    let costs = table("work");
    for r in &sides {
        close(r.f("x") - r.f("y"), r.f("gap"), 1e-18);
        assert!(r.f("dE").abs() < 5e-20 && r.f("dP").abs() < 2e-18);
    }
    for q in Q {
        let a = |n, m| twin(&sides, n, m, q, 0);
        let w = a("listen", "normal");
        let r = twin(&sides, "listen", "normal", q, 1);
        assert!(
            w.u("x_loss") < w.u("g_loss")
                && w.u("g_loss") < w.u("touch")
                && w.u("open") < w.u("d_first")
        );
        assert_eq!(
            (sign(w.f("x")), sign(w.f("d")), sign(r.f("x")), r.f("d")),
            (0, -1, 1, 0.)
        );
        let c = |m| {
            one(&diffs, |z| {
                z.is("name", "listen") && z.is("mode", m) && z.u("q") == q
            })
        };
        assert_eq!(
            (c("normal").u("g_diff"), c("normal").u("old_signs")),
            (0, 0)
        );
        assert!(c("normal").f("peak_gap") > 0.);
        assert_eq!(c("centre").f("peak_gap"), 0.);
        assert_eq!(c("centre").u("d_distinct"), 0);
        for name in ["near", "far", "give"] {
            let p = a(name, "normal");
            let t = a(name, "open");
            let b = one(&costs, |z| z.is("name", name) && z.u("q") == q);
            assert!(p.u("x_loss") < p.u("touch") && p.u("touch") < p.u("open"));
            assert_eq!(p.u("open"), t.u("cut"));
            assert_eq!(p.u("next"), b.u("before") + 1);
            assert_eq!(b.u("first_difference"), p.u("next"));
            close(b.f("paid"), b.f("tip") + b.f("heel"), 1e-11 * E);
            if name == "far" {
                assert_eq!(
                    (sign(p.f("x")), sign(p.f("gap")), sign(t.f("gap"))),
                    (0, 1, 0)
                );
                assert!(b.f("paid") < b.f("need"))
            } else {
                assert_eq!((sign(p.f("x")), sign(t.f("x"))), (1, 0));
                assert!(b.f("paid") >= b.f("need") && b.f("need") > 0.)
            }
            if name == "give" {
                assert!(
                    b.u("zero") > 0
                        && b.u("zero") < p.u("touch")
                        && p.u("d_loss") < p.u("next")
                        && p.u("next") < p.u("g_again")
                        && p.u("g_again") < p.u("x_again")
                );
                assert!(b.f("kinetic") > 0.9 * b.f("reader"))
            }
        }
        assert_eq!(sign(a("edge", "normal").f("gap")), i8::from(q != 2));
        assert_eq!(sign(a("over", "normal").f("x")), i8::from(q <= 4))
    }
    let s = table("readings");
    let rows = s
        .iter()
        .filter(|r| r.is("name", "give") && (273..=376).contains(&r.u("t")))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 104);
    assert!(rows
        .iter()
        .all(|a| [a.f("x"), a.f("x") - a.f("y"), a.f("d")]
            .into_iter()
            .all(|x| sign(x) == 0)))
}
fn relay() {
    let r = table("transmission");
    for a in &r {
        let e = [
            "near",
            "remote",
            "line",
            "h_dry",
            "r_dry",
            "d_dry",
            "num",
            "remote_dry",
            "remote_num",
            "slip",
        ]
        .iter()
        .map(|k| a.f(k))
        .sum::<f64>();
        close(e, a.f("E0"), 1e-10 * E);
        let delay = a.u("length") * a.u("q");
        if a.u("arrived") > 0 {
            assert_eq!(a.u("arrived"), a.u("sent") + delay)
        }
        if a.u("back") > 0 {
            // A rigid end can reflect before static friction yields.
            let start = if a.u("matched") == 1 {
                a.u("moved")
            } else {
                a.u("arrived")
            };
            assert_eq!(a.u("back"), start + delay)
        }
        if a.u("fixed") == 1 {
            assert!(a.u("test") == 1 && a.f("near_slack").min(a.f("far_slack")) > 1e-14);
            close(
                a.f("remote"),
                0.5 * a.f("k") * a.f("far").powi(2),
                1e-13 * E,
            );
        }
        if a.is("name", "short") {
            let v = if a.u("side") == 0 { -1 } else { 1 };
            assert_eq!(
                (
                    sign(a.f("far")),
                    sign(a.f("d")),
                    a.u("fixed"),
                    a.u("entries")
                ),
                (v, v, 1, 1)
            );
            assert!(a.u("sent") < a.u("d_first") && a.u("touch") > a.u("g_loss"));
            for k in ["g_diff", "d_sum", "far_sum", "out_sum", "exchange", "line"] {
                assert_eq!(a.f(k), 0.)
            }
        }
        if a.is("name", "stiff") {
            assert!(a.u("first") > 0 && a.u("first") < a.u("d_first"));
            let mesh = Q.iter().position(|q| *q == a.u("q")).unwrap();
            assert_eq!(a.u("entries"), [22, 24, 13, 8, 5, 4, 4][mesh]);
        }
        if a.is("name", "no_jaw") {
            assert_eq!(a.u("moved"), 0)
        }
        if a.is("name", "long") {
            assert!(a.u("entries") > 1 && sign(a.f("far")) == 0 && a.u("fixed") == 1)
        }
        if a.is("name", "burden") && a.u("side") == 0 {
            assert_eq!(a.u("x_again"), 0)
        }
    }
    for (g, n, j) in table("lengths")
        .chunks_exact(96)
        .zip([11, 16, 18, 19])
        .zip([9, 11, 12, 12])
        .map(|((a, b), c)| (a, b, c))
        .chain(std::iter::once((table("mounting").as_slice(), 187, 100)))
    {
        let mut v = [0, 0];
        for a in g {
            if sign(a.f("x")) == 0
                && sign(a.f("other_x")) == 1
                && sign(a.f("far")) == -1
                && sign(a.f("other_far")) == 1
                && a.u("fixed") == 1
            {
                v[0] += 1;
                v[1] += usize::from(a.u("entries") == 1)
            }
        }
        assert_eq!(v, [n, j])
    }
}
pub fn check() {
    screens();
    twins();
    turns();
    relay();
    println!("Two calibration grids, seven meshes, 455 direction changes and the loaded line agree")
}
