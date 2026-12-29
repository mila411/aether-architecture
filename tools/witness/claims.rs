//! Reconstruct votes from physical contacts, the dark interval from
//! simultaneous states and the recoil contribution from matched light.
use super::*;
fn marks(group: &[&Row], key: &str) -> bool {
    assert_eq!(group.len(), 4);
    group
        .iter()
        .enumerate()
        .all(|(i, r)| &r[key] == if i < 2 { "LIP" } else { "ROOF" })
}
fn control() {
    let arms = rows("carriage");
    let standards = rows("standards");
    let trials = rows("throws");
    let scores = rows("votes");
    let mut fine = 0;
    for s in &standards {
        assert_eq!(s.u("qualified"), 1);
        let mut control = [0.; 4];
        for device in ["parked", "slide", "reverse"] {
            let group = arms
                .iter()
                .filter(|r| r.key() == s.key() && &r["device"] == device)
                .collect::<Vec<_>>();
            for (i, r) in group.iter().enumerate() {
                assert_eq!(&r["past"], PAST[i]);
                if device == "parked" {
                    control[i] = r.f("energy")
                }
                if device == "slide" {
                    assert_eq!(control[i], r.f("energy"))
                }
            }
            assert_eq!(s.u(device), usize::from(marks(&group, "stop")));
        }
        if let Some(test) = scores.iter().find(|r| r.key() == s.key()) {
            assert_eq!(s.u("solo"), test.u("solo"));
            assert_eq!(s.u("free"), test.u("ideal"));
            for name in [
                "solo", "twin", "off", "unpaid", "retimed", "light", "heavy", "halves",
            ] {
                let g = trials
                    .iter()
                    .filter(|x| x.key() == s.key() && &x["device"] == name)
                    .collect::<Vec<_>>();
                assert_eq!(test.u(name), usize::from(marks(&g, "stop")));
                if name == "solo" && s.wide() {
                    let gap = g[2].f("energy").min(g[3].f("energy"))
                        - g[0].f("energy").max(g[1].f("energy"));
                    assert!(gap > 0.);
                    close(test.f("energy_gap"), gap, 1e-16);
                }
            }
            let case = &s["case"];
            if case == "base" {
                assert_eq!(s.u("free"), usize::from(s.u("n") >= 32));
                assert_eq!(s.u("solo"), usize::from(matches!(s.u("n"), 56 | 64 | 72)));
                assert_eq!(s.u("slide"), usize::from(s.u("n") >= 48));
                assert_eq!(test.u("twin"), 0)
            } else {
                assert_eq!(s.u("slide"), 0)
            }
        } else {
            fine += 1;
            assert_eq!([s.u("solo"), s.u("parked"), s.u("slide")], [0, 0, 1])
        }
        assert_eq!(s.u("slide"), s.u("reverse"))
    }
    assert_eq!(fine, 12);
    for group in trials.chunks_exact(32) {
        let select = |label: &str| {
            group
                .iter()
                .filter(|x| &x["device"] == label)
                .collect::<Vec<_>>()
        };
        for (one, two) in select("solo").iter().zip(select("halves")) {
            for k in ["R", "T", "hit", "total_heat", "stored"] {
                assert_eq!(one.f(k), two.f(k))
            }
            assert_eq!(&one["stop"], &two["stop"]);
            assert_eq!(one.f("energy"), 2. * two.f("energy"));
        }
    }
    let share = rows("sharing");
    for r in rows("bounds") {
        assert!(r.f("margin_low") > 0. && r.f("margin_high") < 0.);
        let (l, h) = (r.f("bracket_lo"), r.f("bracket_hi"));
        assert!(h > l && h - l < 4e-13);
        if r.u("n") == 64 {
            for v in &share {
                assert_eq!(v.f(&r["past"]) > 0., v.f("scale") < l)
            }
        }
    }
    for r in rows("paths") {
        close(
            0.5 * r.f("v").powi(2) + 0.2 * r.f("x").powi(2),
            r.f("strain_and_motion"),
            1e-17,
        )
    }
    for r in rows("slide") {
        close(
            r.f("roof"),
            0.027539158376496675 + 2.75 * (r.f("y") - 0.32).max(0.),
            1e-16,
        );
        if r.u("pinned") == 1 {
            assert_eq!(r.f("u"), 0.)
        }
    }
}
fn hand() {
    for r in rows("loss") {
        assert!(r.f("error") < 1e-12 && r.f("transfer_error") < 1e-13);
        if !r.wide() {
            assert_eq!(r.u("hand"), 0);
            continue;
        }
        if r.u("substeps") == 1 && &r["order"] == "first" {
            assert_eq!(
                r.u("hand") > 0,
                matches!(&r["limit"], "0.001" | "0.1" | "1")
            )
        }
        if r.f("limit") >= 0.1 {
            assert!(r.u("hand") > 0 && r.u("quiet") > r.u("hand") && r.u("quiet") < r.u("next"));
            assert!(r.u("again") >= r.u("next") && r.u("rest") > r.u("again"));
            assert!(r.f("slack") > 0.);
        }
    }
    let traces = rows("trace");
    for pair in traces.chunks_exact(2) {
        let (x, y) = (&pair[0], &pair[1]);
        let k = x.u("k");
        assert_eq!(y.u("k"), k);
        if &x["limit"] == "0.01" {
            for c in ["x_R", "v_R", "x_T", "v_T"] {
                assert_eq!(&x[c], &y[c])
            }
            if k == 1495 {
                assert_ne!(x.f("R"), y.f("R"))
            }
        } else if (1609..=1973).contains(&k) {
            for r in pair {
                for c in ["x_R", "v_R", "x_T", "v_T", "R", "T"] {
                    assert_eq!(r.f(c).to_bits(), 0)
                }
            }
        }
    }
}
// A post-measurement regularity. Groups have a common optical history,
// grid and contact convention. Only the pressure varies within a group.
fn reports(words: &[Row]) {
    let mut groups = BTreeMap::new();
    let mut roads = BTreeMap::new();
    for r in words.iter().filter(|r| r.wide()) {
        let key = (r.key(), &r["past"], &r["edge"], r.u("substeps"));
        let pressures = groups.entry(key).or_insert_with(BTreeMap::new);
        assert!(pressures.insert(&r["pressure"], r).is_none());
        if &r["edge"] == "start" && r.u("substeps") == 1 {
            let road = roads
                .entry((r.key(), &r["pressure"]))
                .or_insert_with(BTreeMap::new);
            assert!(road.insert(&r["past"], r).is_none());
        }
    }
    assert_eq!(groups.len(), 272 + 80);
    for group in groups.values() {
        let first = group["0"];
        assert_eq!(group.len(), 4);
        for (limit, lip, roof) in [
            ("0", "LRRRRR", "RLRRR"),
            ("0.01", "LRRRR", "RLRRR"),
            ("0.1", "LRRRL", "RRR"),
            ("1", "L", "R"),
        ] {
            let r = group[limit];
            for field in ["release", "mark", "word", "heat"] {
                assert_eq!(&r[field], &first[field]);
            }
            let sequence: String = r["sequence"]
                .split('.')
                .map(|s| s.chars().last().unwrap())
                .collect();
            assert_eq!(
                sequence,
                match &r["word"] {
                    "LIP" => lip,
                    "ROOF" => roof,
                    _ => panic!("missing first impact"),
                }
            );
        }
    }
    for (limit, expected) in [
        ("0", [68, 143, 9, 68, 0, 0]),
        ("0.01", [68, 143, 9, 68, 0, 0]),
        ("0.1", [68, 143, 9, 9, 46, 0]),
        ("1", [68, 143, 9, 9, 0, 9]),
    ] {
        let mut tally = [0usize; 6];
        for ((_, pressure), roads) in &roads {
            if *pressure != limit {
                continue;
            }
            let reports = PAST.map(|past| roads[past]["sequence"].matches('L').count());
            tally[0] += 1;
            tally[1] += roads.values().filter(|w| &w["word"] == "LIP").count();
            tally[2] += usize::from(roads["once"]["word"] != roads["late"]["word"]);
            tally[3] += usize::from(reports[3] > 0);
            tally[4] += usize::from(reports[1] > 1);
            tally[5] += usize::from(reports == [1, 1, 0, 0]);
        }
        assert_eq!(tally, expected);
    }
    println!("Verified four pressure sweeps on 272 histories and 80 contact controls. All 272 unbraked runs yield exactly one PRESS.");
}
fn flight() {
    let words = rows("words");
    reports(&words);
    for (r, g) in rows("flight").iter().zip(words.chunks_exact(4)) {
        assert!(r.f("error") < 1e-12);
        let mut count = 0;
        let mut lips = 0;
        for (j, w) in g.iter().enumerate() {
            assert_eq!(&w["past"], PAST[j]);
            assert_eq!(w.key(), r.key());
            for key in ["pressure", "edge", "substeps"] {
                assert_eq!(&w[key], &r[key])
            }
            if !r.wide() {
                assert_eq!(&w["sequence"], "-");
                continue;
            }
            let mut last = 0;
            for token in w["sequence"].split('.') {
                let (tick, side) = token.split_at(token.len() - 1);
                let tick = tick.parse().unwrap();
                assert!(tick > last && matches!(side, "L" | "R"));
                if last == 0 {
                    assert_eq!(tick, w.u("mark"));
                    assert_eq!(side == "L", &w["word"] == "LIP");
                    assert!(w.f("heat") > 0.)
                }
                last = tick;
                count += 1;
                lips += usize::from(side == "L");
            }
        }
        assert_eq!((count, lips), (r.u("contacts"), r.u("all_lips")));
        if r.wide() && r.f("pressure") == 1. {
            assert!(r.u("quiet") > g[1].u("mark").max(g[2].u("mark")));
            assert_eq!(r.u("last_quiet") + 1, r.u("next"));
            assert_eq!(r.u("again"), r.u("next"));
            assert_eq!(r.u("hand_again"), 0);
            if r.primary() {
                assert_eq!((r.u("quiet"), r.u("last_quiet")), (1956, 1973));
                assert_eq!((&g[1]["word"], &g[2]["word"]), ("LIP", "ROOF"));
            }
        } else {
            assert_eq!(r.u("quiet"), 0)
        }
    }
    let mut common = Vec::new();
    let planes = rows("planes");
    for pair in rows("guide").chunks_exact(2) {
        let k = pair[0].u("k");
        let quiet = pair.iter().all(|r| {
            r.u("k") == k
                && &r["guide"] == "drive"
                && ["R", "T", "x", "v", "x_R", "v_R", "x_T", "v_T"]
                    .iter()
                    .all(|c| r.f(c).to_bits() == 0)
        });
        if quiet && k > 1797 && k < 1974 {
            assert!(!planes.iter().any(|p| p.primary() && p.u("k") == k));
            assert_ne!(pair[0].f("axial"), pair[1].f("axial"));
            assert_ne!(pair[0].f("heat"), pair[1].f("heat"));
            common.push(k)
        }
    }
    assert_eq!(common, (1956..=1973).collect::<Vec<_>>());
    for quad in rows("cross").chunks_exact(4) {
        for i in 0..2 {
            let a = &quad[i];
            let b = &quad[i + 2];
            assert_eq!(&a["light"], &b["light"]);
            assert_ne!(&a["body"], &b["body"]);
            for (name, rot) in [("first_e", "first_R"), ("total_e", "end_R")] {
                let e = a.f(name);
                assert_eq!(e, b.f(name));
                let expected = -e * (a.f("axial") - b.f("axial")) / 64.;
                let (u, v) = (a.f(rot), b.f(rot));
                close((u - v) * (u + v), expected, 5e-13 * e);
                if a.primary() {
                    assert!(u > v)
                }
            }
        }
        for r in quad {
            assert!(r.f("peak_R") < 0.15 && r.u("restarted") == 0)
        }
    }
}
pub fn verify() {
    control();
    hand();
    flight();
    println!("Checked the fixed and moving stops, independent loss controls, all 18 quiet sections and matched suffixes.")
}
