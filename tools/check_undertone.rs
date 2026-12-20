#![forbid(unsafe_code)]
//! External checks on the archive. No dependence on either production solver.
mod compare_tables;
use std::process::ExitCode;

const FILES: &[(&str, usize)] = &[
    ("ablate", 288),
    ("bands", 1008),
    ("bridge", 56),
    ("budget", 104),
    ("calibration", 243),
    ("candidates", 192),
    ("controls", 144),
    ("cross", 16),
    ("distances", 528),
    ("drift", 120),
    ("fixed", 432),
    ("guide", 360),
    ("lineage", 112),
    ("local", 504),
    ("local_tasks", 24),
    ("longer", 3456),
    ("modes", 9),
    ("optical", 432),
    ("orbit", 4096),
    ("parallel", 144),
    ("partition", 100),
    ("perturb", 1250),
    ("phase", 240),
    ("profiles", 138),
    ("return", 216),
    ("ring", 10240),
    ("serial", 128),
    ("single", 360),
    ("starts", 1037),
    ("tasks", 48),
    ("traces", 4608),
    ("tuning", 729),
    ("turns", 413),
];

fn number(x: &str) -> Result<f64, &'static str> {
    x.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or("nonfinite or invalid number")
}
fn compare(table: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    let residual = matches!(key, "error" | "relative_error" | "worst_error");
    let physical = residual
        || matches!(
            key,
            "motion"
                | "heat"
                | "removed"
                | "at_peak"
                | "at_gap"
                | "energy"
                | "unprompted"
                | "cosine"
                | "signed_energy"
                | "parent"
                | "source"
                | "delivered_y"
                | "escaped"
                | "cooled"
                | "flight"
                | "retired"
                | "weak_at_gap"
                | "dark"
                | "bright"
                | "previous"
                | "contrast"
                | "left"
                | "right"
                | "incident"
                | "heat_a"
                | "heat_b"
                | "lamp_energy"
                | "overlap"
                | "spread"
                | "cold_step"
                | "warm_step"
                | "max_departure"
                | "closest"
                | "farthest"
                | "before"
                | "after"
                | "measured"
                | "predicted"
                | "lamps"
                | "delivered"
                | "stored"
                | "fraction"
                | "reflected"
                | "stock"
                | "estimate"
                | "replay_error"
                | "second_error"
                | "far_max"
                | "start_a"
                | "start_b"
                | "via_y"
                | "p0"
                | "p1"
                | "p2"
                | "incident_per_line"
                | "extra_in_window"
                | "basis"
                | "remaining"
                | "emerged"
                | "near"
                | "mid"
                | "far"
        )
        || (key == "initial" && table != "ring")
        || (key == "start" && table == "guide");
    if !physical || a.is_empty() || b.is_empty() {
        return if a == b {
            Ok(0.)
        } else {
            Err("parameter, event, count, class or blank changed")
        };
    }
    let (x, y) = (number(a)?, number(b)?);
    let err = (x - y).abs();
    if residual {
        let limit = if key == "relative_error" {
            1e-11
        } else {
            2e-10
        };
        if !(0.0..=limit).contains(&x) || !(0.0..=limit).contains(&y) {
            return Err("energy residual exceeds budget");
        }
    } else {
        let floor = if matches!(
            key,
            "closest"
                | "farthest"
                | "at_peak"
                | "at_gap"
                | "weak_at_gap"
                | "unprompted"
                | "dark"
                | "bright"
        ) {
            3e-15
        } else {
            2e-12
        };
        if err > floor + 2e-10 * x.abs().max(y.abs()) {
            return Err("optical or material reading changed");
        }
    }
    Ok(err)
}

