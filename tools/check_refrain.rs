#![forbid(unsafe_code)]
//! Independent archive checks. No link to the solver or its target function.
mod compare_tables;
#[cfg(test)]
use std::fs;
use std::process::ExitCode;

const FILES: [(&str, usize); 13] = [
    ("scan", 648),
    ("words", 2560),
    ("controls", 188),
    ("wear", 1536),
    ("echoes", 24),
    ("splits", 36),
    ("transfer", 156),
    ("lineage", 128),
    ("phase", 24),
    ("arrivals", 1316),
    ("ledger", 1568),
    ("intervals", 856),
    ("budget", 44),
];

fn compare(table: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    // Parameters, events, masks, blanks and counts are exact. Several
    // names mean counts in one table and signed amplitudes in another.
    let real = matches!(
        key,
        "dark"
            | "bright"
            | "threshold"
            | "distance"
            | "short_gap"
            | "motion"
            | "heat"
            | "cooled"
            | "escaped"
            | "error"
            | "parent_error"
            | "student_error"
            | "y_energy"
            | "ratio"
            | "at_gap"
            | "cosine"
            | "off_target"
            | "remaining"
            | "removed"
            | "incoming"
            | "twin_energy"
            | "initial"
            | "delivered_y"
            | "flight"
            | "parent"
            | "max_power_difference"
            | "max_signed_defect"
            | "x"
            | "y"
            | "out_x"
            | "out_y"
            | "y6"
            | "y7"
            | "at_peak"
            | "at_delay"
    ) && (table, key) != ("scan", "ratio")
        || (table == "arrivals" && matches!(key, "opposed" | "aligned"))
        || (key == "gap" && matches!(table, "scan" | "splits"))
        || (key == "energy" && matches!(table, "words" | "wear" | "intervals" | "echoes"));
    if !real || a.is_empty() || b.is_empty() {
        return if a == b {
            Ok(0.)
        } else {
            Err("different parameter, event, decision, count or blank")
        };
    }
    let finite = |v: &str| {
        v.parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or("invalid number")
    };
    let x = finite(a)?;
    let y = finite(b)?;
    if key.ends_with("error") && (!(0.0..=2e-12).contains(&x) || !(0.0..=2e-12).contains(&y)) {
        return Err("energy residual outside the budget");
    }
    let error = (x - y).abs();
    if error > 2e-12 + 2e-10 * x.abs().max(y.abs()) {
        return Err("reading changed");
    }
    Ok(error)
}

// The leftmost input character is the earliest contact. Compute on whole
// integers independently of the contact-by-contact experiment.
#[cfg(test)]
fn expected(example: &str, word: &str) -> u64 {
    assert_eq!(word.len(), 8);
    let input = u64::from_str_radix(word, 2).unwrap().reverse_bits() >> 56;
    let a = input << 6;
    let b = input << 7;
    match example {
        "single" => a,
        "opposed" => a ^ b,
        "aligned" => a | b,
        "faint" => a & b,
        "sum_first" | "difference_first" => (input << 13) ^ (input << 15),
        _ => panic!("unknown example"),
    }
}

#[cfg(test)]
fn mask(s: &str) -> u64 {
    assert_eq!(s.len(), 16);
    u64::from_str_radix(s, 16).unwrap()
}

#[cfg(test)]
fn numbers(row: &[&str], start: usize) -> Vec<f64> {
    row[start..].iter().map(|s| s.parse().unwrap()).collect()
}

