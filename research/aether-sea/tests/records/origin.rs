//! Cross-table checks on the published runs. The optical interface
//! and local dynamics are exercised separately in the live tests.
use super::{find, n, rows, Row};
macro_rules! table {
    ($name:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/origin/",
            $name,
            ".csv"
        )))
    };
}

#[test]
fn the_contacts_that_formed_need_not_be_luminous() {
    let birth = table!("birth");
    let end = |name| find(&birth, &[("case", name), ("offers", "9600")]);
    let active = end("bind");
    for key in ["contacts", "captures", "links"] {
        assert_eq!(active[key], end("still")[key]);
    }
    assert_eq!(
        (active["links"], active["sources"], active["first_red"]),
        ("37", "23", "298")
    );
    assert_eq!(end("still")["flashes"], "0");
    assert_eq!(end("mix")["links"], "0");
    assert!(n(end("mix"), "flashes") > 0.);
    for r in &birth {
        assert!(n(r, "energy_error") < 1e-10 && n(r, "spin_error") < 1e-10);
        if r["case"] == "closed" {
            assert_eq!((r["contacts"], r["flashes"]), ("0", "0"))
        }
    }
    let log = table!("bonds");
    assert_eq!(log.iter().filter(|r| r["kind"] == "flash").count(), 23);
    assert_eq!(log.iter().filter(|r| r["kind"] == "bind").count(), 59);
    assert_eq!(log.iter().filter(|r| r["weight"] == "1").count(), 37);
    assert_eq!(
        log.iter().find(|r| r["kind"] == "flash").unwrap()["contact"],
        "135"
    );
}

#[test]
fn permeability_changes_what_can_be_seen_across_the_same_stored_graph() {
    let scale = table!("scale");
    for r in &scale {
        assert_eq!(n(r, "links"), n(r, "within1"));
        assert!(n(r, "within1") <= n(r, "within2") && n(r, "within2") <= n(r, "within3"));
        assert!(n(r, "within3") <= n(r, "connected") && n(r, "connected") <= n(r, "pairs"));
        assert_eq!(
            n(r, "shared") + n(r, "union"),
            n(r, "seen1") + n(r, "seen2")
        );
        if r["case"] == "bind" {
            let other = find(
                &scale,
                &[("case", "open"), ("n", r["n"]), ("seed", r["seed"])],
            );
            for key in [
                "links",
                "largest",
                "connected",
                "within2",
                "within3",
                "span",
            ] {
                assert_eq!(r[key], other[key]);
            }
        }
    }
    let leakage = table!("leak");
    let mut total = 0.;
    for r in leakage.iter().filter(|r| r["case"] == "bind") {
        let open = find(
            &leakage,
            &[("case", "open"), ("units", r["units"]), ("seed", r["seed"])],
        );
        for key in ["source", "within", "outside"] {
            assert_eq!(r[key], open[key]);
        }
        assert_eq!(n(r, "outside_red"), 0.);
        assert_eq!(n(r, "outside_hits"), 0.);
        assert_eq!(n(open, "outside_hits"), n(open, "outside"));
        total += n(r, "outside");
    }
    assert_eq!(total, 299.);
}

#[test]
fn the_same_motion_survives_another_linear_order_but_not_every_wakeup_rule() {
    let orders = table!("causal");
    assert_eq!(orders.len(), 16);
    for row in orders {
        let m = n(&row, "events");
        assert_eq!(n(&row, "ordered") + n(&row, "unrelated"), m * (m - 1.) / 2.);
        assert!(n(&row, "moved") > 700. && n(&row, "unrelated") > 10000.);
        assert_eq!((row["same_state"], row["same_light"]), ("true", "true"));
    }
    let release = table!("release");
    assert_eq!(release.len(), 32);
    for r in release {
        assert_eq!(r["same_state"], "true");
        assert!(n(&r, "energy_error") < 1e-10);
        match r["case"] {
            "cold" => assert_eq!(r["events"], "0"),
            "one" => assert_eq!((r["events"], r["participants"]), ("512", "2")),
            "grown" => {
                assert!((9.0..=28.0).contains(&n(&r, "events")));
                assert_eq!(r["remaining_pairs"], "0");
            }
            "forward" => {
                assert_eq!((r["events"], r["participants"]), ("512", "24"));
                assert!(n(&r, "red_readers") >= 20.);
            }
            _ => panic!(),
        }
    }
}

