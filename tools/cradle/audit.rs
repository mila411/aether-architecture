use super::{near, read, scan, visit};
fn predecessor() {
    let earlier = read("docs/murmur", "output");
    let mut checked = 0;
    visit("previous", |r| {
        assert!(r.f("error").abs() < 1e-9);
        for (first, safe, k) in [
            ("first_minus", "minus_safe", "k_minus"),
            ("first_plus", "plus_safe", "k_plus"),
        ] {
            assert_eq!(r.i(first) > 0, r.yes(safe));
            assert_eq!(r.i(first) > 0, r.f(k) > 0.);
        }
        scan(&earlier, |p| {
            if p.s("case") == "intact_like"
                && !p.yes("swapped")
                && p.u("rate") == r.u("rate")
                && r.s("source") == "like"
            {
                for side in ["minus", "plus"] {
                    let k = format!("k_{side}");
                    near(p.f(&k), r.f(&k));
                    assert_eq!(p.i(&format!("hit_{side}")), r.i(&format!("first_{side}")));
                }
                checked += 1;
            }
        });
    });
    assert!(checked > 0);
}

fn books() {
    use std::collections::BTreeMap;
    let mut values = BTreeMap::new();
    visit("accounts", |r| {
        near(
            r.f("energy"),
            r.f("background") + r.f("price") - r.f("removed"),
        );
        let total = r.f("net");
        near(total, r.f("received") - r.f("initial"));
        near(total, r.f("out") - r.f("back"));
        near(total, r.f("u_work") + r.f("v_work"));
        assert!(r.f("error") < 1e-8 && r.f("balance") < 1e-8);
        assert!(r.f("peak") >= total && r.f("trough") <= total);
        assert!(r.u("when") <= r.u("tick"));
        if r.s("material") == "free" {
            near(total, 0.);
        }
        let key = (
            r.s("material").to_owned(),
            r.s("case").to_owned(),
            r.u("tick"),
            r.u("rate"),
            r.yes("swap"),
        );
        assert!(values
            .insert(
                key,
                (total, r.f("u_work"), r.f("v_work"), r.f("out"), r.f("back"))
            )
            .is_none());
    });
    visit("meter", |r| {
        let (net, _, _, out, back) = values[&(
            r.s("material").to_owned(),
            r.s("case").to_owned(),
            r.u("ticks"),
            r.u("rate"),
            r.yes("swap"),
        )];
        near(net, r.f("true_net")); // Rounded inputs can yield implausibly large estimates. Here
                                    // alone two different sums are compared on their gross scale.
        super::close(
            r.f("net"),
            r.f("out") - r.f("back"),
            2e-11 + 5e-14 * (r.f("out") + r.f("back")),
        );
        assert!(r.u("opposed") + r.u("silent") <= r.u("active") && r.u("active") <= r.u("ticks"));
        if r.s("law") == "exact" && r.f("quantum") == 0. {
            assert_eq!(0, r.u("opposed") + r.u("silent"));
            near(net, r.f("net"));
            near(out, r.f("out"));
            near(back, r.f("back"));
            assert!(r.f("max") < 1e-9);
        }
    });
    for (key, x) in &values {
        let (label, name, t, rate, swap) = key;
        if !matches!(name.as_str(), "opposite" | "exchange")
            || label == "short_c"
            || (name == "exchange" && matches!(label.as_str(), "single" | "mismatch"))
        {
            continue;
        }
        let y = values[&(label.clone(), "blank".to_owned(), *t, *rate, *swap)];
        near(x.0, y.0);
        if name == "exchange" {
            near(x.1, y.2);
            near(x.2, y.1);
        }
    }
    visit("copies", |r| {
        near(r.f("price"), r.f("kept") + r.f("removed"));
        near(r.f("net"), r.f("effect") + r.f("control"));
        near(r.f("net"), r.f("u_work") + r.f("v_work"));
        let c = r.s("case");
        if r.u("seed") == 0 && !matches!(c, "weak" | "weak_fixed" | "small" | "medium") {
            let key = |tag: &str| {
                (
                    "standard".to_owned(),
                    tag.to_owned(),
                    32 * r.u("end"),
                    32,
                    false,
                )
            };
            let ref_case = match c {
                "rest" | "rest_like" => "rest",
                "buried" => "late",
                "control40" => "control40",
                _ => "blank",
            };
            near(values[&key(c)].0, r.f("net"));
            near(values[&key(ref_case)].0, r.f("control"));
        }
    });
    visit("cadence", |r| {
        assert_eq!(r.u("count"), 1 + 2 * r.u("half") / r.u("stride"));
        assert!(r.f("error") < 1e-8);
        for (i, j) in [("w1", "i1"), ("w2", "i2")] {
            near(r.f(i), r.f(j));
        }
        if r.s("design") != "held" {
            assert_eq!(r.u("round_gaps"), 0);
            assert!(r.f("observed") < 1e-9 && r.f("reversal") < 1e-9);
            near(r.f("w1"), -r.f("w2"));
            if r.s("design") == "refitted" {
                assert!(r.f("w1") > 1.6);
            }
        }
    });
    visit("partners", |r| {
        let n = r.u("n");
        assert_eq!(n, 65536);
        assert!(r.f("max_shift") < 1e-11 && r.f("error") < 1e-9 && r.u("replays") >= 4);
        assert!(r.u("clear") <= r.u("flip") && r.u("effect_clear") <= r.u("effect_flip"));
        assert!(r.u("positive").abs_diff(r.u("other_positive")) <= r.u("flip"));
        if r.u("stride") == 128 {
            assert!(r.u("clear") > 4000);
        }
        if r.f("dose") == 0. {
            assert_eq!(r.u("effect_flip"), 0);
        }
    });
}

