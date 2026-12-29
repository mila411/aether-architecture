//! Test observability at the common section, separately from the
//! temporal record of a laboratory that witnessed the earlier stroke.
use super::*;

fn cross() {
    let traces = table("trace");
    let mut dark = Vec::new();
    let mut visible = Vec::new();
    let mut history = BTreeMap::new();
    for t in &traces {
        if &t["device"] == "recall" {
            assert!(history.insert((&t["past"], t.u("k")), t).is_none());
        }
    }
    let mut pair = Vec::new();
    for k in 1496..1974 {
        let v = PAST.map(|p| history[&(p, k)]);
        for x in v {
            assert_eq!(x.f("light"), 0.)
        }
        let zero = |r: &&Row| {
            &r["guide"] == "drive"
                && ["x", "v", "R", "T", "x_R", "v_R", "x_T", "v_T"]
                    .iter()
                    .all(|c| r.f(c).to_bits() == 0)
        };
        if k <= 1797 {
            continue;
        }
        if v[1..3].iter().all(zero) {
            pair.push(k)
        }
        if v.iter().all(zero) {
            assert_ne!(v[1].f("axial"), v[2].f("axial"));
            assert_ne!(v[1].f("heat"), v[2].f("heat"));
            for r in v {
                assert!(r.f("strain") + 0.5 * r.f("u").powi(2) > 0.)
            }
            dark.push(k)
        }
        if k >= 1956
            && v.iter().enumerate().all(|(i, r)| {
                if i < 2 {
                    r.f("x") >= CLEAR
                } else {
                    r.f("x") <= -CLEAR
                }
            })
        {
            for r in v {
                assert_eq!((r.f("y"), r.f("u")), (0., 0.))
            }
            visible.push(k)
        }
    }
    assert_eq!(pair, (1956..=1963).collect::<Vec<_>>());
    assert_eq!(dark, (1956..=1962).collect::<Vec<_>>());
    assert_eq!(visible, (1967..=1973).collect::<Vec<_>>());
    let mut crossed = BTreeSet::new();
    for r in table("cross") {
        assert!(crossed.insert(r.key(3)));
        let host = &r["observer"];
        let donor = &r["recipient"];
        let action = &r["operation"];
        let input = history[&(donor, 1956)];
        let flip = if action == "mirrored" { -1. } else { 1. };
        assert_eq!(r.f("axial"), history[&(host, 1956)].f("axial"));
        for col in ["u", "y"] {
            assert_eq!(r.f(col), flip * input.f(col))
        }
        close(
            r.f("stored"),
            input.f("strain") + 0.5 * input.f("u").powi(2),
            1e-18,
        );
        if action == "open" {
            assert_eq!(r.f("delivered"), 0.);
            for c in ["at", "speed", "x1967", "v1967", "x1973", "x2020"] {
                assert_eq!(r.f(c), 0.)
            }
        } else {
            assert!(r.f("delivered") > 0. && r.f("at") > 1956. && r.f("at") < 1967.);
            relative(r.f("stored"), r.f("delivered"), 1e-12);
            for (k, s, c) in [
                (1967, "x", "x1967"),
                (1967, "v", "v1967"),
                (1973, "x", "x1973"),
                (2020, "x", "x2020"),
            ] {
                assert_eq!(r.f(c), flip * history[&(donor, k)].f(s));
            }
        }
        assert_eq!(r.f("R2020") > 0., matches!(action, "ordinary" | "common"));
        assert!(r.f("error") < 1e-13)
    }
    assert_eq!(crossed.len(), 20);
}

fn strength() {
    let changes = table("changes");
    let mut jobs = BTreeMap::new();
    for group in changes.chunks_exact(4) {
        let first = &group[0];
        let k = &first["parameter"];
        for (i, line) in group.iter().enumerate() {
            assert_eq!(line.key(2), first.key(2));
            assert_eq!(&line["past"], PAST[i]);
            assert!(line.f("error") < 1e-12 && line.f("incoming") > 0.);
        }
        for (values, key) in [(&group[1..3], "pair"), (group, "four")] {
            let min = |c| values.iter().map(|r| r.u(c)).min().unwrap();
            let max = |c| values.iter().map(|r| r.u(c)).max().unwrap();
            let valid = min("until") >= max("quiet")
                && min("quiet") > 0
                && min("last") >= max("visible")
                && min("visible") > min("until")
                && values
                    .iter()
                    .all(|v| v.f("first_pass") == v.f("return") && v.f("work") > 0.);
            for v in group {
                assert_eq!(v.u(key), usize::from(valid))
            }
        }
        let v = jobs.entry(k).or_insert((0, 0));
        v.0 += 1;
        v.1 += first.u("four");
    }
    for (key, total, passed) in [
        ("mass", 121, 44),
        ("linear", 151, 21),
        ("cubic", 261, 61),
        ("loss", 101, 25),
        ("drag", 296, 7),
    ] {
        assert_eq!(jobs[key], (total, passed))
    }
}
pub fn verify() {
    cross();
    strength();
    println!("Verified seven common dark readings, 20 crossed continuations and 930 one-parameter trials.");
}
