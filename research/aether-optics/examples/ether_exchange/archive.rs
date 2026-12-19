//! Laboratory checks. Only a test binary can consult both sheets and the
//! answer key. The reader never needs a simulator or an experiment label.
use super::*;
use std::collections::BTreeMap;

type Key = BTreeMap<&'static str, &'static str>;

fn lab(data: &'static str) -> Vec<Key> {
    let mut rows = data.lines();
    let keys = rows.next().unwrap().split(',').collect::<Vec<_>>();
    rows.map(|row| {
        let fields = row.split(',').collect::<Vec<_>>();
        assert_eq!(keys.len(), fields.len());
        let map: Key = keys.iter().copied().zip(fields).collect();
        assert_eq!(keys.len(), map.len());
        map
    })
    .collect()
}

fn x(row: &Key, name: &str) -> f64 {
    let v = row[name].parse::<f64>().unwrap();
    assert!(v.is_finite());
    v
}

fn read(csv: &str, quantum: f64) -> Vec<Trace> {
    lines(csv.as_bytes())
        .unwrap()
        .map(|s| parse(&s.unwrap(), quantum).unwrap())
        .collect()
}
fn rms(a: &Trace, b: &Trace) -> f64 {
    (a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>() / LEN as f64).sqrt()
}

macro_rules! book {
    ($trial:literal) => {
        [
            include_str!(concat!("../../../../docs/exchange/", $trial, "/a.csv")),
            include_str!(concat!("../../../../docs/exchange/", $trial, "/b.csv")),
            include_str!(concat!("../../../../docs/exchange/", $trial, "/lab.csv")),
        ]
    };
}

#[test]
fn the_reader_rejects_answers_and_incomplete_traces() {
    let [a, b, key] = book!("series");
    assert!(lines(key.as_bytes()).is_err());
    assert!(lines(b"sent,s1\n0,0\n".as_slice()).is_err());
    assert_eq!(read(a, 0.).len(), read(b, 0.).len());
    let zero = ["0"; LEN].join(",");
    for field in ["", "nan", "inf", "1.01", "label"] {
        assert!(parse(&zero.replacen('0', field, 1), 0.).is_err());
    }
    assert!(parse("0.1", 0.).is_err());
    assert!(parse(&format!("{zero},0"), 0.).is_err());
}

#[test]
fn no_result_from_silence_or_collinear_references() {
    let [a, b, _] = book!("series");
    for sheet in [a, b] {
        let samples = read(sheet, 0.);
        let r = &samples[..2 * PER_CLASS];
        let judge = Judge::new(r, VARIATIONS, LEN).unwrap();
        assert!(judge.read(&[0.; LEN]).is_none());
        assert!(Judge::new(&r[1..], 0, LEN).is_err());
        assert!(Judge::new(r, VARIATIONS, 4).is_err());
        assert!(Judge::new(r, 0, LEN + 1).is_err());
        assert!(judge.read(&r[0]).unwrap().score.abs() < 1e-9);
        assert!((judge.read(&r[PER_CLASS]).unwrap().score - 1.).abs() < 1e-9);
        let rounded = read(sheet, 5e-4);
        assert_eq!(rounded[0], rounded[PER_CLASS]);
        assert!(Judge::new(&rounded[..2 * PER_CLASS], 0, LEN).is_err());
    }
    let mut collinear = [[0.; LEN]; 2 * PER_CLASS];
    collinear[2][0] = 1.;
    collinear[PER_CLASS][0] = 0.5;
    assert!(Judge::new(&collinear, 2, LEN).is_err());
}