fn populations() {
    use std::collections::BTreeMap;
    let mut bins = BTreeMap::<_, [usize; 22]>::new();
    let key = |r: super::Row<'_>| {
        ["material", "case", "dose", "start", "end", "background"].map(|i| r.s(i).to_owned())
    };
    visit("distribution", |r| {
        bins.entry(key(r)).or_insert([0; 22])[r.u("bin")] = r.u("count");
    });
    visit("population", |r| {
        let b = bins.remove(&key(r)).unwrap();
        let n = r.u("n");
        assert_eq!(n, 65536);
        assert_eq!(b.iter().sum::<usize>(), n);
        assert_eq!(r.u("above"), b[13..].iter().sum::<usize>());
        assert_eq!(n, r.u("positive") + r.u("negative"));
        assert!(r.u("u_only") + r.u("v_only") <= n);
        assert!(
            r.u("helps_but_pays") <= r.u("negative") && r.u("hinders_but_gains") <= r.u("positive")
        );
        assert!(
            r.u("turns_in") + r.u("helps_but_pays") <= r.u("negative")
                && r.u("turns_out") + r.u("hinders_but_gains") <= r.u("positive")
        );
        assert!((r.f("mean") - r.f("prediction")).abs() <= 7. * r.f("se") + 1e-9);
        if r.f("sd_blank") > 0. {
            let spread = r.f("se") * (n as f64).sqrt();
            assert!((spread / r.f("sd_blank") - 1.).abs() < 0.04);
        }
        if r.s("case") == "opposite" && r.s("material") != "short_c" {
            assert_eq!(r.u("raised") + r.u("lowered"), 0);
        }
        if r.s("case").starts_with("rest") && r.u("start") == 0 {
            assert_eq!(r.u("negative"), 0);
        }
    });
    assert!(bins.is_empty());
}
fn follow() {
    use std::collections::BTreeMap;
    let mut events = BTreeMap::new();
    visit("waiting", |r| {
        let entry = events.entry(r.s("case").to_owned()).or_insert((0, 0));
        assert_eq!(entry.0, r.u("tick"));
        entry.0 += 256;
        entry.1 += r.u("first");
        assert_eq!(entry.1, r.u("cumulative"));
    });
    let mut hits = BTreeMap::new();
    visit("excursions", |r| {
        let name = r.s("case");
        assert_eq!(r.u("n"), 4096);
        let hit = r.u("hit");
        assert_eq!(events.remove(name).unwrap(), (4096 + 256, hit));
        assert_eq!(hit, r.u("last") + r.u("gone"));
        for k in [
            "initial", "positive", "repeated", "paid", "returned", "extra",
        ] {
            assert!(r.u(k) <= hit);
        }
        let reference = match name {
            "late" | "buried" => "late",
            "control40" => "control40",
            _ => "blank",
        };
        hits.insert(name.to_owned(), hit);
        assert_eq!(hits[reference] + r.u("extra"), hit + r.u("missing"));
    });
    assert!(events.is_empty());
    assert_eq!(hits["blank"], hits["opposite"]);
    visit("selectivity", |r| {
        let n = r.u("n");
        assert_eq!(n, 32768);
        assert_eq!(n, r.u("positive") + r.u("negative"));
        assert!((r.f("expected") - r.f("net")).abs() <= 7. * r.f("se") + 1e-9);
        assert!(r.u("spring") <= r.u("half") && r.u("pays") <= r.u("spring"));
        if matches!(r.s("case"), "blank" | "control40") {
            let e = if r.s("case") == "blank" {
                20.0_f64
            } else {
                40.0_f64
            };
            let chance = (1. - 0.5 / e).powi(234);
            assert!((r.f("half") - chance * n as f64).abs() < 7. * (chance * n as f64).sqrt());
        }
    });
    visit("returns", |r| {
        near(r.f("net"), r.f("energy") - r.f("initial"));
        near(r.f("net"), r.f("forward") - r.f("reverse"));
        assert!(
            r.f("error") < 1e-8 && r.f("peak") >= r.f("energy") && r.f("after") <= r.f("energy")
        );
        if r.s("rig") == "tuned"
            && matches!(
                r.s("case"),
                "both" | "opposite" | "difference" | "cold_difference"
            )
        {
            near(0., r.f("f_gap"));
            near(0., r.f("hand_gap"));
        }
    });
}
pub fn check() {
    predecessor();
    books();
    populations();
    follow();
    intervals();
    nonlinear();
    println!("Matched Murmur, signed accounts, predictions, counts and excursion dates");
}
fn intervals() {
    visit("intervals", |r| {
        let true_value = r.f("truth");
        assert!(r.u("forced") <= r.u("active") && r.u("unknown") <= r.u("forced"));
        assert!(r.u("identified") <= r.u("ticks") && r.f("miss") < 1e-11);
        assert!(r.f("either_low") <= r.f("lower") + 1e-10);
        assert!(r.f("lower") <= true_value + 1e-10 && r.f("upper") >= true_value - 1e-10);
        assert!(r.f("upper") <= r.f("either_high") + 1e-10);
        if r.f("quantum") == 0. {
            assert_eq!(r.u("unknown"), r.u("active"));
            near(true_value, r.f("stable"));
            near(true_value, r.f("raw"));
        }
        if r.s("order") != "mixed" {
            let mut matched = false;
            visit("meter", |old| {
                if old.s("material") == "standard"
                    && old.s("case") == r.s("case")
                    && old.u("rate") == r.u("rate")
                    && old.yes("swap") == (r.s("order") == "probe")
                    && old.s("law") == "exact"
                    && old.s("quantum") == r.s("quantum")
                {
                    matched = true;
                    near(old.f("true_net"), true_value);
                    near(old.f("net"), r.f("raw"));
                    assert_eq!(old.u("opposed"), r.u("raw_flips"));
                }
            });
            assert!(matched);
        }
    });
}
fn nonlinear() {
    visit("joints", |r| {
        near(r.f("port"), r.f("out") - r.f("back"));
        near(r.f("net"), r.f("forward") - r.f("reverse"));
        assert!(r.f("error") < 1e-8 && r.f("reversal") < 1e-8);
        if r.s("case") == "difference" {
            near(r.f("f_gap"), 0.);
        }
        if r.s("rig") != "short_c"
            && r.s("case") == "opposite"
            && r.yes("cold")
            && r.s("law") != "same"
        {
            near(r.f("f_gap"), 0.);
            near(r.f("hand"), 0.);
        }
    });
    let mut hits = 0;
    visit("mixtures", |r| {
        let n = r.u("n");
        assert_eq!(n, 256);
        assert!(r.f("error") < 1e-8);
        let c = r.s("case");
        if c == "blank" {
            hits = r.u("hit");
            assert!(r.f("net").abs() <= 7. * r.f("se"));
            assert!(r.f("port").abs() <= 7. * r.f("port_se"));
        }
        assert_eq!(hits + r.u("extra"), r.u("hit") + r.u("lost"));
        if c == "difference" || c == "blank" || c == "opposite" && r.s("law") == "linear" {
            assert_eq!(r.u("seen") + r.u("noticed"), 0);
            near(r.f("effect"), 0.);
        }
        assert!(r.u("mark") <= r.u("hit") && r.u("helps") + r.u("hurts") <= n);
    });
}