#[test]
fn archive_has_complete_words_and_independently_timed_answers() {
    let text = fs::read_to_string("docs/refrain/words.csv").unwrap();
    let mut groups = std::collections::BTreeMap::new();
    for row in text.lines().skip(1) {
        let cols: Vec<_> = row.split(',').collect();
        let (bench, example, word) = (cols[0], cols[1], cols[2]);
        let key = (bench, example);
        let entry = groups.entry(key).or_insert((0, 0));
        assert_eq!(word, format!("{:08b}", entry.0));
        entry.0 += 1;
        let want = expected(example, word);
        let seen = mask(cols[4]);
        assert_eq!(mask(cols[3]), want);
        assert_eq!((want & !seen).count_ones().to_string(), cols[5]);
        assert_eq!((seen & !want).count_ones().to_string(), cols[6]);
        assert_eq!((want == seen).to_string(), cols[7]);
        entry.1 += u32::from(want == seen);
    }
    assert_eq!(groups.len(), 10);
    for ((bench, e), (n, good)) in groups {
        assert_eq!(n, 256);
        let correct = match (bench, e) {
            ("pilot", "opposed") => 98,
            ("pilot", "aligned") => 55,
            ("pilot", "faint") => 1,
            ("pilot" | "selected" | "tandem", _) => 256,
            _ => panic!("unknown bench"),
        };
        assert_eq!(good, correct, "{bench} {e}");
    }
}

#[test]
fn accumulated_energy_and_eyes_from_raw_signed_exits() {
    let ledger = fs::read_to_string("docs/refrain/ledger.csv").unwrap();
    let mut budget = 0.;
    let mut seen = 0;
    let mut exposure = 0.;
    for (i, row) in ledger.lines().skip(1).enumerate() {
        let fields: Vec<_> = row.split(',').collect();
        let k = i % 392;
        assert_eq!(k.to_string(), fields[1]);
        if k == 0 {
            budget = 0.;
            seen = 0;
            exposure = 0.;
        }
        let v = numbers(&fields, 2);
        let received = v[0] * v[0] + v[1] * v[1];
        budget += received - v[2] * v[2] - v[3] * v[3] - v[4];
        assert!((budget - v[5] - v[6]).abs() < 2e-12 && v[4..].iter().all(|n| *n >= 0.));
        if k < 328 {
            exposure += received;
        } else if v[3] * v[3] >= 8.03182696315822e-5 {
            seen |= 1_u64 << (k - 328);
        }
        if k == 391 {
            assert!((exposure - 2.).abs() < 1e-13);
            assert_eq!(seen, expected(fields[0], "00111010"));
        }
    }
}

#[test]
fn parity_is_specific_to_the_single_flash_and_the_symmetric_comb() {
    let text = fs::read_to_string("docs/refrain/arrivals.csv").unwrap();
    let mut max = 0_f64;
    for (i, line) in text.lines().skip(1).enumerate() {
        let cols: Vec<_> = line.split(',').collect();
        let k = i % 329;
        if k == 0 {
            max = 0.;
        }
        let y = numbers(&cols, 3);
        let (o, a) = (y[1], y[2]);
        max = max.max((o * o - a * a).abs());
        if cols[..2] == ["0", "0"] {
            assert!((o - if k % 2 == 0 { -a } else { a }).abs() < 1e-13);
            assert!(max < 1e-13);
        } else if k == 328 {
            assert!(max > 1e-5);
        }
    }
}

#[test]
fn detect_a_rounded_mask_a_lost_answer_and_a_failed_energy_balance() {
    for (k, x, y) in [
        ("seen", "00", "0"),
        ("first_wrong", "00111101", "111101"),
        ("bright", "", "0"),
        ("energy", "0", "NaN"),
        ("error", "0", "4e-9"),
        ("heat", "1", "1.0001"),
    ] {
        assert!(compare("words", k, x, y).is_err());
    }
    assert!(compare("arrivals", "opposed", "-0.5000000000001", "-0.50").is_ok());
    assert!(compare("lineage", "opposed", "255", "256").is_err());
}

fn main() -> ExitCode {
    compare_tables::check("refrain", &FILES, compare)
}

