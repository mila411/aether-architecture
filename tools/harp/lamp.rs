//! Archive-only replay. No simulator or client implementation is linked.
use std::{collections::BTreeMap, fs, path::Path};

type Row<'a> = BTreeMap<&'a str, &'a str>;
type Hits<'a> = BTreeMap<(&'a str, &'a str), [usize; 4]>;
const LABELS: [&str; 4] = ["strip", "centre", "positive", "either"];

fn rows(csv: &str) -> Vec<Row<'_>> {
    let mut lines = csv.lines();
    let fields = lines.next().unwrap().split(',');
    lines
        .map(|line| fields.clone().zip(line.split(',')).collect())
        .collect()
}

fn n(r: &Row<'_>, key: &str) -> usize {
    r[key].parse().unwrap()
}

fn x(r: &Row<'_>, key: &str) -> f64 {
    let y = r[key].parse::<f64>().unwrap();
    assert!(y.is_finite());
    y
}

fn scales<'a>(data: &[Row<'a>]) -> Hits<'a> {
    let mut hits = Hits::new();
    let mut pairs = [0; 3];
    for r in data {
        for suffix in ["a", "b"] {
            let get = |key| x(r, &format!("{key}_{suffix}"));
            let label = LABELS.map(|key| n(r, &format!("{key}_{suffix}")));
            let id = (r["road"], r[format!("name_{suffix}").as_str()]);
            assert_eq!(*hits.entry(id).or_insert(label), label);
            assert_eq!(label[2] > 0, get("q_max") >= 0.04);
            assert_eq!(label[3] > 0, get("q_max").max(-get("q_min")) >= 0.04);
            assert!((get("strip_in") - get("strip_out") - get("stored")).abs() < 1e-14);
        }
        let k = x(r, "factor");
        if k == 0. {
            if r["name_b"] == "off" && r["road"] == "half" {
                assert_eq!(
                    [n(r, "total_diff"), n(r, "axial_diff"), n(r, "spin_diff")],
                    [1458, 1459, 1459]
                );
            }
            if r["name_b"] == "blind" {
                assert_eq!(x(r, "absorbed_b"), 0.);
                if r["road"] == "open" {
                    assert!(x(r, "stored_a") < x(r, "stored_b"));
                }
            }
            continue;
        }
        if k == 2. {
            pairs[0] += 1;
            pairs[1] += n(r, "cut");
        } else {
            assert_eq!(k, -1.);
            pairs[2] += 1;
        }
        let equal = "skin_diff road_diff flux_diff plane_diff total_diff axial_diff spin_diff
                     energy_diff q_error p_error j_diff work_diff density_diff unresolved";
        for key in equal.split_ascii_whitespace() {
            assert_eq!(x(r, key), 0., "{} {key}", r["road"]);
        }
        let fields = "tap omega stored left_in left_out strip_in strip_out absorbed lost changes";
        for key in fields.split_ascii_whitespace() {
            assert_eq!(x(r, &format!("{key}_a")), x(r, &format!("{key}_b")));
        }
        assert_eq!(x(r, "mu_b"), k * k * x(r, "mu_a"));
        assert_eq!(x(r, "gear_b"), k * x(r, "gear_a"));
        assert_eq!(x(r, "d_a"), k * x(r, "d_b"));
        assert_eq!(x(r, "q_end_a"), k * x(r, "q_end_b"));
        let lo = k * x(r, "q_min_b");
        let hi = k * x(r, "q_max_b");
        assert_eq!(x(r, "q_max_a"), hi.max(lo));
        assert_eq!(x(r, "q_min_a"), hi.min(lo));
    }
    assert_eq!(pairs, [52, 81408, 13]);
    hits
}

const CASES: [&str; 5] = ["off", "weak", "forward", "reverse", "spring"];
const GAUGES: [&str; 8] = ["raw", "p14", "p12", "p10", "p8", "p6", "p4", "p2"];

