//! Reclassify returns from entry times and account for the stored strain.
use super::{close, one, table, Row, KICK, Q};

pub(super) fn residual(r: &Row) {
    for k in ["d_mech", "d_heat", "d_line", "d_strain"] {
        assert!(r.f(k).abs() < 5e-10, "{k} at {}", r.u("id"));
    }
}
fn reserve() {
    let rows = table("reserve");
    let w = [0.5, -1., -0.5];
    let mut proven = 0;
    for t in rows.chunks(3) {
        let a = &t[0];
        let load = a.f("load");
        let start = 0.625 * load * load + KICK * KICK / 2.;
        let length = (a.f("la") + a.f("lc")) / 64.;
        let charge = load / 2.;
        let d = length / 4. + 1.5;
        let floor = charge.powi(2) / (2. * d);
        let mut mechanical = a.f("lines");
        let mut loss = 0.;
        let mut heat = 0.;
        for (i, r) in t.iter().enumerate() {
            residual(r);
            for key in [
                "q",
                "load",
                "la",
                "lc",
                "time",
                "held",
                "proof",
                "floor",
                "mechanical",
                "lines",
                "heat",
            ] {
                assert_eq!(r.s(key), a.s(key));
            }
            assert_eq!(i, r.u("head"));
            close(r.f("invariant"), charge, 2e-12);
            close(r.f("y") - r.f("e"), r.f("p"), 1e-14);
            for k in ["flow", "drag", "dry", "loss_num", "skin", "body", "lines"] {
                assert!(r.f(k) >= 0.);
            }
            let h = r.f("skin") + r.f("body");
            close(h, r.f("flow") + r.f("drag") + r.f("dry"), 4e-10);
            let end = 0.5 * (r.f("v").powi(2) + r.f("y").powi(2) + 4. * r.f("e").powi(2));
            let begin = [0.625 * load * load, 0.5 * KICK * KICK, 0.][i];
            close(r.f("work"), end - begin + h + r.f("loss_num"), 4e-10);
            mechanical += end;
            heat += h;
            loss += r.f("loss_num");
            assert!((r.f("y") - r.f("y_centre")).abs() <= r.f("y_radius"));
            assert!((r.f("p") - r.f("p_centre")).abs() <= r.f("p_radius"));
        }
        close(mechanical, a.f("mechanical"), 1e-12);
        close(heat, a.f("heat"), 1e-12);
        close(mechanical + loss + heat, start, 5e-10);
        assert!(mechanical >= floor - 1e-10);
        let mut basis = floor;
        let mut centre = w.map(|v| -v * charge / d);
        if a.u("held") == 1 {
            assert_eq!(a.i("slide"), -1);
            close(a.f("p"), -1.25 * load, 2e-10);
            let fixed = 0.4 * a.f("p").powi(2);
            let hot = (a.f("skin") / 8.).max(a.f("body") / 64.)
                + (mechanical - fixed + 1e-9 * (1. + mechanical)) / 8.;
            let may_hold = load + (8. * (mechanical - fixed + 1e-9 * (1. + mechanical))).sqrt()
                < 16. / (1. + 3. * hot / (1. + hot));
            assert_eq!(may_hold, a.is("proof", "held"));
            if may_hold {
                proven += 1;
                centre = [-load, 0., 0.];
                basis = fixed;
            }
        }
        let radius = (2. * (mechanical - basis + 1e-9 * (1. + mechanical))).sqrt();
        for (i, x) in t.iter().enumerate() {
            close(x.f("floor"), basis, 2e-10);
            let lock = x.is("proof", "held") && i == 0;
            close(x.f("y_centre"), centre[i], 2e-10);
            close(
                x.f("p_centre"),
                if lock { -1.25 * load } else { centre[i] },
                2e-10,
            );
            close(x.f("y_radius"), radius, 1e-8);
            close(
                x.f("p_radius"),
                if lock { 0. } else { radius * 1.25f64.sqrt() },
                1e-8,
            );
            if a.u("held") == 1 && a.is("proof", "line") {
                assert!(x.is("limit_y", ""))
            } else {
                close(x.f("limit_y"), centre[i], 2e-10)
            }
        }
    }
    assert_eq!(proven, 185);
    let find = |q, l, held, time| {
        one(&rows, |x| {
            x.u("q") == q
                && x.u("la") == l
                && x.u("lc") == l
                && x.u("time") == time
                && x.u("held") == held
                && x.u("head") == 1
        })
    };
    let b = find(16, 192, 0, 4096);
    let twin = find(16, 192, 1, 4096);
    assert!(b.f("p_centre") - b.f("p_radius") > 1.);
    assert!(twin.f("p_centre").abs() + twin.f("p_radius") < 1.);
    let edge = Q.map(|q| find(q, 320, 0, 2048).u("entries"));
    assert_eq!(edge, [4792, 4814, 4814, 4815, 4816, 4818, 4819]);
    println!("Line limits, {proven} held checkpoints, L=5 B entries {edge:?}");
}

