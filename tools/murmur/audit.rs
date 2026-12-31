//! Cross-check the work books, controls, phase census and previous archive.
use super::{near, read, scan, visit, Row};
use std::collections::{BTreeMap, BTreeSet};

fn history() {
    let mut starts = BTreeMap::new();
    let mut marks = BTreeMap::new();
    visit("history", |r| {
        let budget = match r.s("source") {
            "alone" | "right" => 10.,
            "dark" | "none" => 0.,
            _ => 20.,
        };
        near(r.f("energy") + r.f("export"), budget + r.f("import"));
        near(
            r.f("end_visible") - r.f("visible"),
            r.f("gross_out") - r.f("gross_in"),
        );
        near(r.f("end_load") - r.f("load"), r.f("load_flow"));
        assert!(r.f("budget_error") < 1e-9 && r.f("reverse_error") < 1e-9);
        if r.s("keep") == "bath" {
            assert_eq!(r.f("visible"), 0.);
        }
        if r.s("case") == "like32" || r.s("case") == "like" {
            assert!(r.i("h_first") > 0 && r.i("l_first") > 0);
            assert!(r.i("h_return") > r.i("h_quiet") && r.i("l_return") > r.i("l_quiet"));
        }
        if r.s("case") == "unlike32" || r.s("case") == "unlike" {
            assert_eq!((r.f("h_peak"), r.f("l_peak")), (0., 0.));
        }
        if r.u("rate") == 32 && !r.yes("swapped") {
            let name = r.s("case").to_string();
            assert!(starts
                .insert(name.clone(), (r.f("energy"), r.f("visible"), r.f("load")))
                .is_none());
            marks.insert(name, (r.f("h_peak"), r.f("l_peak")));
        }
    });
    let mut seen = 0;
    visit("course", |r| {
        let (initial, road, probe) = starts[r.s("case")];
        let hand = 0.5 * (r.f("hand").powi(2) + r.f("p_b").powi(2));
        let stored = 0.5 * (r.f("tip").powi(2) + r.f("p_tip").powi(2));
        let visible = hand + stored + r.f("road");
        let bath: f64 = ["a", "b", "c", "sections"].map(|k| r.f(k)).iter().sum();
        near(visible + bath, initial);
        near(visible - road, r.f("from_bath") - r.f("to_bath"));
        near(stored - probe, r.f("to_load"));
        if r.s("case") == "like32" && r.u("tick") == 320 {
            assert!(r.f("hand") > 1. && r.f("tip") > 1.);
            seen += 1;
        }
    });
    assert_eq!(seen, 1);
    assert!(marks["uniform"].0.abs() > 4. && marks["alternating"].0.abs() < 0.1);
    assert!(marks["like_visible"].0.abs() < 1. && marks["like_far"].0.abs() > 1.);
    assert!(marks["like_left"].1.abs() < 1. && marks["unlike_left"].1.abs() > 1.);
}