#[test]
fn the_optical_meter_has_no_return_before_the_causal_path() {
    let radar = table!("radar");
    assert_eq!(radar.len(), 23 * 22);
    let mut missing = [0; 3];
    for r in &radar {
        let mut last = n(r, "earliest");
        assert!(n(r, "contacts") >= 2. * n(r, "hops"));
        assert!(n(r, "contacts") >= n(r, "participations"));
        for (i, key) in ["first_low", "first", "first_high"].into_iter().enumerate() {
            if r[key].is_empty() {
                missing[i] += 1;
                last = f64::INFINITY;
            } else {
                assert!(n(r, key) >= last);
                last = n(r, key);
            }
        }
    }
    assert_eq!(missing, [0, 13, 359]);
    let at = |a, b| find(&radar, &[("source", a), ("mirror", b)]);
    assert_eq!((at("5", "19")["first"], at("19", "5")["first"]), ("6", "2"));
    assert_eq!(
        (
            at("5", "19")["participations"],
            at("19", "5")["participations"]
        ),
        ("30", "5")
    );
    let sky = table!("sky");
    assert!(sky
        .iter()
        .filter(|r| r["case"] == "bare")
        .all(|r| n(r, "red") == 0.));
    assert!(sky.iter().any(|r| r["case"] == "sky" && n(r, "red") > 0.));
}

#[test]
fn a_closed_triple_can_disqualify_every_positive_constant_clock_calibration() {
    let radar = table!("radar");
    let clocks = table!("clocks");
    for (name, key) in [
        ("normal", "first"),
        ("low", "first_low"),
        ("high", "first_high"),
        ("own", "participations"),
        ("events", "contacts"),
    ] {
        let sample = find(&clocks, &[("schedule", "0"), ("unit", name)]);
        if sample["i"].is_empty() {
            assert_eq!(sample["blocked"], "0");
            continue;
        }
        let [i, j, k] = ["i", "j", "k"].map(|id| sample[id]);
        let leg = |a, b| n(find(&radar, &[("source", a), ("mirror", b)]), key);
        let lo = (leg(i, j) - 1.) * (leg(j, k) - 1.) * (leg(k, i) - 1.);
        let hi = leg(j, i) * leg(k, j) * leg(i, k);
        assert!(lo >= hi && hi > 0.);
        assert_eq!((lo, hi), (n(sample, "lo"), n(sample, "hi")));
    }
    let normal = find(&clocks, &[("schedule", "0"), ("unit", "normal")]);
    assert_eq!((normal["lo"], normal["hi"]), ("168", "16"));
    assert_eq!((normal["blocked"], normal["triples"]), ("107", "1530"));
    assert!(clocks
        .iter()
        .filter(|r| r["unit"] == "low")
        .all(|r| n(r, "blocked") > 0.));
}

#[test]
fn a_source_can_darken_its_own_exposure() {
    let voices = table!("voices");
    assert_eq!(voices.len(), 12 * 17);
    let mut darkened = 0;
    let mut early = 0;
    for r in voices {
        let (all, a, b, c) = (
            n(&r, "together"),
            n(&r, "self_only"),
            n(&r, "others_only"),
            n(&r, "cross"),
        );
        assert!((all - a - b - c).abs() < 1e-11);
        assert!(c.abs() <= 2. * (a * b).sqrt() + 1e-11);
        if r["interval"] == "0" {
            assert_eq!(a, 0.);
            early += usize::from(all >= 1e-5);
        } else {
            darkened += usize::from(all < b);
        }
    }
    assert_eq!((early, darkened), (10, 55));
}