#[test]
fn the_same_energy_eye_sees_thirteen_only_in_the_serial_line_at_generation_32() {
    let text = fs::read_to_string("docs/refrain/intervals.csv").unwrap();
    let mut found = 0;
    for row in text.lines().skip(1) {
        let v: Vec<_> = row.split(',').collect();
        if v[4] != "13" || v[3] != "1" || !matches!(v[0], "0" | "32") {
            continue;
        }
        match (v[1], v[2]) {
            ("13", "") | ("6", "6") => {}
            _ => continue,
        }
        let direct_late = v[0] == "32" && v[1] == "13";
        assert_eq!(v[5], if direct_late { "3" } else { "13" });
        assert_eq!(v[14], if direct_late { "1" } else { "256" });
        found += 1;
    }
    assert_eq!(found, 4);
}

#[test]
fn use_changes_the_record_before_the_dark_control_fails() {
    let text = fs::read_to_string("docs/refrain/wear.csv").unwrap();
    let (mut wrong, mut control) = (None, None);
    for row in text.lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let wanted = expected(fields[0], fields[1]);
        let seen = mask(fields[6]);
        assert_eq!(wanted, mask(fields[7]));
        assert_eq!((wanted == seen).to_string(), fields[10]);
        if fields[..2] == ["opposed", "00111010"] {
            if wanted != seen {
                wrong.get_or_insert(fields[2]);
            }
            if fields[12] == "false" {
                control.get_or_insert(fields[2]);
            }
        }
    }
    assert_eq!((wrong, control), (Some("8"), Some("85")));
}

#[test]
fn recompute_transfer_energy_including_the_last_flight() {
    let text = fs::read_to_string("docs/refrain/transfer.csv").unwrap();
    for row in text.lines().skip(1) {
        let f: Vec<_> = row.split(',').collect();
        let v = |i: usize| f[i].parse::<f64>().unwrap();
        let after: f64 = (7..=12).map(v).sum();
        // Delivered Y has already entered the student and must not be charged twice.
        assert!((v(5) - after).abs() < 2e-12);
        if f[0] == "long" {
            assert_eq!(f[17], "1024");
        }
        if f[0] == "second" && f[1] == "aligned" {
            assert_eq!(f[17], "141");
        }
    }
}

#[test]
fn unbroken_answers_are_charged_and_timed_without_a_controller() {
    let text = fs::read_to_string("docs/refrain/budget.csv").unwrap();
    let mut counts = [0; 2];
    let mut best = [0; 2];
    for row in text.lines().skip(1) {
        let v: Vec<_> = row.split(',').collect();
        let index = |i: usize| v[i].parse::<usize>().unwrap();
        let number = |i: usize| v[i].parse::<f64>().unwrap();
        let n = index(0);
        assert!(matches!(n, 0 | 32));
        assert_eq!(index(1) + index(2) + 1, 13);
        assert_eq!(index(3), 64 * n);
        assert_eq!(index(9), 16);
        assert!((number(8) + number(9) - number(10) - number(11) - number(12)).abs() < 2e-12);
        let rev = v[7] == "true";
        let mut word = if rev { 241_u8 } else { 58_u8 };
        let mut expected = String::from("0000000000000");
        for _ in 0..256 {
            expected.push_str(&format!("{word:08b}"));
            word = if rev {
                word.wrapping_sub(73)
            } else {
                word.wrapping_add(73)
            };
        }
        expected.push_str(&"0".repeat(51));
        assert_eq!(v[17].len(), 2112);
        let (mut missed, mut extra, mut first) = (0, 0, None);
        for (k, (a, b)) in v[17].bytes().zip(expected.bytes()).enumerate() {
            if a != b {
                first.get_or_insert(k);
                match a {
                    b'0' => missed += 1,
                    b'1' => extra += 1,
                    _ => panic!("invalid light"),
                }
            }
        }
        assert_eq!(
            (first, missed, extra),
            (Some(index(14)), index(15), index(16))
        );
        if v[5] == "true" {
            assert_eq!(index(1), if n == 0 { 8 } else { 6 });
            best[n / 32] += 1;
            if n == 32 {
                assert_eq!(index(14), if rev { 182 } else { 178 });
            }
        }
        if index(6) == 256 {
            counts[n / 32] += 1;
        }
    }
    assert_eq!(counts, [22, 6]);
    assert_eq!(best, [2, 2]);
}