fn outputs() {
    let mut masks = BTreeSet::new();
    let mut tally = [[0; 3]; 2];
    let mut properties = BTreeMap::new();
    visit("phases", |r| {
        let unlike = r.s("source") == "unlike";
        let m = r.u("mask");
        assert!(m < 512 && masks.insert((unlike, m)));
        assert_eq!(
            *properties
                .entry(unlike)
                .or_insert((r.f("energy"), r.f("current"))),
            (r.f("energy"), r.f("current"))
        );
        let active = ((m & 1) == (m >> 8)) != unlike;
        assert_eq!(active, r.f("l_peak").abs() > 1.5);
        let mut n = 0;
        for side in ["minus", "plus"] {
            let hit = r.i(&format!("hit_{side}")) > 0;
            assert_eq!(hit, r.f(&format!("k_{side}")) > 0.);
            n += usize::from(hit);
        }
        assert_eq!(n > 0, active);
        tally[usize::from(unlike)][n] += 1;
        assert!(r.f("error") < 1e-9);
    });
    assert_eq!(tally, [[256, 14, 242], [256, 0, 256]]);
    let mut starts = BTreeMap::new();
    let mut finer = 0;
    visit("output", |r| {
        let e = r.f("energy");
        let price = match r.s("source") {
            "dark" => 0.,
            "alone" | "right" => 10.,
            _ => 20.,
        };
        near(e + r.f("export"), price);
        near(
            e,
            r.f("remaining") + r.f("contact") + r.f("k_minus") + r.f("k_plus"),
        );
        assert!(r.f("error") < 1e-9);
        for side in ["minus", "plus"] {
            let clear = r.i(&format!("clear_{side}"));
            let hit = r.i(&format!("hit_{side}"));
            if clear > 0 {
                assert!(clear >= hit && hit > 0);
                assert!(
                    r.f(&format!("q_{side}")).powi(2) > 2. * (r.f("remaining") + r.f("contact"))
                );
            }
        }
        if r.s("case") == "rate" && r.s("source") == "like" {
            assert!(r.f("k_minus") > 0. && r.f("k_plus") > r.f("k_minus"));
            finer += 1;
        }
        if matches!(r.s("case"), "depth2304" | "depth0" | "bare")
            || r.s("case").contains('_')
                && (r.s("case").starts_with("intact") || r.s("case").starts_with("cut"))
        {
            starts.insert(r.s("case").to_owned(), e);
        }
        if matches!(r.s("case"), "intact_alone" | "depth2304" | "cut_twice") {
            assert_eq!(r.f("k_minus") + r.f("k_plus"), 0.);
        }
        if r.s("case") == "intact_twice" {
            assert!(r.f("k_minus") > 0. && r.f("k_plus") == 0.);
        }
    });
    assert_eq!(finer, 28);
    visit("flight", |r| {
        let mut sum = r.f("road") + r.f("internal") + r.f("contact");
        for key in ["p_b", "p_tip", "tip", "hand", "v_minus", "v_plus"] {
            sum += 0.5 * r.f(key).powi(2);
        }
        near(sum, starts[r.s("case")]);
        for side in ["minus", "plus"] {
            near(
                0.5 * r.f(&format!("v_{side}")).powi(2),
                r.f(&format!("k_{side}")),
            );
        }
    });
    let mut bands = BTreeMap::new();
    visit("spectrum", |r| {
        let item = bands.entry(r.u("corner")).or_insert([0.; 3]);
        let (a, b) = (r.f("load"), r.f("remainder"));
        item[0] += a;
        item[1] += b;
        item[2] += (a * b).sqrt();
    });
    visit("ceiling", |r| {
        near(r.f("ceiling"), r.f("pad") + r.f("bound"));
        assert!(r.f("ceiling") < 1.5);
        if r.u("rate") == 32 && !r.yes("swap") && r.u("len") == 256 {
            let [w, x, bound] = bands[&r.u("corner")];
            near(w, 1.);
            near(x, r.f("norm").powi(2));
            near(bound, r.f("bound"));
        }
    });
}
fn accounts() {
    let mut totals = BTreeMap::new();
    let mut old = BTreeMap::new();
    scan(&read("docs/kiln", "prior"), |r| {
        if r.u("q") == 2 && r.i("a") == -1 && r.s("control") == "rest" {
            old.insert(r.i("c"), (r.f("removed_motion"), r.f("dry2")));
        }
    });
    let id = |r: Row| format!("{}_{}", r.s("origin"), r.s("control"));
    visit("bins", |r| {
        let a = r.f("first");
        let b = r.f("second");
        assert!(a >= 0. && b >= 0.);
        *totals.entry(id(r)).or_insert(0.) += a + b;
    });
    let mut flat = BTreeMap::new();
    visit("lift", |r| {
        let e = r.f("heat");
        near(e, totals[&id(r)]);
        near(
            e + r.f("removed") - r.f("added"),
            if r.s("origin") == "blank" { 0. } else { 20. },
        );
        near(r.f("old_hand"), 0.);
        near(r.f("old_dry"), 0.);
        if r.s("control") == "rest" {
            let (removed, dry) = old[&if r.s("origin") == "like" { -1 } else { 1 }];
            near(removed, r.f("removed"));
            near(dry, r.f("old_repeat"));
        }
        if r.s("control") == "flat" {
            let y = (r.f("hand"), r.f("tip"), r.f("old_repeat"));
            assert_eq!(y, *flat.entry(r.s("phase").to_owned()).or_insert(y));
        }
        assert!(r.f("bin_error") < 1e-11 && r.f("energy_error") < 1e-9);
    });
    assert_eq!(flat.len(), 5);
    let key = |r: Row| format!("{}_{}_{}", r.s("source"), r.u("period"), r.u("rate"));
    let mut log = BTreeMap::new();
    visit("reset", |r| {
        let (old, n, bad, idle, initial, total) =
            log.entry(key(r)).or_insert((0., 0, 0, 0, 0., 0.));
        let outbound = r.f("k_minus") + r.f("k_plus");
        let bill = r.f("heat") + r.f("visible") + r.f("contact") + outbound + *old;
        if *initial == 0. {
            *initial = bill;
        }
        near(*initial, bill);
        match r.s("action") {
            "replace" => {
                *n += 1;
                near(outbound, r.f("price"));
                assert!(outbound > 0.);
                near(r.f("contact"), 0.);
            }
            "occupied" | "near" => *bad += 1,
            "idle" => *idle += 1,
            "leave" => {}
            _ => panic!("unrecognized decision"),
        }
        *total = *old + outbound;
        *old += r.f("price");
        near(*old, r.f("escaped"));
        assert!(r.f("error") < 1e-8);
    });
    visit("cost", |r| {
        let (_, n, bad, idle, initial, total) = log.remove(&key(r)).unwrap();
        assert_eq!(
            (n, bad, idle),
            (r.u("replaced"), r.u("denied"), r.u("idle"))
        );
        near(r.f("start"), initial);
        near(r.f("paid"), total);
        near(r.f("start"), r.f("paid") + r.f("residual"));
    });
    assert!(log.is_empty());
}
fn focus() {
    let mut sites = BTreeMap::new();
    visit("sites", |r| {
        let record = sites
            .entry((r.s("case").to_owned(), r.u("tick")))
            .or_insert(([0.; 9], [0.; 9], 0., 0));
        let i = r.u("site");
        record.0[i] += r.f("hand");
        record.1[i] += r.f("load");
        record.2 += r.f("energy");
        record.3 += 1;
        assert!(r.f("energy") >= 0.);
        assert!(r.u("position") < if i % 4 == 0 { 72 } else { 1 });
    });
    let mut checked = 0;
    visit("focus", |r| {
        let name = r.s("case");
        let value = r.f("value");
        let force: f64 = [
            "left_force",
            "right_force",
            "probe_force",
            "return_force",
            "inner_force",
        ]
        .map(|k| r.f(k))
        .iter()
        .sum();
        near(force * r.f("velocity"), r.f("power"));
        near(r.f("a") + r.f("b") + r.f("c") + r.f("roads"), value);
        assert!(r.f("cosine").abs() <= 1. && r.f("error") < 1e-10);
        if name == "unlike" {
            near(value, 0.);
            near(r.f("left_force"), -r.f("right_force"));
        }
        if let Some((h, t, e, count)) = sites.get(&(name.to_owned(), r.u("tick"))) {
            assert_eq!(*count, 222);
            let v = if r.s("spring") == "hand" { h } else { t };
            near(v[0], r.f("a"));
            near(v[4], r.f("b"));
            near(v[8], r.f("c"));
            near(v.iter().sum(), value);
            near(v.iter().map(|x| x * x).sum(), r.f("independent_signs"));
            // Each site's energy is instantaneous. Its contribution to
            // the read is projected from the initial thermal state.
            let released = sites[&(name.to_owned(), 0)].2;
            assert!(*e <= released + 1e-9);
            near(value, r.f("gain") * r.f("cosine") * (2. * released).sqrt());
            checked += 1;
        }
    });
    assert_eq!(checked, 90);
}

pub fn check() {
    focus();
    history();
    outputs();
    accounts();
    println!("Work at both cuts, phases, frequency weights, Kiln and reset checked");
}
