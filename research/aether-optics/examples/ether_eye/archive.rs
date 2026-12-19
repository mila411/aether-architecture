//! Laboratory cross-checks of saved observations. Never linked into the
//! standalone reader. Compute each record before consulting the label.
use super::{parse, record, summary, Film};
use std::collections::HashMap;

type Lab = HashMap<&'static str, &'static str>;

fn cases(light: &'static str, lab: &'static str) -> Vec<(Film, Lab)> {
    let mut rows = light.lines();
    let mut answer = lab.lines();
    assert_eq!(rows.next().unwrap(), record::header());
    let keys: Vec<_> = answer.next().unwrap().split(',').collect();
    assert_eq!(rows.clone().count(), answer.clone().count());
    rows.zip(answer)
        .map(|(trace, label)| {
            let film = parse(trace).unwrap();
            let values: Vec<_> = label.split(',').collect();
            assert_eq!(keys.len(), values.len());
            let meta: Lab = keys.iter().copied().zip(values).collect();
            assert_eq!(keys.len(), meta.len());
            (film, meta)
        })
        .collect()
}

fn ordinary() -> Vec<(Film, Lab)> {
    cases(
        include_str!("../../../../docs/records/eye_light.csv"),
        include_str!("../../../../docs/records/eye_lab.csv"),
    )
}

fn value(row: &Lab, key: &str) -> f64 {
    let x = row[key].parse::<f64>().unwrap();
    assert!(x.is_finite());
    x
}

fn agree(a: Film, b: Film, sign: f64) {
    for (s, t) in a.into_iter().zip(b) {
        for (x, y) in s.unwrap().into_iter().zip(t.unwrap()) {
            assert!((x - sign * y).abs() < 1e-16);
        }
    }
}

#[test]
fn a_dark_plane_does_not_imply_an_unchanged_response() {
    let data = ordinary();
    assert_eq!(data.len(), 115);
    for &(film, ref row) in &data {
        assert_eq!(value(row, "pre_marks"), 0.);
        assert_eq!(value(row, "pre_plane"), 0.);
        assert!(value(row, "min_spin") > 0.01);
        assert_eq!(row["unfinished"], "0");
        if row["probe"] == "none" || row["g"] == "0" {
            assert_eq!(film, [None; 3]);
        }
        if row["probe"] == "split"
            && row["offset"] == "0"
            && row["shift"] == "0"
            && row["imbalance"] == "0"
        {
            assert!(film[1].is_none());
        }
    }
    for mode in ["one", "split"] {
        let get = |amp: &str| {
            data.iter()
                .find(|(_, r)| {
                    r["side"] == "49"
                        && r["offset"] == "2"
                        && r["amplitude"] == amp
                        && r["probe"] == mode
                        && r["g"] == "0.2"
                        && r["clear"] == "0"
                        && r["fresh"] == "0"
                        && r["delay"] == "8"
                        && r["shift"] == "0"
                        && r["imbalance"] == "0"
                        && r["strength"] == "0.01"
                })
                .unwrap()
                .0
        };
        agree(get("1"), get("-1"), 1.);
    }
    let mut copies = 0;
    for (film, row) in data {
        if row["side"] == "97" && row["offset"] == "2" && row["probe"] == "split" {
            copies += 1;
            let completely_reset = row["clear"] == "2" && row["fresh"] == "1";
            assert_eq!(film[1].is_none(), completely_reset);
        }
    }
    assert_eq!(copies, 6);
}

#[test]
fn score_the_unseen_preparations_with_the_original_thresholds() {
    // The first two thresholds are midpoints of the two original
    // 73³ calibration readings. Do not readjust them for a new seed.
    let mut counts = [[[0_usize; 2]; 4]; 2];
    for (film, row) in ordinary() {
        let [_, m, _, _, ratio, parity, _, _] = summary(film, 0.);
        let event = summary(film, 1e-7)[1].is_some_and(|x| x > 0.);
        let band = match row["seed"] {
            "0.00999" | "0.01001" => 0,
            "0.009" | "0.011" => 1,
            _ => continue,
        };
        let off = row["offset"] != "0";
        let lit = row["amplitude"] != "0";
        let mut score = |i: usize, matches: bool| {
            counts[band][i][0] += usize::from(matches);
            counts[band][i][1] += 1;
        };
        if row["probe"] == "one" {
            if !off {
                score(0, (m.unwrap() > 0.00012474571374845) == lit);
                score(1, (ratio.unwrap() < 1.0580267451965) == lit);
            }
            score(2, (parity.unwrap() > 1e-4) == off);
        } else {
            score(3, event == off);
        }
    }
    assert_eq!(counts[0], [[4, 4], [4, 4], [6, 6], [6, 6]]);
    assert_eq!(counts[1], [[2, 4], [2, 4], [6, 6], [6, 6]]);
}

