//! Derive each classification again from the dated crossings.
use super::{close, table, Row, MARK, Q};

fn return_count(r: &Row, kind: &str, n: usize) -> Option<usize> {
    let mut count = 0;
    for k in 0..2 {
        let at = |s| r.u(&format!("{kind}{k}_{s}"));
        let (first, loss, back) = (at("first"), at("loss"), at("back"));
        if !(first > 0 && first < loss && loss < n) {
            return None;
        }
        if back >= n {
            count += 1
        } else if at("entries") != 1 {
            return None;
        }
    }
    Some(count)
}
fn survey(r: &Row, extra: Option<&Row>) {
    let q = r.u("q");
    assert!(Q.contains(&q));
    let n = 1704 * q + 1;
    let d = q * r.u("length");
    let matched = extra.is_none_or(|e| e.u("length1") == r.u("length"));
    let (wave, front, paid, receipt, slip) = (
        r.u("wave"),
        r.u("front"),
        r.u("paid"),
        r.u("receipt"),
        r.u("slip"),
    );
    for key in [
        "wave", "stretch", "core", "front", "paid", "receipt", "reply", "reaction", "hand", "slip",
    ] {
        assert!(r.u(key) <= r.u("until"));
    }
    let out = extra.map_or(wave, |e| e.u("out"));
    let read = matched
        && wave >= n
        && out >= wave
        && front >= out + d
        && paid >= front
        && receipt >= paid
        && r.f("reserve") > 0.
        && (slip == 0 || slip > receipt);
    assert_eq!(r.u("read"), usize::from(read));
    let fresh = read && r.u("live0_last") == 0 && r.u("live1_last") == 0;
    assert_eq!(r.u("fresh"), usize::from(fresh));
    if read {
        assert!(r.f("early_set") > 0. && r.f("heat") > 0. && r.f("work") > 0.);
    }
    if matched && wave > 0 {
        assert!(wave >= n);
        if front > 0 {
            assert!(front >= wave + d);
        }
        if r.u("reaction") > 0 {
            assert!(r.u("reply") >= front && r.u("reaction") >= r.u("reply") + d);
        }
    }
    let mut first = true;
    for k in 0..2 {
        for label in ["first", "loss"] {
            first &= r.u(&format!("live{k}_{label}")) == r.u(&format!("fixed{k}_{label}"));
        }
        for tag in ["live", "fixed"] {
            let date = |s| r.u(&format!("{tag}{k}_{s}"));
            assert!(date("last") < n && (date("yield") == 0 || date("yield") >= n));
            let (a, b, c) = (date("first"), date("loss"), date("back"));
            assert_eq!(a == 0, date("entries") == 0);
            assert!(b == 0 || (a > 0 && b > a));
            assert!(c == 0 || (b > 0 && c > b && date("entries") >= 2));
            for i in [a, b, c] {
                assert!(i <= r.u("until"))
            }
        }
    }
    let state = (return_count(r, "live", n), return_count(r, "fixed", n));
    let causality = matched
        && first
        && r.u("reaction") >= n + 2 * d
        && extra.is_none_or(|e| e.u("changed") >= r.u("reaction"));
    assert_eq!(
        r.u("prevent"),
        usize::from(causality && state == (Some(0), Some(1)))
    );
    assert_eq!(
        r.u("induce"),
        usize::from(causality && state == (Some(1), Some(0)))
    );
    assert!(r.f("dE").abs() < 1e-16 && r.f("dP").abs() < 1e-14);
}
fn accounts(t: &Row, e: &Row, g: &Row, side: &str) {
    assert!(g.is("load", side));
    for r in [g, e] {
        assert_eq!(t.u("id"), r.u("id"))
    }
    let f = |k| g.f(k);
    let sum = [
        "road",
        "skin",
        "viscous",
        "port",
        "inertia",
        "projection",
        "pad",
        "damper",
        "integration",
    ]
    .into_iter()
    .map(|k| {
        assert!(f(k) >= 0.);
        f(k)
    })
    .sum::<f64>();
    let de = f("final") - f("initial") + sum;
    close(de, 0., 1e-16);
    close(f("p1"), f("p0"), 1e-14);
    close(f("sent") - f("paid"), f("arms"), 1e-21);
    close(
        f("receiver") + f("pad") + f("damper") + f("integration"),
        f("paid"),
        1e-21,
    );
    assert!(f("remaining") >= 0. && f("local_error") < 1e-15 && f("impulse_error") < 1e-13);
    close(
        f("remaining") / (MARK * MARK * t.f("limit")),
        f("ds"),
        1e-12 * (1. + f("ds")),
    );
    let mut held = true;
    for k in 0..2 {
        let gap = (t.f(&format!("{side}{k}_x")).abs() - 1.).abs();
        let dx = g.f(&format!("dx{k}"));
        assert!(dx >= 0. && (dx - gap).abs() > 5.1e-11);
        held &= dx < gap;
    }
    assert_eq!(g.u("held"), usize::from(held));
    if side == "live" {
        close(t.f("work"), f("paid"), 1e-25);
        close(t.f("heat"), f("pad"), 1e-25);
        close(t.f("dE"), de, 1e-21);
        close(t.f("dP"), f("p1") - f("p0"), 1e-20);
        assert_eq!(g.u("retained"), usize::from(t.f("end_set").abs() > f("ds")));
        close(t.f("peak_set"), e.f("signed_peak").abs(), 1e-11);
        assert_eq!(e.u("last_write") == 0, t.u("receipt") == 0);
        assert!(e.u("last_flip") <= e.u("last_write") && e.u("last_write") <= t.u("until"));
        if t.u("read") > 0 {
            assert!(e.f("cost_at_write") > 0. && e.f("work_before") > 0.);
        }
    } else {
        assert_eq!((f("paid"), f("receiver"), g.u("retained")), (0., 0., 0));
    }
}

pub(super) fn check() {
    for (name, expected) in [
        ("face", [1512, 0, 1, 0]),
        ("bond", [1493, 0, 0, 0]),
        ("strength", [1599, 918, 0, 0]),
        ("shoes", [1628, 942, 0, 0]),
        ("window", [483, 0, 39, 0]),
        ("firm", [238, 0, 27, 0]),
        ("soft", [1920, 1920, 0, 18]),
    ] {
        let data = table(name);
        for (i, r) in data.iter().enumerate() {
            assert_eq!(r.u("id"), i + 1);
            survey(r, None);
        }
        let count = ["read", "fresh", "prevent", "induce"]
            .map(|k| data.iter().map(|r| r.u(k)).sum::<usize>());
        assert_eq!(count, expected);
    }
    for (name, events, costs) in [
        ("trials", "events", "costs"),
        ("after", "changes", "bounds"),
        ("shear", "transition", "energy"),
    ] {
        let data = table(name);
        let meta = table(events);
        let ledger = table(costs);
        assert_eq!(data.len(), meta.len());
        assert_eq!(ledger.len(), 2 * data.len());
        for (i, (r, e)) in data.iter().zip(&meta).enumerate() {
            assert_eq!(r.u("id"), i + 1);
            assert_eq!(r.u("until"), e.u("duration") * 64 * r.u("q"));
            survey(r, Some(e));
            accounts(r, e, &ledger[2 * i], "live");
            accounts(r, e, &ledger[2 * i + 1], "fixed");
        }
    }
    println!("Dates, reading criteria, crossing counts and energy ledgers agree");
}