#[derive(Debug)]
struct History {
    first: i64,
    loss: i64,
    back: i64,
    opposite: i64,
    entries: usize,
}
fn history(r: &Row, prefix: &str) -> History {
    let i = |k: &str| r.i(&format!("{prefix}_{k}"));
    History {
        first: i("first"),
        loss: i("loss"),
        back: i("back"),
        opposite: i("opposite"),
        entries: r.u(&format!("{prefix}_entries")),
    }
}
fn classify(a: History, b: History, arrival: i64, changed: i64) -> i64 {
    let eligible = |x: &History, y: &History| {
        x.first >= 0
            && x.first == y.first
            && x.loss == y.loss
            && x.loss > x.first
            && x.loss < arrival
            && changed >= arrival
            && x.back >= changed
            && (x.opposite < 0 || x.opposite > x.back)
            && y.entries == 1
    };
    i64::from(eligible(&a, &b)) - i64::from(eligible(&b, &a))
}
fn initial() {
    for (name, expected) in [("screen", [169, 134, 165]), ("soften", [201, 38, 198])] {
        let mut scores = [0; 3];
        for x in table(name) {
            residual(&x);
            let flight = x.i("flight") * 64 * x.i("q");
            let stopped = x.is("rate", "0");
            if stopped {
                assert_eq!(x.i("b_first_wave"), -1);
                assert_eq!(x.f("a_flow"), 0.);
            } else {
                assert!(x.i("b_first_wave") > flight)
            }
            if !stopped && x.is("feedback", "both") && x.is("prior", "1") && x.i("b_back") >= 0 {
                assert!(
                    x.i("b_loss") < x.i("b_first_wave")
                        && x.i("b_first_wave") <= x.i("b_back")
                        && x.i("b_back") <= 2 * flight
                );
                assert!(x.i("b_opposite") == -1 && x.f("b_cost") > 0.);
                scores[0] += 1;
                scores[1] += usize::from(x.i("a_slide") == -1);
                scores[2] += usize::from(x.i("b_p_back") >= 0);
            }
        }
        assert_eq!(scores, expected);
    }
    for (file, expected) in [
        ("centre", [0, 0]),
        ("source", [1, 216]),
        ("light", [200, 2]),
        ("slow", [338, 3]),
    ] {
        let mut scores = [0; 2];
        for x in table(file) {
            residual(&x);
            let early = matches!(file, "centre" | "source");
            let delay = if early {
                x.i("flight") * 64 * x.i("q")
            } else {
                256 * x.i("q")
            };
            let arrival = x.i(if early { "fork" } else { "cut" }) + delay + 1;
            let c = classify(
                history(&x, if early { "f" } else { "b" }),
                history(&x, "h"),
                arrival,
                x.i("change"),
            );
            assert_eq!(x.i("verdict"), c);
            if x.i("arrive") >= 0 {
                assert_eq!(x.i("arrive"), x.i("out") + delay)
            }
            if c == 1 {
                scores[0] += 1
            }
            if c == -1 {
                scores[1] += 1
            }
            if file == "source" && c == 1 {
                assert_eq!(x.u("id"), 5793)
            }
        }
        assert_eq!(scores, expected);
        println!("{file} · {} induced, {} prevented", scores[0], scores[1]);
    }
}
fn detailed() {
    for file in ["focus", "unwind"] {
        let rows = table(file);
        for pair in rows.chunks(2) {
            let a = &pair[0];
            let b = &pair[1];
            let delay = if file == "focus" {
                a.i("la")
            } else {
                256 * a.i("q")
            };
            let arrival = a.i("cut") + delay + 1;
            assert_eq!([a.u("held"), b.u("held")], [0, 1]);
            assert_eq!(a.i("input"), a.i("out") + delay);
            assert!(a.i("out") > a.i("cut") && a.i("change") >= a.i("input"));
            let c = classify(history(a, "b"), history(b, "b"), arrival, a.i("change"));
            for (key, col) in [("input", "change"), ("verdict", "q"), ("out", "cut")] {
                assert_eq!([a.s(key), a.s(col)], [b.s(key), b.s(col)]);
            }
            for x in pair {
                residual(x);
                assert_eq!(x.i("verdict"), c)
            }
            close(b.f("a_flow"), 0., 0.);
            if file == "focus" {
                assert_eq!(a.i("arrival"), arrival);
                let expected = match a.s("name") {
                    "cross" | "edge" | "far" | "faint" | "warm" | "yield" | "quiet" | "elastic" => {
                        1
                    }
                    "veto" | "stop" => -1,
                    "hard" | "both" | "unequal" => 0,
                    "narrow" => i64::from(a.u("q") == 4),
                    _ => unreachable!(),
                };
                assert_eq!(c, expected);
                if a.is("name", "cross") {
                    assert!(a.i("a_p_loss") < a.i("b_back") && a.i("b_p_back") < 2 * delay + 1);
                    assert!(a.i("a_slide") == -1 && a.f("b_work") > 0.);
                }
            }
        }
    }
}
pub(super) fn check() {
    initial();
    detailed();
    reserve();
}