fn main() -> ExitCode {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--names")) {
        for (name, _) in FILES {
            println!("{name}");
        }
        return ExitCode::SUCCESS;
    }
    compare_tables::check("undertone", FILES, compare)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;
    type Row = BTreeMap<String, String>;

    fn rows(file: &str) -> Vec<Row> {
        let text = fs::read_to_string(format!("docs/{file}.csv")).unwrap();
        let mut lines = text.lines();
        let header = lines.next().unwrap();
        lines
            .map(|s| {
                header
                    .split(',')
                    .zip(s.split(','))
                    .map(|(k, v)| (k.to_owned(), v.to_owned()))
                    .collect()
            })
            .collect()
    }
    fn read(name: &str) -> Vec<Row> {
        rows(&format!("undertone/{name}"))
    }
    fn n(r: &Row, k: &str) -> f64 {
        number(&r[k]).unwrap()
    }

    #[test]
    fn check_every_cell_and_reject_changes() {
        let mut total = 0;
        for &(name, count) in FILES {
            let s = fs::read_to_string(format!("docs/undertone/{name}.csv")).unwrap();
            compare_tables::table(compare, name, count, &s, &s).unwrap();
            total += count;
        }
        assert_eq!(total, 31775);
        for (key, a, b) in [
            ("leader", "1", "0"),
            ("contrast", "", "0"),
            ("heat", "NaN", "NaN"),
            ("error", "0", "1e-4"),
            ("fraction", "0.44", "0.44e-4"),
            ("at_peak", "1e-12", "0"),
        ] {
            assert!(compare("orbit", key, a, b).is_err());
        }
    }

    #[test]
    fn closed_heat_projection_and_interband_control() {
        for row in read("fixed") {
            let phase = std::f64::consts::PI * n(&row, "gap") / n(&row, "bands");
            let eigenvalue = 1. - 2. * n(&row, "diffusion") * (1. - phase.cos());
            let expected = n(&row, "initial") * eigenvalue.powf(n(&row, "sweeps"));
            assert!((n(&row, "after") - n(&row, "before")).abs() < 2e-13);
            assert!((n(&row, "measured") - expected).abs() < 5e-13);
        }
        for r in read("cross") {
            assert!((n(&r, "heat") + n(&r, "removed") - 0.6).abs() < 1e-13);
            if r["probe_bin"] != r["pump_bin"] {
                assert!(n(&r, "overlap").abs() < 1e-5);
                assert_eq!(n(&r, "max_departure") > 1.9, r["softening"] == "12");
            }
        }
        let ms = read("modes");
        let f = |k: &str| ms.iter().find(|r| r["case"] == k).unwrap();
        assert_eq!(f("cut")["estimate"], f("small")["estimate"]);
        assert_eq!(n(f("cut"), "far_max"), 0.);
        assert_eq!(n(f("disconnected"), "peaks"), 0.);
        assert!(n(f("base"), "replay_error") < 3e-5 && n(f("base"), "second_error") > 1.);
    }

    #[test]
    fn old_and_new_experiments_share_the_zero_flux_limit() {
        let old = rows("refrain/intervals");
        let mut checked = 0;
        let mut masks = 0;
        for r in read("bands").iter().filter(|r| r["diffusion"] == "0") {
            let p = old
                .iter()
                .find(|p| {
                    p["generation"] == r["generation"]
                        && p["first"] == r["gap"]
                        && p["second"].is_empty()
                        && p["polarity"] == "1"
                })
                .unwrap();
            assert_eq!(p["peak"], r["peak"]);
            for (k, u) in [
                ("at_delay", "at_gap"),
                ("at_peak", "at_peak"),
                ("energy", "signed_energy"),
                ("cosine", "cosine"),
            ] {
                compare("bands", u, &p[k], &r[u]).unwrap();
            }
            if !r["exact"].is_empty() {
                assert_eq!(p["exact"], r["exact"]);
                assert_eq!(p["common_exact"], r["common_exact"]);
                masks += 1;
            }
            checked += 1;
        }
        assert_eq!((checked, masks), (168, 72));
    }

    #[test]
    fn a_failed_delayed_word_is_not_evidence_of_identical_records() {
        let bands = read("bands");
        for (d, counts) in [
            (0., [18, 13, 7]),
            (1. / 512., [16, 12, 6]),
            (1. / 128., [12, 10, 6]),
            (1. / 32., [8, 7, 4]),
            (0.125, [4, 4, 2]),
            (0.25, [3, 3, 2]),
        ] {
            for (g, count) in [0, 1, 32].into_iter().zip(counts) {
                let good: Vec<_> = bands
                    .iter()
                    .filter(|r| {
                        n(r, "diffusion") == d
                            && r["generation"] == g.to_string()
                            && r["exact"] == "256"
                    })
                    .map(|r| n(r, "gap") as usize)
                    .collect();
                assert_eq!(good, (1..=count).collect::<Vec<_>>());
            }
        }
        let local = read("local");
        let scored = local
            .iter()
            .filter(|r| !r["exact"].is_empty())
            .collect::<Vec<_>>();
        assert_eq!(scored.len(), 216);
        for r in scored {
            assert_eq!(r["exact"], "1");
            assert!(n(r, "dark") >= n(r, "bright"));
        }
        for r in read("distances") {
            let e = 2. * n(&r, "error_bound");
            assert_eq!(n(&r, "closest") > e, n(&r, "unique") == 24.);
            assert_eq!(n(&r, "distinct_pairs") == 300., r["unique"] == "24");
            if r["generation"] == "1" && r["level"] == "0.125" && n(&r, "error_bound") == 1e-9 {
                assert_eq!(
                    r["unique"],
                    if r["instrument"] == "balanced" {
                        "24"
                    } else {
                        "2"
                    }
                );
            }
        }
    }

    fn preference(r: &Row) -> i32 {
        let (a, b) = (n(r, "previous"), n(r, "contrast"));
        if a.min(b) > 0.5 {
            1
        } else if a.max(b) < -0.5 {
            -1
        } else {
            0
        }
    }

    #[test]
    fn a_retired_guide_can_invert_a_preference() {
        for r in read("guide") {
            let received = n(&r, "start") + n(&r, "lamps");
            let left = n(&r, "escaped") + n(&r, "cooled") + n(&r, "flight") + n(&r, "stored");
            assert!((received - left).abs() < 5e-11);
            if r["transmission"] == "0.25" {
                assert_eq!(
                    preference(&r) != 0,
                    matches!(r["delay"].as_str(), "13" | "28")
                );
            }
        }
        for r in read("serial") {
            let invert = r["delay"] == "13" && n(&r, "stage") as u32 % 2 == 1;
            assert_eq!(
                preference(&r),
                if (r["gap"] == "1") ^ invert { -1 } else { 1 }
            );
        }
        for r in read("budget") {
            if r["stage"] == "8" {
                assert_eq!(preference(&r) == 0, r["case"] == "similar_energy");
            }
        }
        for r in read("lineage") {
            let bright = matches!(r["gap"].as_str(), "0" | "2") ^ (n(&r, "stage") as u32 % 2 == 1);
            for key in ["previous", "fraction"] {
                assert!(if bright {
                    n(&r, key) > 0.6
                } else {
                    n(&r, key) < 0.2
                });
            }
            assert!((n(&r, "reflected") / n(&r, "incident") - n(&r, "fraction")).abs() < 1e-12);
        }
    }

    #[test]
    fn recover_the_transition_record_using_only_escaped_energy() {
        let mut sequence = vec![];
        let mut last = None;
        for r in read("orbit") {
            let mut v = [n(&r, "p0"), n(&r, "p1"), n(&r, "p2")];
            let original = v;
            v.sort_by(f64::total_cmp);
            let winner = if v[2] - v[1] > 1e-6 * n(&r, "incident_per_line") {
                original
                    .iter()
                    .position(|&x| x == v[2])
                    .unwrap()
                    .to_string()
            } else {
                String::new()
            };
            assert_eq!(winner, r["leader"]);
            let end = n(&r, "end") as usize;
            if Some(&winner) != last.as_ref() || end == 983040 {
                sequence.push((end, winner.clone()));
            }
            last = Some(winner);
        }
        assert_eq!(sequence.len(), 45);
        let starts = read("starts");
        for gap in 1..=24 {
            let changes: Vec<_> = starts
                .iter()
                .filter(|r| r["gap"] == gap.to_string())
                .map(|r| (n(r, "end") as usize, r["leader"].clone()))
                .collect();
            if gap == 2 {
                assert_eq!(changes, vec![(240, String::new()), (983040, String::new())]);
            } else {
                assert_eq!(changes, sequence);
            }
        }
        let perturb = read("perturb");
        for case in ["lamp", "exposure"] {
            for gap in ["1", "2"] {
                for eps in [0., 1e-12, 1e-10, 1e-8, 1e-6, 1e-4, 1e-2] {
                    let late = perturb
                        .iter()
                        .filter(|r| {
                            r["gap"] == gap
                                && r["case"] == case
                                && n(r, "epsilon") == eps
                                && n(r, "end") > 491520.
                                && !r["leader"].is_empty()
                        })
                        .count();
                    assert!(if eps == 0. { late == 0 } else { late >= 10 });
                }
            }
        }
    }
}