fn ports(ports: &[Row<'_>], returns: &[Row<'_>], hits: &Hits<'_>) {
    let index: BTreeMap<_, _> = ports
        .iter()
        .map(|r| ((r["road"], r["case"], r["resolution"], r["class"]), r))
        .collect();
    let mut counts = [0; 5];
    for road in ["open", "dim", "bright", "narrow", "sealed", "full"] {
        let traces = CASES.map(|name| {
            let p = index[&(road, name, "raw", "aligned")];
            let hit = hits[&(road, name)][2];
            let mut trace = Vec::new();
            let (mut last, mut packet, mut wake, mut total) = (0, 0, 0, 0.);
            for r in returns
                .iter()
                .filter(|r| r["road"] == road && r["case"] == name)
            {
                let t = n(r, "section");
                assert!(t > last && t <= 1536);
                packet += usize::from(t > last + 1);
                last = t;
                assert_eq!((n(r, "packet"), n(r, "plane")), (packet, trace.len() + 1));
                let e = x(r, "energy");
                assert!(e > 0.);
                assert_eq!(u64::from_str_radix(r["bits"], 16).unwrap(), e.to_bits());
                total += e;
                assert!((total - x(r, "total")).abs() < 1e-14);
                assert!((8. * x(r, "axial") + x(p, "dose") - total).abs() < 1e-14);
                if wake == 0 && total >= 0.002 {
                    wake = t;
                }
                let reached = hit > 0 && hit <= t;
                assert_eq!(n(r, "reached"), usize::from(reached));
                assert!(x(r, "q") < 0.04 || reached);
                trace.push((e, t, reached));
            }
            assert!((total - x(p, "absorbed")).abs() < 1e-14);
            assert_eq!(trace.is_empty(), road == "sealed");
            let empty = match road {
                "narrow" => 641,
                "full" => 465,
                _ => 0,
            };
            assert_eq!(n(p, "empty"), empty);
            assert_eq!(x(p, "remaining") == 0., empty != 0);
            (trace, hit, wake)
        });
        for level in GAUGES {
            let codes = traces.each_ref().map(|(trace, _, _)| {
                trace
                    .iter()
                    .filter_map(|&(e, t, hit)| {
                        let word = if level == "raw" {
                            e.to_bits()
                        } else {
                            (e * 10_u64.pow(level[1..].parse().unwrap()) as f64).round() as u64
                        };
                        (word > 0).then_some((word, t, hit))
                    })
                    .collect::<Vec<_>>()
            });
            assert!(codes[2]
                .iter()
                .map(|s| (s.0, s.1))
                .eq(codes[3].iter().map(|s| (s.0, s.1))));
            for (case, actual) in codes.iter().enumerate() {
                // Each candidate supplies a first contradictory symbol.
                // Exhaustion alone never contradicts a finite prefix.
                let mismatch = codes.each_ref().map(|c| {
                    actual
                        .iter()
                        .zip(c)
                        .position(|(a, b)| a.0 != b.0)
                        .unwrap_or(usize::MAX)
                });
                for class in ["aligned", "signed"] {
                    let p = index[&(road, CASES[case], level, class)];
                    let allowed = |i| class == "signed" || CASES[i] != "reverse";
                    let live =
                        |len| (0..CASES.len()).filter(move |&i| allowed(i) && mismatch[i] >= len);
                    let list = |len| live(len).map(|i| CASES[i]).collect::<Vec<_>>().join("+");
                    let action = (1..=actual.len())
                        .find(|&len| live(len).all(|i| codes[i].get(len - 1).is_some_and(|w| w.2)));
                    let time = action.map_or(0, |k| actual[k - 1].1);
                    let wrong = action.is_some_and(|k| !actual[k - 1].2);
                    assert_eq!(n(p, "in_class"), usize::from(allowed(case)));
                    assert_eq!(n(p, "hit"), traces[case].1);
                    assert_eq!(n(p, "wake"), traces[case].2);
                    assert_eq!(n(p, "planes"), traces[case].0.len());
                    assert_eq!(n(p, "words"), actual.len());
                    assert_eq!(n(p, "octets"), actual.len() * 17);
                    assert_eq!(n(p, "action_word"), action.unwrap_or(0));
                    assert_eq!(n(p, "action_section"), time);
                    assert_eq!(n(p, "false_action"), usize::from(wrong));
                    assert_eq!(p["at_action"], action.map_or_else(|| "-".to_owned(), list));
                    assert_eq!(p["at_cut"], list(actual.len()));
                    assert!(!wrong || !allowed(case));
                    counts[0] += 1;
                    counts[1] += usize::from(actual.is_empty());
                    counts[2] += usize::from(wrong);
                    counts[3 + usize::from(class == "signed")] +=
                        usize::from(action.is_some() && allowed(case));
                }
            }
        }
    }
    // Trials, empty streams, false calls, correct aligned and signed calls.
    assert_eq!(counts, [480, 120, 13, 26, 13]);
}

