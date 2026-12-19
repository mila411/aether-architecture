//! Test the claims on file. The law and optical boundary have separate live tests.
use super::{find, n, rows, Row};

macro_rules! table {
    ($name:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/resonance/",
            $name,
            ".csv"
        )))
    };
}
fn sum(rs: &[Row], case: &str, k: &str) -> f64 {
    rs.iter()
        .filter(|r| r["case"] == case)
        .map(|r| n(r, k))
        .sum()
}

#[test]
fn the_readout_has_a_floor_and_accepts_strangers() {
    let mem = table!("memory");
    let sample = |case, gap| find(&mem, &[("case", case), ("gap", gap), ("cut", "0.4")]);
    for r in &mem {
        let paired = (n(r, "wins") + n(r, "ties") / 2.) / n(r, "trials");
        assert!((n(r, "paired") - paired).abs() < 1e-8);
        if r["case"] == "silent" {
            assert_eq!(paired, 0.5);
        }
    }
    let m = sample("shared", "0");
    assert_eq!((m["wins"], m["hit"], m["false_hit"]), ("189", "199", "114"));
    assert_eq!(sample("repeat", "0")["wins"], "239");
    assert_eq!(sample("erased", "0")["ties"], "256");
    assert_eq!(sample("shared", "64")["wins"], "133");
    let recent = table!("stream")
        .into_iter()
        .filter(|r| r["age"] == "0_2")
        .collect::<Vec<_>>();
    for case in ["shared", "open", "own", "silent"] {
        assert_eq!(sum(&recent, case, "choices"), 1086.);
    }
    assert_eq!(sum(&recent, "shared", "half_points"), 1182.);
    assert_eq!(sum(&recent, "open", "half_points"), 1540.);
}

#[test]
fn the_frozen_graph_is_neither_permanent_nor_a_light_barrier() {
    let maps = table!("space");
    for r in &maps {
        assert!(n(r, "kept") <= n(r, "edges").min(n(r, "edges_end")));
        assert!(n(r, "closed") <= n(r, "wedges"));
        assert_eq!(
            n(r, "near") + n(r, "far"),
            n(r, "n") * (n(r, "end") - n(r, "start"))
        );
        if r["case"] == "silent" {
            assert_eq!(n(r, "edges"), 0.);
        }
    }
    let short = maps
        .into_iter()
        .filter(|r| r["n"] == "32" && r["cut"] == "0.4" && r["end"] == "4")
        .collect::<Vec<_>>();
    assert_eq!(sum(&short, "shared", "edges"), 683.);
    assert_eq!(sum(&short, "shared", "kept"), 509.);
    assert_eq!(sum(&short, "erased", "kept"), 0.);
    let pulse = table!("pulse");
    for rows in pulse.chunks_exact(5) {
        let mut light = n(&rows[0], "field");
        let mut count = 0.;
        for r in rows {
            assert_eq!(
                (r["case"], r["seed"], r["end"], r["field"]),
                (
                    rows[0]["case"],
                    rows[0]["seed"],
                    rows[0]["end"],
                    rows[0]["field"]
                )
            );
            count += n(r, "grains");
            light += n(r, "absorbed");
        }
        assert_eq!(count, 32.);
        assert!((light - 1.).abs() < 1e-10);
    }
    let per = |case, band| {
        let rs = pulse
            .iter()
            .filter(|r| r["case"] == case && r["band"] == band && r["end"] == "64");
        rs.clone().map(|r| n(r, "absorbed")).sum::<f64>() / rs.map(|r| n(r, "grains")).sum::<f64>()
    };
    assert!(per("shared", "one") > 4. * per("shared", "two"));
    assert!(per("shared", "unreachable") > 0.);
    assert!(per("open", "unreachable") > per("open", "one"));
    let indirect = table!("indirect");
    for (case, wins) in [("shared", 80), ("erased", 55), ("open", 69)] {
        let pairs = indirect.iter().filter(|r| {
            r["case"] == case && n(r, "seed") > 456. && n(r, "two") > 0. && n(r, "far") > 0.
        });
        assert_eq!(pairs.clone().count(), 136);
        assert_eq!(
            pairs
                .filter(|r| n(r, "heat_two") / n(r, "two") > n(r, "heat_far") / n(r, "far"))
                .count(),
            wins
        );
    }
}

