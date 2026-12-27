#![forbid(unsafe_code)]
//! Compare a fresh replay with the archive. Check the physical interpretation
//! on both, including results which a single count cannot express.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};
const TABLES: &[(&str, usize)] = &[
    ("audit", 42),
    ("bias", 144),
    ("control", 12),
    ("crossed", 6),
    ("dark", 28),
    ("length", 1152),
    ("masses", 40),
    ("mirrors", 132),
    ("orbit", 77),
    ("path", 1047),
    ("pilots", 144),
    ("power", 1152),
    ("precision", 84),
    ("price", 56),
    ("probe", 336),
    ("relay", 210),
    ("release", 96),
    ("scale", 176),
    ("standby", 5),
    ("strips", 508),
    ("tail", 130),
    ("translation", 54),
    ("wave", 4064),
    ("weld", 14),
];
fn compare(table: &str, key: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if [x, y]
        .iter()
        .any(|s| s.is_empty() || s.parse::<f64>().is_ok_and(|v| !v.is_finite()))
    {
        return Err("empty or non-finite value");
    }
    if x == y {
        return Ok(0.);
    }
    if !(x.contains('.') && y.contains('.'))
        || (table == "relay" && key == "span")
        || matches!(
            key,
            "sent"
                | "cut"
                | "seat_mass"
                | "die_mass"
                | "length_setting"
                | "mass"
                | "velocity"
                | "offset"
                | "shift"
                | "skew"
                | "wait"
                | "tail"
                | "length"
        )
    {
        return Err("changed event, control, count or missing result");
    }
    let (a, b) = (
        x.parse::<f64>().map_err(|_| "invalid reference")?,
        y.parse::<f64>().map_err(|_| "invalid value")?,
    );
    let d = (a - b).abs();
    let tol = if table == "audit" {
        2e-10
    } else if matches!(key, "v" | "returned" | "probe_back" | "kinetic" | "margin") {
        2e-14
    } else {
        3e-12
    };
    if d > tol {
        return Err("outside replay tolerance");
    }
    Ok(d)
}
struct Row<'a>(BTreeMap<&'a str, &'a str>);
impl Row<'_> {
    fn s(&self, k: &str) -> &str {
        self.0[k]
    }
    fn x(&self, k: &str) -> f64 {
        let v: f64 = self.s(k).parse().unwrap();
        assert!(v.is_finite());
        v
    }
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-11, "{a} vs {b}")
}
fn inspect(dir: &Path) {
    let mut prices = BTreeMap::new();
    let mut readings = BTreeMap::new();
    let mut waves = BTreeMap::new();
    for &(name, len) in TABLES {
        let raw = fs::read_to_string(dir.join(format!("{name}.csv"))).unwrap();
        let mut lines = raw.lines();
        let cols: Vec<_> = lines.next().unwrap().split(',').collect();
        let rows: Vec<_> = lines
            .map(|l| Row(cols.iter().copied().zip(l.split(',')).collect()))
            .collect();
        assert_eq!(rows.len(), len);
        for r in &rows {
            for key in ["energy_error", "momentum_error"] {
                if r.0.get(key).is_some_and(|&v| v != "NA") {
                    near(r.x(key), 0.)
                }
            }
            match name {
                "audit" if r.s("n") == "32768" => {
                    for key in [
                        "max_time_error",
                        "max_loss_error",
                        "max_ray_error",
                        "max_state_error",
                        "max_energy_error",
                        "max_momentum_error",
                    ] {
                        assert!(r.x(key) < 2e-10)
                    }
                }
                "control" if r.s("model") == "toll" && r.s("n") == "128" => {
                    assert_eq!(
                        (
                            r.s("samples"),
                            r.s("unequal"),
                            r.s("blows_a"),
                            r.s("blows_b")
                        ),
                        ("16384", "0", "2", "1")
                    )
                }
                "dark" => {
                    near(r.x("initial_p"), 0.);
                    near(r.x("initial_e"), 0.1257495880126953);
                    near(
                        r.x("initial_e") + 1.,
                        r.x("heat") + r.x("spread") + r.x("light") + r.x("work") + r.x("energy"),
                    );
                    near(r.x("drift") / 12. + r.x("die_v") / 8., 0.);
                    assert_eq!(r.s("blows") == "1", r.s("case") == "toward");
                    if r.s("case") != "toward" {
                        assert_eq!(r.s("unequal") == "0", r.x("n") <= 128.)
                    }
                }
                "length" | "power" => {
                    assert_eq!(r.s("clear"), "1");
                    assert!(r.x("recession") >= 0. && r.x("final_gap") > 0.);
                    near(
                        r.x("price"),
                        r.x("first_work")
                            + r.x("second_work")
                            + r.x("emitted")
                            + r.x("heat")
                            + r.x("escaped")
                            + r.x("final_energy"),
                    );
                    let second = r.s("second") != "NA";
                    assert_eq!(second, r.s("blows") == "2");
                    if r.s("margin") != "NA" {
                        assert_eq!(second, r.x("margin") > 0.);
                        assert_eq!(second, r.x("arrival") < r.x("critical"));
                        near(r.x("reach") - r.x("gap"), r.x("margin"));
                    }
                    if r.s("route") == "free" {
                        near(4. * r.x("inbound"), r.x("hammer_x") - r.x("turn_x"));
                        near(r.x("separation"), r.x("hammer_x") - r.x("mirror_x"));
                    }
                    if name == "length" && matches!(r.s("l"), "111" | "112") {
                        match r.s("route") {
                            "free" => {
                                assert_eq!(second, r.s("l") == "111");
                                near(r.x("critical"), 0.88155489341);
                                assert!(r.x("arrival") > r.x("first_seat"));
                            }
                            "ghost" | "diverted" | "absorbed" => assert!(!second),
                            "scheduled" | "clamped" => assert!(second),
                            _ => panic!("unknown control"),
                        }
                    }
                }
                "probe" if r.s("status") == "ok" => {
                    near(r.x("returned") / r.x("sent"), r.x("gain"));
                    // The impulse root predicts the sign even for a struck but heavy seat.
                    assert_eq!(r.x("gain") > 1., r.x("drift") < -6. * r.x("sent"));
                }
                "release" => {
                    let key = (
                        r.s("case").to_owned(),
                        r.s("n").to_owned(),
                        r.s("length_setting").to_owned(),
                    );
                    waves.insert(key, (r.x("nonzero"), r.x("light")));
                    if r.s("status") == "met" {
                        near(r.x("light") + r.x("spread"), 0.00078154707328);
                    } else {
                        assert_eq!(r.x("nonzero"), 0.)
                    }
                }
                "wave" => {
                    let key = (
                        r.s("case").to_owned(),
                        r.s("n").to_owned(),
                        r.s("length_setting").to_owned(),
                    );
                    let (count, energy) = waves.get_mut(&key).unwrap();
                    *count -= f64::from(r.x("front") != 0.);
                    *energy -= (r.x("front").powi(2) + r.x("side").powi(2)) / r.x("n");
                }
                "weld" => {
                    near(r.x("initial_e"), 0.1257495880126953);
                    near(r.x("center_v"), 0.);
                    near(r.x("reduced"), 3. / 160.);
                    assert_eq!(r.x("work") > 0., r.s("case") == "toward");
                    if r.s("n") == "128" {
                        assert_eq!(r.s("unequal"), "0")
                    }
                }
                "translation" => {
                    assert_eq!(r.s("clear"), "1");
                    if r.s("mode") == "price" {
                        near(r.x("cost"), 0.8496)
                    } else {
                        near(r.x("sent"), 0.72)
                    }
                    if r.s("mode") == "position" {
                        assert_eq!(r.s("blows") == "2", r.s("l") == "111");
                    } else if r.x("change").abs() == 1. / 16. {
                        assert_eq!(r.s("blows") == "2", r.x("change") > 0.);
                    }
                }
                "orbit" => {
                    if r.s("status") != "ok" {
                        assert_eq!(r.s("status"), "three-body contact");
                        assert_eq!(r.s("next"), "NA");
                        assert_eq!(r.s("lap"), if r.s("kind") == "near" { "5" } else { "4" });
                    } else {
                        match r.s("kind") {
                            "remote" | "near" => {
                                assert!(r.x("period") > 4. && r.x("incident") > r.x("next"));
                                assert_eq!(r.s("blows"), "0");
                            }
                            "toll" => {
                                near(r.x("period"), 4.);
                                near(r.x("incident"), r.x("next"))
                            }
                            "short" | "long" => {
                                let expect = r.s("lap") == "1"
                                    || (r.s("kind") == "short" && r.s("lap") == "2");
                                assert_eq!(r.s("blows") == "1", expect);
                            }
                            _ => panic!("unknown orbit"),
                        }
                    }
                }
                "pilots" => {
                    let e = r.x("sent");
                    let u = r.x("initial_v");
                    let v = r.x("first_v");
                    near(v - u, 16. * (e + r.x("first_back")));
                    near(r.x("second_v") - v, 16. * (e + r.x("second_back")));
                    near(r.x("second_v") + 64. * r.x("final_lamp_v"), u);
                    assert_eq!(r.x("first_back") > e, u < -16. * e);
                    assert_eq!(r.x("second_back") > e, v < -16. * e);
                    if r.s("left") == "away" && r.s("right") == "toward" && r.s("divisor") == "16" {
                        assert!(u < 0. && v > 0. && r.x("first_back") > e && r.x("second_back") < e)
                    }
                }
                "scale" | "bias" => {
                    let light = 2. * r.x("skew") / 4096. + r.x("left_energy") - r.x("right_energy");
                    near(r.x("v") / 128., light / 8.);
                    near(r.x("kinetic"), r.x("v").powi(2) / 256.);
                    if r.s("left") == r.s("right") && name == "scale" {
                        near(r.x("v"), 0.);
                        assert_eq!(r.x("x") == 0., r.x("offset") == 1.);
                    }
                }
                "price" if r.s("status") == "ok" => {
                    assert_eq!(r.s("tag") == "W", r.x("returned") > r.x("sent"));
                    near(
                        r.x("total"),
                        r.x("prior") + r.x("probe_work") + r.x("copy_work") + r.x("tail_work"),
                    );
                    prices.insert(
                        (r.s("case").to_owned(), r.s("sent").to_owned()),
                        (r.x("total"), r.x("copy_cost")),
                    );
                }
                "standby" => {
                    let key = (r.s("case").to_owned(), r.s("sent").to_owned());
                    let (count, cost) = prices[&key];
                    near(count, r.x("total"));
                    near(cost, r.x("extra_cost"));
                    assert_eq!(r.s("decision") == "copy", r.s("tag") == "T");
                    readings.insert(r.x("total") as usize, true);
                }
                "tail" if r.s("status") != "ok" => {
                    assert_eq!((r.s("status"), r.s("blows")), ("three-body contact", "NA"))
                }
                _ => {}
            }
        }
        if name == "pilots" {
            let mut pairs = 0;
            for r in rows.iter().filter(|x| x.x("divisor") > 1.) {
                let one = rows
                    .iter()
                    .find(|p| {
                        p.s("left") == r.s("left")
                            && p.s("right") == r.s("right")
                            && p.x("divisor") * 2. == r.x("divisor")
                    })
                    .unwrap();
                assert!((one.x("first_v") - r.x("second_v")).abs() < 1e-15);
                assert!(
                    (one.x("first_back") - r.x("first_back") - r.x("second_back")).abs() < 1e-16
                );
                pairs += 1;
            }
            assert_eq!(pairs, 128);
        }
        if name == "relay" {
            let mut outcomes = [0; 4];
            let mut undefined = 0;
            for r in &rows {
                near(r.x("base_v"), 0.);
                if r.s("status") != "ok" {
                    assert_eq!(r.s("status"), "coincident reflections");
                    assert_eq!((r.s("left"), r.s("right")), ("NA", "NA"));
                    undefined += 1;
                    continue;
                }
                near(r.x("price"), 2. / 4096. + 2. * r.x("sent"));
                near(r.x("back_left"), r.x("back_right"));
                let (l, h) = (r.x("left"), r.x("right"));
                near((l - h) * 16., r.x("final_v"));
                let first = r.x("read_left").min(r.x("read_right"));
                let last = r.x("read_left").max(r.x("read_right"));
                let end = r.x("write_left").max(r.x("write_right"));
                if first > end {
                    near(r.x("base_left"), r.x("write_left"));
                    near(r.x("base_right"), r.x("write_right"));
                    near(r.x("x"), r.x("base_x"));
                    near(r.x("v"), 0.);
                    let gap = r.x("x") - 2. * r.x("shift");
                    let u = r.x("first_v").abs();
                    near(last - first, 2. * gap.abs() / (8. + u));
                    near(
                        r.x("final_v").abs(),
                        2. * u * u / (8. + (64. + 2. * u * u).sqrt()),
                    );
                    near(l + h + r.x("final_v").powi(2) / 256., 2. * r.x("back_left"));
                    assert_eq!(gap > 0., l > h);
                }
                if r.s("series") == "shift" {
                    let x = r.x("x");
                    outcomes[if x == 0. {
                        0
                    } else if r.x("shift") == 0. {
                        1
                    } else if (x > 0.) == (l > h) {
                        2
                    } else {
                        3
                    }] += 1;
                }
                if r.s("series") == "overlap" {
                    match r.s("k") {
                        "0" => {
                            assert!(last < end);
                            assert!(r.x("x").abs() < r.x("base_x").abs());
                            if r.x("mass") == 1. / 48. {
                                near(l, h);
                                near(l, r.x("back_left"));
                            } else {
                                assert_eq!(l > h, (r.x("offset") < 1.) == (r.x("mass") > 1. / 48.));
                            }
                        }
                        "1" => assert!(first < end && end < last),
                        "2" => assert!(first > end),
                        _ => panic!("unknown timing"),
                    }
                }
            }
            assert_eq!(outcomes, [16, 16, 46, 18]);
            assert_eq!(undefined, 17);
        }
        if name == "crossed" {
            let [short_hit, short_miss, long_hit, long_miss, by_energy, by_time] = rows.as_slice()
            else {
                panic!("six second-lap controls required")
            };
            for r in &rows {
                near(r.x("total"), short_hit.x("total"));
                near(r.x("p"), 0.);
                near(r.x("incident"), short_hit.x("incident"));
                near(r.x("back"), short_hit.x("back"));
                assert_eq!(r.s("blows") == "1", r.s("die") == "111");
                assert_eq!(r.x("work") > 0., r.s("blows") == "1");
                let j = (r.x("back") + r.x("next")) / 4.;
                near(r.x("back") - r.x("next"), j * (r.x("incoming_v") + 4. * j));
            }
            for (hit, miss) in [(short_hit, short_miss), (long_hit, long_miss)] {
                near(hit.x("turn"), miss.x("turn"));
                near(hit.x("span"), miss.x("span"));
                assert!(hit.x("gap") < miss.x("gap"));
                assert!(hit.x("incoming_v") < miss.x("incoming_v"));
                assert!(hit.x("next") > miss.x("next"));
                assert!(hit.x("period") < miss.x("period"));
            }
            assert!(short_miss.x("next") > long_hit.x("next"));
            near(by_energy.x("next"), short_hit.x("next"));
            near(by_time.x("period"), short_hit.x("period"));
            assert!(by_time.x("next") - short_hit.x("next") > 1e-5);
            assert!(by_energy.x("period") - short_hit.x("period") > 9e-4);
        }
        if name == "length" {
            let pick = |l: &str| {
                rows.iter()
                    .find(|r| r.s("route") == "free" && r.s("l") == l)
                    .unwrap()
            };
            for key in ["sent", "return_energy", "escaped"] {
                assert_eq!(pick("111").s(key), pick("112").s(key))
            }
        }
    }
    for ((_, n, _), (count, energy)) in waves {
        if (8..=512).contains(&n.parse::<usize>().unwrap()) {
            near(count, 0.);
            near(energy, 0.)
        }
    }
    assert_eq!(readings.keys().copied().collect::<Vec<_>>(), [0, 1, 2]);
}

fn main() -> ExitCode {
    let code = compare_tables::check("keel", TABLES, compare);
    if code == ExitCode::SUCCESS {
        inspect(Path::new("docs/keel"));
        inspect(Path::new(&std::env::args_os().nth(1).unwrap()));
        println!("Checked physical balances, contacts, optical aliases, client decisions and independent replay.");
    }
    code
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_events_and_control_changes_are_errors() {
        for (k, x, y) in [
            ("tag", "W", "T"),
            ("first", "NA", "0."),
            ("price", "NaN", "NaN"),
            ("sent", "1.0", "1.000000000001"),
            ("x", "0.0", "0.1"),
            ("v", "0.0", "0.000000000001"),
        ] {
            assert!(compare("scale", k, x, y).is_err());
        }
        assert!(compare("length", "gap", "0.25", "0.250000000000001").is_ok());
    }
}
