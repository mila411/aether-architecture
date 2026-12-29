#![forbid(unsafe_code)]
use std::io::Write;
use std::process::{Command, Stdio};

fn output(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_harp"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}
fn read(input: &str) -> String {
    detect("read", input)
}
fn detect(command: &str, input: &str) -> String {
    let mut p = Command::new(env!("CARGO_BIN_EXE_harp"))
        .arg(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let r = p.wait_with_output().unwrap();
    assert!(r.status.success());
    String::from_utf8(r.stdout).unwrap()
}
#[test]
fn a_mark_has_a_lifetime() {
    for (name, t, state) in [
        ("catch", "16", "UNBOUND"),
        ("catch", "21", "RIGHT"),
        ("catch", "28", "RIGHT"),
        ("catch", "29", "UNBOUND"),
        ("catch", "37", "LEFT"),
        ("assist", "20", "LEFT"),
        ("assist", "24", "UNBOUND"),
        ("assist", "29", "RIGHT"),
        ("assist", "61", "LEFT"),
        ("return", "21", "LEFT"),
    ] {
        assert_eq!(output(&["mark", name, t]).trim(), state);
    }
}
#[test]
fn no_fresh_flash_or_wait_can_supply_a_missing_sample() {
    let pad = output(&["lamp", "pad", "48"]);
    let bare = output(&["lamp", "bare", "48"]);
    let a = output(&["lamp", "pad", "24"]);
    assert!(!a.is_empty());
    assert_eq!(a, output(&["lamp", "bare", "24"]));
    assert!(pad.starts_with(&a) && bare.starts_with(&a));
    assert!(a
        .lines()
        .all(|w| w.len() == 16 && w.bytes().all(|b| b.is_ascii_hexdigit())));
    assert_eq!(read(&a), "");
    assert_eq!(read(&pad), "TOUCH\n");
    assert_eq!(read(&bare), "");
    assert_eq!(pad, output(&["lamp", "pad", "64"]));
    assert_eq!(bare, output(&["lamp", "bare", "64"]));
    // The immutable display can miss a real engagement or fire in its absence.
    for (name, answer) in [("dim", "TOUCH\n"), ("narrow", ""), ("full", "TOUCH\n")] {
        assert_eq!(read(&output(&["lamp", name, "48"])), answer);
    }
}
#[test]
fn the_rotor_is_a_local_mark_with_a_finite_calibration() {
    for (n, name, fired) in [
        ("16", "live", true),
        ("16", "slack", true),
        ("24", "live", true),
        ("24", "slack", false),
        ("64", "live", true),
        ("64", "slack", false),
        ("64", "leaky", true),
        ("64", "faint", false),
        ("64", "strong", true),
    ] {
        let stream = output(&["spin", name, "48", n]);
        assert!(!stream.is_empty());
        let last = stream.lines().last().unwrap();
        let expected = if fired { "TOUCH\n" } else { "" };
        assert_eq!(detect("trip", &stream), expected);
        // No previously delivered sample or timestamp is necessary.
        assert_eq!(detect("trip", &format!("{last}\n")), expected);
    }
    assert_eq!(detect("trip", ""), "");
}

#[test]
fn a_control_with_no_meaning_is_rejected() {
    for args in [
        &["run", "catch", "22", "64", "q"][..],
        &["run", "catch", "15", "64", "loose"],
        &["run", "eight", "0"],
        &["run", "nine", "16"],
        &["mark", "pad", "24"],
        &["lamp", "pad", "48", "15"],
        &["read", "clock"],
        &["bench", "wheels", "once"],
        &["bench", "wheels", "late", "24", "0"],
        &["bench", "wheels", "duet", "24"],
        &["bench", "time", "late", "24"],
        &["wheels", "late", "24"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_harp"))
            .args(args)
            .output()
            .unwrap();
        assert!(!out.status.success() && out.stdout.is_empty());
    }
}

#[test]
fn the_lamp_can_lose_every_witness_before_the_skin_reacts() {
    let seen = output(&["beam", "slipped", "11"]);
    assert_eq!(seen.lines().count(), 34);
    assert_eq!(seen.len(), 1156);
    for name in ["slipped", "slipped-bare"] {
        assert_eq!(seen, output(&["beam", name, "48"]));
    }
    let hit = output(&["run", "slipped", "11"]);
    let miss = output(&["run", "slipped-bare", "11"]);
    assert!(hit.contains("first pad compression on section 600"));
    assert!(!miss.contains("first pad compression"));
    assert_eq!(detect("listen", &seen), "");
    assert_eq!(detect("early", &seen), "");
}

#[test]
fn an_earlier_return_can_keep_turning_inside_the_lamp() {
    let decode = |s: &str| f64::from_bits(u64::from_str_radix(s, 16).unwrap());
    for name in ["duet", "unguarded", "slipped"] {
        let sample = output(&["wheels", name, "48"]);
        let sum = output(&["beam", name, "48"]);
        assert!(!sample.is_empty());
        assert_eq!(sample.lines().count(), sum.lines().count());
        let mut prev = [0., 0.];
        for (split, scalar) in sample.lines().zip(sum.lines()) {
            let fields = split.split(' ').map(decode).collect::<Vec<_>>();
            let [p, r, t, power] = fields[..] else {
                panic!("bad sample")
            };
            let (spin, input) = scalar.split_once(' ').unwrap();
            assert_eq!(power, decode(input));
            assert!((r.hypot(t) - decode(spin)).abs() < 2e-14);
            // The price of the shot can be recovered in every light plane.
            assert!((r * r + t * t + p * p / 16. - 8. * p - 0.25006103515625).abs() < 1e-14);
            assert!(prev[0] <= r && prev[1] <= t);
            assert!(prev[0] == r || prev[1] == t);
            if prev[1] > 0. {
                assert_eq!(prev[0], r);
            }
            prev = [r, t];
        }
        assert_eq!(prev[1] > 0., name != "slipped");
        for how in ["compare", "level"] {
            let expected = if name == "duet" { "PRESS\n" } else { "" };
            assert_eq!(detect(how, &sample), expected);
            assert_eq!(detect(how, ""), "");
        }
    }
    let pulse = output(&["wheels", "duet", "24"]);
    assert_eq!(detect("compare", &output(&["wheels", "duet", "23"])), "");
    let last = format!("{}\n", pulse.lines().last().unwrap());
    assert_eq!(detect("compare", &last), "PRESS\n");
    assert_eq!(detect("level", &last.repeat(3)), "PRESS\n");
}

#[test]
fn the_two_displays_disagree_about_a_spring_that_has_already_gone() {
    let common = output(&["wheels", "unguarded", "22"]);
    let bare = output(&["wheels", "unguarded", "23"]);
    assert!(!common.is_empty());
    for (history, old, new) in [("once", "", "PRESS\n"), ("late", "TOUCH\n", "")] {
        let scalar = output(&["bench", "beam", history, "48"]);
        let wheels = output(&["bench", "wheels", history, "48"]);
        assert_eq!(detect("listen", &scalar), old);
        assert_eq!(detect("compare", &wheels), new);
        assert_eq!(detect("level", &wheels), new);
        // A change of hardware is not itself a message to the lamp.
        assert_eq!(output(&["bench", "wheels", history, "22"]), common);
        let before = output(&["bench", "wheels", history, "23"]);
        assert_ne!(before, bare);
        assert_eq!(detect("compare", &before), "");
        let first = output(&["bench", "wheels", history, "24"]);
        assert!(wheels.starts_with(&first) && first.starts_with(&before));
        let last = first.lines().last().unwrap();
        assert_eq!(detect("compare", last), new);
        assert_eq!(scalar.lines().count(), wheels.lines().count());
        for (a, b) in scalar.lines().zip(wheels.lines()) {
            // The difference in the two verdicts costs no second optical sample.
            assert_eq!(a.len(), 33);
            assert_eq!(b.len(), 67);
            assert_eq!(&a[17..], &b[51..]);
        }
    }
}

#[test]
fn single_world_controls_recover_the_archived_illuminated_planes() {
    // Compare local optical readings only. Dates and reference values stay
    // in this test process. The sender never opens the tables.
    let table = include_str!("../../../docs/harp/duet_light.csv");
    let number = |word: &str| f64::from_bits(u64::from_str_radix(word, 16).unwrap());
    let mut total = 0;
    for n in ["32", "64", "128"] {
        for (history, j) in [("once", 8), ("late", 11)] {
            let beam = output(&["bench", "beam", history, "48", n]);
            let mut samples = beam.lines();
            for line in table.lines().skip(1) {
                let row: Vec<_> = line.split(',').collect();
                if row[0] != n {
                    continue;
                }
                let spin = row[j].parse::<f64>().unwrap();
                let power = row[j + 1].parse::<f64>().unwrap();
                if power > 0. {
                    let (s, p) = samples.next().unwrap().split_once(' ').unwrap();
                    assert!((number(s) - spin).abs() < 1e-13);
                    assert!((number(p) - power).abs() < 1e-13);
                    total += 1;
                }
            }
            assert!(samples.next().is_none());
        }
    }
    assert_eq!(total, 1016);
}

#[test]
fn reject_damaged_wheel_readings_before_any_decision() {
    let zero = "0000000000000000";
    let one = "3ff0000000000000";
    for line in [
        format!("{zero} {one} {one}"),
        format!("{zero} {one} {one} {zero}"),
        format!("{zero} {one} {one} {one} {one}"),
        format!("{zero} {one} 7ff8000000000000 {one}"),
        format!("{zero} bff0000000000000 {one} {one}"),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_harp"))
            .arg("level")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{line}").unwrap();
        let r = child.wait_with_output().unwrap();
        assert!(!r.status.success() && r.stdout.is_empty());
    }
}

#[test]
fn joint_observation_requires_only_one_illuminated_plane() {
    let signal = output(&["beam", "duet", "48", "64"]);
    let empty = output(&["beam", "unguarded", "48", "64"]);
    assert!(signal
        .lines()
        .all(|s| s.len() == 33 && s.as_bytes()[16] == b' '));
    for method in ["early", "listen"] {
        assert_eq!(detect(method, ""), "");
        assert_eq!(detect(method, &signal), "TOUCH\n");
        assert_eq!(detect(method, &empty), "");
        let parse = |w: &str| f64::from_bits(u64::from_str_radix(w, 16).unwrap());
        let sample = signal
            .lines()
            .find(|s| {
                let (a, b) = s.split_once(' ').unwrap();
                let (a, b) = (parse(a), parse(b));
                if method == "early" {
                    a >= 0.368 && b < 1e-5
                } else {
                    a >= 0.3964 && b < 8e-4
                }
            })
            .unwrap();
        assert_eq!(detect(method, sample), "TOUCH\n");
    }
    let partial = output(&["beam", "duet", "24", "64"]);
    assert_eq!(detect("early", &partial), "TOUCH\n");
    assert_eq!(detect("listen", &partial), "");
}