fn tally(sheets: [&'static str; 3], group: &str, variables: usize, n: usize) -> [usize; 4] {
    let assessed = sheets[..2]
        .iter()
        .map(|s| {
            let v = read(s, 0.);
            let (cal, blind) = v.split_at(2 * PER_CLASS);
            let judge = Judge::new(cal, variables, n).unwrap();
            blind
                .iter()
                .map(|t| judge.read(t).unwrap().score > 0.5)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let key = lab(sheets[2]);
    assert_eq!(assessed[0].len(), assessed[1].len());
    assert_eq!(key.len(), assessed[0].len() + 2 * PER_CLASS);
    for (i, row) in key.iter().enumerate() {
        assert_eq!(x(row, "dark"), 0.);
        assert_eq!(x(row, "pre_tip"), 0.);
        assert!(x(row, "work") < 1e-10);
        assert!(x(row, "spin_error").abs() < 1e-10);
        assert!(x(row, "spin_min") > 0.01);
        if i < 2 * PER_CLASS {
            assert_eq!(row["case"], "cal");
            assert_eq!(x(row, "index") as usize, i % PER_CLASS);
            assert_eq!(x(row, "old") != 0., i >= PER_CLASS);
        } else {
            assert_ne!(row["case"], "cal");
        }
    }
    // Counts in order: both right, A alone, B alone, both wrong.
    let mut out = [0; 4];
    for (i, row) in key[2 * PER_CLASS..].iter().enumerate() {
        if row["case"] != group {
            continue;
        }
        let history = x(row, "old") != 0.;
        out[2 * usize::from(assessed[0][i] != history) + usize::from(assessed[1][i] != history)] +=
            1;
    }
    out
}

#[test]
fn agreement_and_correctness_are_distinct() {
    assert_eq!(tally(book!("series"), "gain", 0, LEN), [8, 8, 8, 8]);
    assert_eq!(tally(book!("series"), "gain", 2, LEN), [32, 0, 0, 0]);
    assert_eq!(tally(book!("series"), "gain", 8, 16), [32, 0, 0, 0]);
    assert_eq!(tally(book!("series"), "width", 4, LEN), [32, 0, 0, 0]);
    assert_eq!(tally(book!("series"), "time", 8, LEN), [18, 2, 0, 12]);
    assert_eq!(tally(book!("series"), "loose", 8, LEN), [18, 3, 0, 11]);
    assert_eq!(tally(book!("repeat"), "gain", 8, LEN), [16, 0, 0, 0]);
    assert_eq!(tally(book!("repeat"), "loose", 8, LEN), [8, 2, 2, 4]);
}

#[test]
fn hidden_sign_and_emitter_offset_form_a_mirror_ambiguity() {
    let [a, b, key] = book!("controls");
    let labels = lab(key);
    for s in [a, b] {
        let v = read(s, 0.);
        assert_eq!(labels.len(), v.len());
        let pick = |case: &str, angle: f64| {
            v[labels
                .iter()
                .position(|r| r["trial"] == "audit" && r["case"] == case && x(r, "old") == angle)
                .unwrap()]
        };
        assert!(rms(&pick("pair", 0.9), &pick("pair", -0.9)) > 1e-7);
        assert!(rms(&pick("pair", 0.9), &pick("reversed", -0.9)) < 1e-14);
        assert!(rms(&pick("centred", 0.9), &pick("centred", -0.9)) < 1e-14);
        assert_eq!(pick("silent", 0.9), [0.; LEN]);
        for trial in ["cuts", "fine-cuts", "near"] {
            let get = |name: &str, i: usize| {
                v[labels
                    .iter()
                    .position(|r| {
                        r["trial"] == trial && r["case"] == name && x(r, "index") == i as f64
                    })
                    .unwrap()]
            };
            let dark = get("empty", 0);
            assert!(rms(&dark, &get("outside", 0)) > 1e-8);
            let mechanical = rms(&dark, &get("outside", 1));
            if trial == "near" {
                assert!(mechanical > 1e-6);
            } else {
                assert!(mechanical < 1e-12);
            }
        }
    }
}

#[test]
fn a_passive_scatterer_returns_a_wave_in_the_opposite_order() {
    let key = lab(include_str!("../../../../docs/exchange/echo.csv"));
    let mut last = 0.;
    for (i, three) in key.chunks_exact(3).enumerate() {
        if i < 3 {
            for two in three.windows(2) {
                assert!(x(&two[0], "first") < x(&two[1], "first"));
                assert!(x(&two[0], "echo") > x(&two[1], "echo"));
            }
            let centre = &three[1];
            assert!(x(centre, "target_tip") < x(centre, "echo"));
            assert!(x(centre, "echo") < x(centre, "source_tip"));
            let now = x(centre, "source_tip");
            if i != 0 {
                assert!((now - last - 4.).abs() < 0.4);
            }
            last = now;
        }
        for row in three {
            assert!(x(row, "work").abs() < 1e-12);
            if x(row, "g") == 0. || x(row, "tilt") == 0. {
                assert!(row["echo"].is_empty());
                assert_eq!(x(row, "returned"), 0.);
            } else {
                assert!(x(row, "toward") > x(row, "away"));
            }
        }
    }
    for row in lab(include_str!("../../../../docs/exchange/scatter.csv")) {
        assert!(x(&row, "rebuild_error") < 1e-13);
        if x(&row, "on") == 0. || x(&row, "g") == 0. {
            assert_eq!(x(&row, "return_rate"), 0.);
        }
    }
}

#[test]
fn an_unactuated_receiver_can_read_the_other_lamp() {
    for data in [book!("left"), book!("right"), book!("faded")] {
        assert_eq!(tally(data, "gain", VARIATIONS, LEN), [32, 0, 0, 0]);
    }
    assert_eq!(
        tally(book!("left"), "loose", VARIATIONS, LEN),
        [20, 12, 0, 0]
    );
    assert_eq!(
        tally(book!("right"), "loose", VARIATIONS, LEN),
        [17, 0, 15, 0]
    );
    assert_eq!(
        tally(book!("faded"), "loose", VARIATIONS, LEN),
        [16, 0, 1, 15]
    );
}

fn overview(s: &'static str, letters: &'static str) -> Vec<again::Record> {
    let mut raw = s.lines().skip(1);
    let mut local = Vec::new();
    for msg in letters.lines().skip(1) {
        let pair = format!("{},{msg}", raw.next().unwrap());
        local.push(again::Record::parse(&pair).unwrap());
    }
    assert!(raw.next().is_none());
    local
}

macro_rules! exchange {
    ($trial:literal) => {{
        let [a, b, key] = book!($trial);
        (
            [
                overview(
                    a,
                    include_str!(concat!(
                        "../../../../docs/exchange/",
                        $trial,
                        "/reply_a.csv"
                    )),
                ),
                overview(
                    b,
                    include_str!(concat!(
                        "../../../../docs/exchange/",
                        $trial,
                        "/reply_b.csv"
                    )),
                ),
            ],
            lab(key),
        )
    }};
}

#[test]
fn both_read_even_an_incorrect_consensus() {
    let (records, key) = exchange!("talk");
    let references = book!("series");
    for k in 0..2 {
        assert_eq!(records[k].len(), key.len());
        let cal = read(references[k], 0.);
        let judge = Judge::new(&cal[..2 * PER_CLASS], VARIATIONS, LEN).unwrap();
        let letters = hear::reference(records[k].iter().map(|r| Ok((r.own, r.second)))).unwrap();
        let mut detached = 0;
        let mut forced = 0;
        for (i, r) in key.iter().enumerate() {
            assert_eq!(x(r, "dark"), 0.);
            assert!(x(r, "work") < 1e-11);
            assert!(x(r, "spin_error").abs() < 1e-10);
            let gap = x(r, "a_reply").min(x(r, "b_reply")) - x(r, "a_done").max(x(r, "b_done"));
            assert!(gap >= 28.);
            let rec = records[k][i];
            assert_eq!(rec.own, x(r, ["a_sent", "b_sent"][k]) == 1.);
            if i < 4 {
                continue;
            }
            let decoded = hear::decode(&letters, rec.own, &rec.second)
                .unwrap()
                .unwrap()
                > 0.;
            let ok = decoded == records[1 - k][i].own;
            if r["kind"] == "detached" {
                detached += usize::from(ok);
            } else {
                assert!(ok);
                if r["kind"].starts_with("code_") {
                    forced += 1;
                } else {
                    let input = judge.read(&rec.first).unwrap();
                    assert_eq!(rec.own, input.score > 0.5);
                    assert!((input.score - x(r, ["a_score", "b_score"][k])).abs() < 1e-7);
                    if rec.own != (x(r, "old") != 0.) && decoded == rec.own {
                        assert!(rec.own);
                    }
                }
            }
        }
        assert_eq!((forced, detached), (64, 2));
    }
}

#[test]
fn no_decision_without_a_local_reply_or_valid_calibration() {
    let (local, _) = exchange!("talk");
    let mut records = local[0].iter().copied().map(Ok);
    let judge = again::Review::new(&mut records, 8).unwrap();
    let mut r = records.next().unwrap().unwrap();
    r.second = [0.; LEN];
    assert!(judge.read(&r).unwrap().is_none());
    let mut invalid = local[0].clone();
    invalid[4].first[0] += 0.01;
    assert!(again::Review::new(&mut invalid.into_iter().map(Ok), 8).is_err());
    assert!(again::Review::new(&mut records.take(2), 8).is_err());
    assert!(hear::parse_letter("2,0").is_err());
    assert!(again::Record::parse("0,1").is_err());
    assert!(hear::decode(&[[0.; LEN]; 4], true, &r.first).is_err());
    let zero = [[0.; LEN]; 2];
    assert!(hear::decode(&zero, false, &r.first).is_err());
}

#[derive(Default)]
struct Comparison {
    initial: [usize; 3],
    again: [usize; 3],
    decoded: usize,
}

fn compare(
    (local, key): ([Vec<again::Record>; 2], Vec<Key>),
    count: usize,
) -> BTreeMap<&'static str, Comparison> {
    let mut answers = BTreeMap::<&str, Comparison>::new();
    let reviews = local.each_ref().map(|rows| {
        assert_eq!(rows.len(), key.len());
        again::Review::new(&mut rows.iter().copied().map(Ok), count).unwrap()
    });
    for (i, r) in key.iter().enumerate() {
        let kind = r["kind"];
        if kind.starts_with("code") || kind == "repeat_cal" || kind == "detached" {
            continue;
        }
        let score = answers.entry(kind).or_default();
        let old = x(r, "old") != 0.;
        let initial = local.iter().filter(|v| v[i].own == old).count();
        let mut right = 0;
        let mut heard = true;
        for k in 0..2 {
            let d = reviews[k].read(&local[k][i]).unwrap().unwrap();
            heard &= d.peer == local[1 - k][i].own;
            right += usize::from((d.joined.score > 0.5) == old);
            if count == PER_CLASS {
                assert_eq!(d.first.score > 0.5, local[k][i].own);
            }
        }
        score.initial[initial] += 1;
        score.again[right] += 1;
        score.decoded += usize::from(heard);
    }
    answers
}

#[test]
fn repeating_a_measurement_can_help_or_hurt() {
    // Number of right answers per trial in order 0, 1, 2.
    let a = compare(exchange!("talk"), 8);
    assert_eq!(a["gain"].initial, [0, 0, 32]);
    assert_eq!(a["loose"].initial, [10, 5, 17]);
    assert_eq!(a["loose"].again, [0, 0, 32]);
    let b = compare(exchange!("talk-fine"), 4);
    assert_eq!(b["loose"].initial, [3, 5, 8]);
    assert_eq!(b["loose"].again, [0, 0, 16]);
    let c = compare(exchange!("talk-wide"), 2);
    assert_eq!(c["loose"].again, [1, 5, 2]);
    let d = compare(exchange!("talk-again-small"), 17);
    assert_eq!(d["loose"].initial, [0, 4, 12]);
    assert_eq!(d["loose"].again, [0, 0, 16]);
    assert_eq!(d["new_loose"].initial, d["loose"].initial);
    assert_eq!(d["new_loose"].again, [4, 9, 3]);
    assert_eq!(d["new_loose"].decoded, 14);
    assert_eq!(d["new_gain"].again, [6, 8, 2]);
    let e = compare(exchange!("talk-again-faded"), 17);
    assert_eq!(e["gain"].again, [0, 0, 16]);
    assert_eq!(e["loose"].initial, [4, 5, 7]);
    assert_eq!(e["loose"].again, [0, 13, 3]);
    assert_eq!(e["new_loose"].again, [3, 10, 3]);
    assert_eq!(e["new_loose"].decoded, 13);
}

#[test]
fn later_motion_is_not_all_optical() {
    let key = lab(include_str!("../../../../docs/exchange/late.csv"));
    for r in key {
        if r["probe"] == "quiet" {
            assert_eq!(x(&r, "a_lit") + x(&r, "b_lit"), 0.);
        }
        if r["probe"] != "both" {
            continue;
        }
        for side in ["a", "b"] {
            let early = x(&r, &format!("{side}_first"));
            let late = x(&r, &format!("{side}_second"));
            match r["state"] {
                "live" => assert!(late > 10. * early),
                "free" => assert!(early < 1e-9 && late > 1e-5),
                "outside" => assert!(early > 1e-7 && late > 1e-7),
                "direct" => assert!(early < 1e-12 && late < 1e-10),
                _ => (),
            }
        }
    }
}

#[test]
fn a_single_unlabelled_reference_can_support_relative_choices() {
    fn choices(book: [&'static str; 3], class: usize, group: &str) -> [usize; 3] {
        let key = lab(book[2]);
        let d = [&book[0], &book[1]].map(|s| {
            let values = read(s, 0.);
            let control = &values[class * PER_CLASS..(class + 1) * PER_CLASS];
            let r = Reference::new(control).unwrap();
            assert!(r.distance(&[0.; LEN]).is_none());
            assert!(Reference::new(&control[..6]).is_err());
            values
                .iter()
                .map(|y| r.distance(y).unwrap().1)
                .collect::<Vec<_>>()
        });
        let indices = |prior: usize| {
            key.iter()
                .enumerate()
                .filter(move |(_, r)| r["case"] == group && usize::from(x(r, "old") != 0.) == prior)
                .map(|(i, _)| i)
        };
        let mut result = [0; 3];
        for near in indices(class) {
            for far in indices(1 - class) {
                if key[near]["index"] == key[far]["index"] {
                    continue;
                }
                let mut right = 0;
                for values in &d {
                    assert_ne!(values[near], values[far]);
                    right += usize::from(values[near] < values[far]);
                }
                result[right] += 1;
            }
        }
        result
    }
    for i in 0..2 {
        assert_eq!(choices(book!("series"), i, "gain"), [0, 0, 240]);
        assert_eq!(choices(book!("series"), i, "width"), [0, 0, 240]);
        assert_eq!(choices(book!("repeat"), i, "gain"), [0, 0, 56]);
    }
    assert_eq!(choices(book!("series"), 0, "loose"), [87, 31, 122]);
    assert_eq!(choices(book!("series"), 1, "loose"), [114, 14, 112]);
    assert_eq!(choices(book!("faded"), 0, "gain"), [0, 17, 223]);
    assert_eq!(choices(book!("faded"), 1, "gain"), [0, 18, 222]);
}

#[test]
fn wider_box_and_smaller_calibration_are_separate_changes() {
    let (local, key) = exchange!("talk");
    let (wide, labels) = exchange!("talk-wide");
    for k in 0..2 {
        let sparse = local[k]
            .iter()
            .zip(&key)
            .filter(|(_, r)| {
                r["kind"].starts_with("code") && (r["kind"] == "code" || r["index"] == "32")
            })
            .map(|(row, _)| Ok(*row));
        let small = again::Review::new(&mut sparse.into_iter(), 2).unwrap();
        let full = again::Review::new(&mut local[k].iter().copied().map(Ok), 8).unwrap();
        let mut tested = 0;
        for (sample, r) in wide[k].iter().zip(&labels) {
            if !matches!(r["kind"], "gain" | "loose") {
                continue;
            }
            let i = key
                .iter()
                .position(|a| ["kind", "index", "old"].iter().all(|&c| a[c] == r[c]))
                .unwrap();
            assert!(rms(&local[k][i].first, &sample.first) < 1e-13);
            let take = |m: &again::Review, y: &again::Record| {
                m.read(y).unwrap().unwrap().joined.score > 0.5
            };
            assert_eq!(take(&small, &local[k][i]), take(&small, sample));
            assert_eq!(take(&full, sample), x(r, "old") != 0.);
            tested += 1;
        }
        assert_eq!(tested, 16);
    }
}

#[test]
fn the_whole_motion_retraces_but_light_alone_does_not() {
    for r in lab(include_str!("../../../../docs/exchange/reverse.csv")) {
        assert_eq!(x(&r, "energy_jump"), 0.);
        assert!(x(&r, "light_peak") > 0.01);
        if r["turn"] == "all" {
            for name in [
                "light_error",
                "rate_error",
                "residual_light",
                "axial_error",
                "internal_error",
            ] {
                assert!(x(&r, name) < 1e-12);
            }
        } else {
            assert!(x(&r, "light_error") > 1e-3 && x(&r, "axial_error") > 1e-2);
        }
    }
}

#[test]
fn concentration_emission_and_extended_scattering_have_null_controls() {
    for r in lab(include_str!("../../../../docs/exchange/growth.csv")) {
        assert_eq!(x(&r, "light"), 0.);
        if r["t"] == "32" {
            for k in ["a", "b", "left", "right"] {
                let ratio = x(&r, k) / x(&r, "mean");
                if r["trial"] == "rotating" {
                    assert!(ratio > 3.);
                } else {
                    assert!((ratio - 1.).abs() < 1e-4);
                }
            }
        }
    }
    for r in lab(include_str!("../../../../docs/exchange/birth.csv")) {
        if r["t"] != "40" {
            continue;
        }
        match r["case"] {
            "flat" | "uncoupled" | "level" => assert_eq!(x(&r, "light"), 0.),
            "free" | "fine" => {
                assert!(x(&r, "kinetic") > 3e-4);
                assert!(x(&r, "flux_a") > 4e-5 && x(&r, "flux_b") > 4e-5);
            }
            "half" => assert!((x(&r, "light") / 8.3e-5 - 1.).abs() < 0.01),
            "linear" => assert!(x(&r, "light") < 1e-8),
            _ => panic!("unknown birth control"),
        }
    }
    let data = lab(include_str!("../../../../docs/exchange/band.csv"));
    for group in data.chunks_exact(3) {
        if x(&group[1], "g") == 0. {
            assert_eq!(x(&group[1], "returned"), 0.);
        } else {
            for pair in group.windows(2) {
                assert!(x(&pair[0], "first") < x(&pair[1], "first"));
                assert!(x(&pair[0], "echo") > x(&pair[1], "echo"));
            }
            assert!(x(&group[1], "returned") > 0.);
            assert!(x(&group[1], "echo") < x(&group[1], "target_tip"));
        }
    }
}

#[test]
fn a_source_change_can_be_visible_despite_a_wrong_history_decision() {
    for ((records, key), ceiling, floor) in [
        (exchange!("talk-again-small"), 1.74, 12.9),
        (exchange!("talk-again-faded"), 62., 360.),
    ] {
        for local in records {
            let model = again::Review::new(&mut local.iter().copied().map(Ok), PER_CLASS).unwrap();
            let mut count = 0;
            for i in (8 * PER_CLASS..8 * PER_CLASS + 64).step_by(2) {
                let pair = &local[i..i + 2];
                assert_eq!(pair[0].first, pair[1].first);
                assert_eq!(pair[0].own, pair[1].own);
                assert_eq!(key[i]["old"], key[i + 1]["old"]);
                assert_eq!(key[i]["index"], key[i + 1]["index"]);
                assert_eq!(
                    key[i + 1]["kind"].strip_prefix("new_"),
                    Some(key[i]["kind"])
                );
                let error = |r| model.read(r).unwrap().unwrap().joined.mismatch;
                assert!(error(&pair[0]) < ceiling);
                assert!(error(&pair[1]) > floor);
                count += 1;
            }
            assert_eq!(count, 32);
        }
    }
}

#[test]
fn only_the_late_part_of_the_record_sees_the_remote_sign() {
    for ((station, key), expected) in [
        (exchange!("talk"), [34, 23]),
        (exchange!("talk-fine"), [35, 24]),
        (exchange!("talk-wide"), [34, 23]),
    ] {
        for k in 0..2 {
            let records = &station[k];
            let first_difference = |start: usize| {
                let a = records[start];
                let b = records[start + 1 + k];
                assert_eq!(a.first, b.first);
                assert_eq!(a.own, b.own);
                assert_ne!(station[1 - k][start].own, station[1 - k][start + 1 + k].own);
                a.second
                    .iter()
                    .zip(b.second)
                    .position(|(x, y)| (x - y).abs() > 1e-7)
                    .map(|i| i + 1)
            };
            assert_eq!(first_difference(0), Some(expected[k]));
            if key.last().unwrap()["kind"] == "detached" {
                assert_eq!(first_difference(key.len() - 4), None);
            }
        }
    }
}

#[test]
fn locate_a_single_changed_emitter_on_unseen_settings() {
    for ((local, key), consistent, histories) in [
        (exchange!("talk-again-small"), 32, 32),
        (exchange!("talk-again-faded"), 24, 18),
    ] {
        let models = local
            .each_ref()
            .map(|rows| again::Review::new(&mut rows.iter().copied().map(Ok), PER_CLASS).unwrap());
        let mut full = 0;
        let mut past = 0;
        let mut total = 0;
        for (i, r) in key.iter().enumerate() {
            if !r["kind"].starts_with("change_") {
                continue;
            }
            let actual = usize::from(r["kind"] == "change_b");
            let index = x(r, "index") as usize;
            assert!((64..72).contains(&index));
            let plus = (index / 2).is_multiple_of(2);
            let mut stationary = true;
            let mut both = true;
            for k in 0..2 {
                let answer = models[k].read(&local[k][i]).unwrap().unwrap();
                assert_eq!(answer.peer, local[1 - k][i].own);
                let e = answer.variable.unwrap();
                let (changed, other) = if k == actual {
                    (e.own, e.peer)
                } else {
                    (e.peer, e.own)
                };
                assert!(changed.abs() > other.abs());
                assert_eq!(changed > 0., plus);
                stationary &= other.abs() < 0.01 && changed.abs() > 0.01;
                both &= (e.history.score > 0.5) == (x(r, "old") > 0.);
            }
            full += usize::from(stationary);
            past += usize::from(both);
            total += 1;
        }
        assert_eq!((total, full, past), (32, consistent, histories));
    }
}