#[test]
fn reflection_preserves_or_reverses_the_entire_signed_record() {
    let rows = cases(
        include_str!("../../../../docs/records/eye_twins_light.csv"),
        include_str!("../../../../docs/records/eye_twins_lab.csv"),
    );
    assert_eq!(rows.len(), 24);
    for pair in rows.chunks_exact(2) {
        let [(a, x), (b, y)] = pair else {
            unreachable!()
        };
        assert_eq!((x["offset"], y["offset"]), ("2", "-2"));
        assert_eq!(x["probe"], y["probe"]);
        for key in [
            "pre_optical",
            "pre_clock_gap",
            "pre_length_gap",
            "pre_local_gap",
            "launch",
        ] {
            assert!(value(x, key) < 1e-13);
        }
        assert!(value(x, "pre_current_gap") > 1e-4);
        match x["probe"] {
            "even" => agree(*a, *b, 1.),
            "odd" => agree(*a, *b, -1.),
            "upper" => assert_ne!(a[1], b[1]),
            _ => panic!("unknown illumination"),
        }
    }
}

fn axes() -> Vec<(Film, Lab)> {
    cases(
        include_str!("../../../../docs/records/eye_axes_light.csv"),
        include_str!("../../../../docs/records/eye_axes_lab.csv"),
    )
}

#[test]
fn exchanging_the_early_axis_keeps_the_ruler_and_reverses_the_later_tilt() {
    let data = axes();
    assert_eq!(data.len(), 62);
    let mut matched = 0;
    for (film, row) in &data {
        for key in ["pre_optical", "column_change", "launch"] {
            assert_eq!(value(row, key), 0.);
        }
        if row["past"] != "none" {
            for key in [
                "local_gap",
                "clock_gap",
                "length_gap",
                "position_gap",
                "current_gap",
            ] {
                assert!(value(row, key) < 1e-13);
            }
        }
        if row["keep"] == "mean"
            || row["g"] == "0"
            || row["strength"] == "0"
            || (row["past"] == "none" && row["imbalance"] == "0")
        {
            assert_eq!(*film, [None; 3]);
        }
        if row["keep"] == "far" {
            assert_eq!(value(row, "excursion"), 0.);
            assert!(value(row, "peak_rate") > 1e-8);
            assert!(film[1].is_some());
        }
        if row["past"] == "x"
            && row["keep"] == "live"
            && row["amplitude"] == "1"
            && row["strength"] == "0.01"
            && row["g"] == "0.2"
        {
            let other = data
                .iter()
                .find(|(_, r)| {
                    r["past"] == "y"
                        && [
                            "side",
                            "width",
                            "ticks",
                            "seed",
                            "g",
                            "amplitude",
                            "strength",
                        ]
                        .iter()
                        .all(|k| r[*k] == row[*k])
                })
                .unwrap();
            agree(*film, other.0, -1.);
            let read_middle = |f: Film| summary([None, f[1], None], 0.)[7].unwrap();
            assert!(read_middle(*film) > 0.);
            assert!(read_middle(other.0) < 0.);
            matched += 1;
        }
    }
    assert!(matched >= 6);
}

#[test]
fn delayed_probes_reproduce_the_same_instant_without_changing_the_past() {
    let data = axes();
    let delayed = cases(
        include_str!("../../../../docs/records/eye_delay_light.csv"),
        include_str!("../../../../docs/records/eye_delay_lab.csv"),
    );
    assert_eq!(delayed.len(), 34);
    let mut matches = 0;
    for (film, row) in delayed {
        assert_eq!(value(&row, "pre_optical"), 0.);
        assert_eq!(value(&row, "launch"), 0.);
        assert!(value(&row, "old_work") > 0.);
        assert!(
            (value(&row, "local_light") / value(&row, "old_work") - value(&row, "fraction")).abs()
                < 1e-12
        );
        // The same early axis produces opposite m4 signs at two delays.
        if row["side"] == "219" && row["keep"] == "live" {
            let m4 = summary([None, film[1], None], 0.)[7].unwrap();
            match row["delay"] {
                "8" => assert!(m4 > 0.),
                "20" => assert!(m4 < 0.),
                _ => unreachable!(),
            }
        }
        if row["delay"] == "8" && row["side"] != "219" {
            let other = data
                .iter()
                .find(|(_, r)| {
                    r["past"] == "x"
                        && r["seed"] == "0.01"
                        && r["g"] == "0.2"
                        && r["strength"] == "0.01"
                        && ["side", "width", "ticks", "keep"]
                            .iter()
                            .all(|k| r[*k] == row[*k])
                })
                .unwrap();
            agree(film, other.0, 1.);
            matches += 1;
        }
    }
    assert_eq!(matches, 6);
}