fn carriage(data: &[Row<'_>], hits: &Hits<'_>) {
    let mut counts = [0; 4];
    for r in data {
        let (road, name, class, gauge) = (r["road"], r["case"], r["class"], r["precision"]);
        let live: Vec<_> = r["compatible"].split('+').collect();
        assert_eq!(live.len(), n(r, "remaining"));
        assert!(live.iter().any(|&s| s == format!("{road}/{name}")));
        assert_eq!(
            n(r, "candidates"),
            match class {
                "aligned" => 5,
                "signed" => 6,
                "scaled" => 8,
                "wide" => 9,
                "uncertain" => 25,
                _ => unreachable!(),
            }
        );
        let changes = n(r, "changes");
        let actual = LABELS.map(|k| n(r, k));
        assert_eq!(actual, hits[&(road, name)]);
        let decisions = LABELS.map(|k| {
            let w = n(r, &format!("{k}_word"));
            let t = n(r, &format!("{k}_section"));
            assert!(w <= changes && (w == 0) == (t == 0));
            if t > 0 {
                assert!(n(r, k) > 0 && n(r, k) <= t);
            }
            (w, t)
        });
        counts[0] += 1;
        counts[1] += usize::from(changes == 0);
        assert_eq!(changes == 0, road == "sealed");
        if matches!(road, "sealed" | "narrow" | "full") {
            assert_eq!(decisions, [(0, 0); 4]);
            counts[2] += usize::from(road == "full");
            counts[3] += usize::from(road == "narrow");
        }
        if name != "forward" {
            continue;
        }
        let (early, late, none) = ((71, 1458), (109, 1975), (0, 0));
        match (road, class, gauge) {
            ("open", "signed", "raw") => assert_eq!(decisions, [early, early, none, early]),
            ("open", "wide", "raw") | ("later", "wide", "raw") => {
                let expected = ["forward", "scaled", "quarter"].map(|v| format!("{road}/{v}"));
                assert_eq!(live, expected);
                let hit = if road == "open" { none } else { late };
                assert_eq!(decisions, [early, early, hit, hit]);
            }
            ("open", "aligned" | "scaled" | "uncertain", "raw") => {
                assert_eq!(decisions, [early; 4])
            }
            ("open", "aligned", "p6") => assert_eq!(decisions, [none; 4]),
            ("open", "aligned", "p8") => assert_eq!(decisions, [(74, 1463); 4]),
            _ => (),
        }
    }
    assert_eq!(counts, [486, 24, 24, 24]);
    let crossings = |road| ["forward", "scaled", "quarter"].map(|case| hits[&(road, case)][2]);
    assert_eq!(crossings("earlier"), [1333, 0, 0]);
    assert_eq!(crossings("open"), [1333, 1431, 0]);
    assert_eq!(crossings("later"), [1333, 1431, 1843]);
}

pub(super) fn check(dir: &Path) {
    let [port, returns, scale, motion] = ["port.csv", "returns.csv", "scale.csv", "carriage.csv"]
        .map(|name| fs::read_to_string(dir.join(name)).unwrap());
    let hits = scales(&rows(&scale));
    ports(&rows(&port), &rows(&returns), &hits);
    carriage(&rows(&motion), &hits);
}