#[test]
fn mirror_and_swapped_worlds_do_not_favour_a_storage_slot() {
    let t = table!("twins");
    let mut splits = 0;
    for r in &t {
        let split = r["blue_a"] != r["blue_b"];
        if r["case"] == "shelter" {
            for k in ["same_body", "same_partners", "same_fields", "same_input"] {
                assert_eq!(r[k], "true");
            }
            let s = find(&t, &[("case", "swapped"), ("seed", r["seed"])]);
            for (a, b) in [
                ("second_a", "second_b"),
                ("x_a", "x_b"),
                ("blue_a", "blue_b"),
            ] {
                assert_eq!((r[a], r[b]), (s[b], s[a]));
            }
            assert!(!r["second_a"].is_empty() && !r["second_b"].is_empty());
            splits += usize::from(split);
        }
        if matches!(
            r["case"],
            "mirror" | "hot_mirror" | "erased" | "own" | "no_drive" | "damped" | "original"
        ) {
            assert!(!split);
        }
    }
    assert_eq!(splits, 29);
    for r in table!("gain") {
        assert_eq!(
            n(&r, "neither") + n(&r, "only_a") + n(&r, "only_b") + n(&r, "both"),
            n(&r, "trials")
        );
        assert_eq!(
            n(&r, "one_64") + n(&r, "none_64") + n(&r, "both_64"),
            n(&r, "trials")
        );
        if r["history"] == "mirror" {
            for k in [
                "only_a", "only_b", "one_2", "one_4", "one_8", "one_16", "one_32", "one_64",
            ] {
                assert_eq!(r[k], "0");
            }
        }
    }
    let double = table!("double");
    for r in &double {
        assert_eq!(
            n(r, "cohort"),
            n(r, "neither") + n(r, "only_a") + n(r, "only_b") + n(r, "both")
        );
        assert!(n(r, "one_same_input") <= n(r, "only_a") + n(r, "only_b"));
    }
    for case in ["exact", "erased", "damped", "original"] {
        assert_eq!(
            sum(&double, case, "only_a") + sum(&double, case, "only_b"),
            0.
        );
    }
    assert_eq!(sum(&double, "switch", "one_same_input"), 3.);
    assert_eq!(sum(&double, "switch", "only_a"), 3.);
    assert_eq!(sum(&double, "swapped", "only_b"), 3.);
}

#[test]
fn crossing_a_threshold_and_emitting_at_a_crest_are_distinct() {
    let d = table!("duration");
    let lone = d.iter().filter(|r| {
        r["case"] == "middle" && (r["second_a"].is_empty() != r["second_b"].is_empty())
    });
    assert_eq!(lone.clone().count(), 4);
    let mut equal = lone.filter(|r| r["same_input"] == "true" && r["same_fields"] == "true");
    let r = equal.next().unwrap();
    assert!(equal.next().is_none());
    assert_eq!(
        (
            r["seed"],
            r["second_a"],
            r["second_b"],
            r["cross_a"],
            r["cross_b"]
        ),
        ("113", "2", "", "19", "35")
    );
    let latch = find(&d, &[("case", "latched"), ("seed", "113")]);
    assert_eq!((latch["second_a"], latch["second_b"]), ("2", "2"));
    let long = table!("runout");
    for r in &long {
        assert!(n(r, "energy_error") < 1e-10);
    }
    let b = find(
        &long,
        &[("case", "middle"), ("interval", "8192"), ("eye", "b")],
    );
    assert!(n(b, "crest_peak") < 0.72 && n(b, "fuel") > 0.1 && b["second"].is_empty());
    for (t, k) in [(table!("witness"), 18), (table!("remnant"), 37)] {
        let (mut output, mut input) = (None, None);
        for pair in t.chunks_exact(2) {
            let (a, b) = (&pair[0], &pair[1]);
            assert_eq!(a["contact"], b["contact"]);
            let contact = n(a, "contact") as usize;
            if a["out_probe"] != b["out_probe"] {
                output.get_or_insert(contact);
            }
            if ["in_pilot", "in_probe", "in_red"]
                .iter()
                .any(|&c| a[c] != b[c])
            {
                input.get_or_insert(contact);
            }
        }
        assert_eq!(output, Some(k));
        assert!(input.unwrap() > k);
    }
}

#[test]
fn an_unpaired_history_is_a_real_restriction_on_the_diagnosis() {
    let all = table!("free");
    for r in &all {
        let k = n(r, "complete");
        assert!(k <= n(r, "born"));
        assert_eq!(n(r, "pairs"), k * (k - 1.) / 2.);
        assert_eq!(
            (r["same_body"], r["same_input"], r["one_same"]),
            ("0", "0", "0")
        );
    }
    let late = all
        .into_iter()
        .filter(|r| r["offers"] == "24576" && r["bin"] == "0" && r["units"] == "1")
        .collect::<Vec<_>>();
    assert_eq!(sum(&late, "selective", "pairs"), 2112.);
    assert_eq!(sum(&late, "selective", "split"), 1021.);
    assert_eq!(sum(&late, "open", "same_launch"), 11.);
}