#[test]
fn silence_and_split_writes_are_distinct_and_can_coexist() {
    let services = table!("service");
    let standard = |row: &&Row| row["floor"] == "0.001" && row["patience"] == "3";
    let count = |name, key| {
        services
            .iter()
            .filter(standard)
            .filter(|r| r["case"] == name && n(r, key) > 0.)
            .count()
    };
    assert_eq!(count("live", "both"), 1);
    assert_eq!(count("pause", "after_resume"), 6);
    assert_eq!(count("pause", "unrelated"), 5);
    assert_eq!(count("delay", "unrelated"), 8);
    assert_eq!(count("crash", "both"), 0);
    assert_eq!(count("frozen", "outside_b"), 8);
    let records = table!("silence");
    for r in services.iter().filter(standard) {
        assert_eq!(r["armed_at_cut"], "true");
        assert_eq!(r["held_end"], "0");
        if matches!(r["case"], "pause" | "shutter") {
            assert!(n(r, "matching_crash") >= 48.);
        }
        if !matches!(r["seed"], "1" | "2") {
            continue;
        }
        let data = records
            .iter()
            .filter(|s| r["seed"] == s["seed"] && r["case"] == s["case"])
            .collect::<Vec<_>>();
        assert_eq!(data.len(), n(r, "marks") as usize);
        let mut w = aether_sea::origin::Watch::new(1e-3, 3).unwrap();
        let (mut both, mut conflicts) = (0., 0.);
        for s in data {
            let e = aether_sea::origin::Exposure {
                sent: [1., 0., 0.],
                received: [n(s, "pilot"), n(s, "probe"), n(s, "red")],
            };
            let promote = w.see(e).unwrap();
            assert_eq!(promote, s["write_a"] == "true");
            if n(s, "k") > 24. && promote && n(s, "writes_b") > 0. {
                both += 1.;
                conflicts += n(s, "unrelated");
            }
        }
        assert_eq!((both, conflicts), (n(r, "both"), n(r, "unrelated")));
    }
    let ex = |mode, k| find(&records, &[("case", mode), ("k", k), ("seed", "2")]);
    let pause = ex("pause", "50");
    assert_eq!(
        (pause["write_a"], pause["writes_b"], pause["unrelated"]),
        ("true", "1", "1")
    );
    assert_eq!(pause["red"], ex("crash", "50")["red"]);
    assert_eq!(ex("pause", "51")["prefix"], "true");
    assert_eq!(ex("pause", "52")["prefix"], "false");
}

#[test]
fn a_connected_double_keeps_every_record_until_symmetry_is_broken() {
    let cover = table!("cover");
    assert_eq!(cover.len(), 16);
    let mut checked = 0.;
    for d in cover {
        assert_eq!(d["same"], "true");
        assert_eq!(d["home"], "24");
        if d["case"] == "joined" {
            checked += n(&d, "compared");
            assert_eq!(d["reach"], "48");
            assert!(n(&d, "larger_radius") > n(&d, "radius"));
            assert!(n(&d, "first_request_red") > 1.);
            assert!(n(&d, "max_red_delta") > 1e-5);
        } else {
            assert_eq!(d["reach"], "24");
            assert_eq!((d["first_change"], d["first_request"]), ("", ""));
        }
    }
    assert_eq!(checked, 17562.);
    let samples = table!("twins");
    assert_eq!(samples.len(), 68);
    for r in &samples {
        assert_eq!(r["natural_24"], r["natural_48"]);
    }
    assert_eq!(samples.iter().filter(|s| s["extra_sent"] == "1").count(), 1);
    assert_eq!(samples[1]["extra_sent"], "1");
    let differs = |r: &&Row| (n(r, "active_24") - n(r, "active_48")).abs() >= 1e-5;
    assert_eq!(samples.iter().find(differs).unwrap()["interval"], "4");
}
