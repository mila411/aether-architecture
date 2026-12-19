//! End-to-end tests. The input carries no timing, tag, or ledger.
mod support;
use std::{fs, path::Path, process::Command};

fn sea(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_sea"));
    command.arg("afterlight").args(args);
    command
}

fn run(args: &[&str]) -> Vec<u8> {
    let out = sea(args).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

fn read(tape: &[u8], args: &[&str]) -> String {
    let out = support::pipe(&mut sea(args), tape);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn a_local_eye_hears_a_sign_and_a_fixed_sensor_can_invent_one() {
    let tape = run(&["measure", "+-", "direct"]);
    let text = std::str::from_utf8(&tape).unwrap();
    assert!(text.starts_with("b1,b2,b3,b4,b5,b6,b7,b8\n"));
    assert_eq!(text.lines().count(), 2);
    assert_eq!(
        read(&tape, &["read"]),
        "code,incident,matches,status\n+-,direct,1,unique\n"
    );
    let held = run(&["measure", "0+", "direct", "alias"]);
    assert!(read(&held, &["read", "free", "5"]).ends_with("++,direct,1,unique\n"));
    assert!(read(&held, &["read", "hold", "5"]).ends_with("??,?,4,tie\n"));
    assert!(read(&held, &["read", "hold", "7"]).ends_with("0+,direct,1,unique\n"));
    let quenched = run(&["measure", "+-", "direct", "off"]);
    assert!(read(&quenched, &["read"]).ends_with("??,?,0,missing\n"));
}

#[test]
fn repeating_the_common_ceiling_recovers_the_archived_phase_record() {
    let tape = run(&["measure", "+-", "direct", "phase"]);
    assert!(read(&tape, &["read", "phase", "8"]).ends_with("+-,direct,1,unique\n"));
    let fields = std::str::from_utf8(&tape).unwrap().lines().nth(1).unwrap();
    let record = include_str!("../../../docs/afterlight/envelope.csv")
        .lines()
        .find(|r| r.starts_with("phase,240,240,+-,direct,0.5,false,"))
        .unwrap();
    for (a, b) in fields.split(',').zip(record.split(',').skip(23)) {
        assert!((a.parse::<f64>().unwrap() - b.parse::<f64>().unwrap()).abs() < 1e-12);
    }
}

#[test]
fn a_reader_refuses_metadata_and_unphysical_receipts() {
    let header = "b1,b2,b3,b4,b5,b6,b7,b8";
    let valid = "0,0,0,0,0,0,0,0";
    for invalid in [
        format!("{header},code\n{valid},+-"),
        format!("{header}\n{valid},0"),
        format!("{header}\n{valid}\n{valid}"),
        format!("{header}\n{valid}{}", "0".repeat(520)),
        format!("{header}\nNaN,0,0,0,0,0,0,0"),
        format!("{header}\n-0.1,0,0,0,0,0,0,0"),
        format!("{header}\n1,0.1,0,0,0,0,0,0"),
        format!("{header}\n0,0,0,0,0"),
        String::new(),
    ] {
        let out = support::pipe(&mut sea(&["read"]), invalid.as_bytes());
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
    }
    for args in [
        &["read", "free", "15"][..],
        &["read", "bad"],
        &["read", "eye", "5", "lie"],
        &["measure", "+-", "direct", "other"],
        &["measure", "00", "bad"],
        &["measure", "??", "direct"],
        &["read", "hold", "7", "guard", "+-"],
    ] {
        let tape = format!("{header}\n{valid}\n");
        let out = support::pipe(&mut sea(args), tape.as_bytes());
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn the_frozen_templates_and_the_blind_scores_are_reproducible() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for (op, file) in [("calibrate", "calibration.csv"), ("scores", "scores.csv")] {
        let result = run(&[op, root.to_str().unwrap()]);
        assert!(result == fs::read(root.join("afterlight").join(file)).unwrap());
    }
}

#[test]
fn the_offline_room_contains_only_the_expected_measurement_tables() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let result = run(&["report", root.to_str().unwrap()]);
    assert!(result == fs::read(root.join("afterlight/index.html")).unwrap());
    let html = std::str::from_utf8(&result).unwrap();
    for name in [
        "envelope",
        "shutters",
        "calibration",
        "course",
        "shared",
        "gates",
    ] {
        assert_eq!(html.matches(&format!("@afterlight/{name}\n")).count(), 1);
    }
    assert!(!html.contains("@@RECORDS@@") && !html.contains("<script src="));
    let missing = sea(&["report", "missing-archive"]).output().unwrap();
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());
}

#[test]
fn the_late_counter_has_no_access_to_the_laboratory_labels() {
    let rows = include_str!("../../../docs/afterlight/shared.csv");
    for (light, source) in [
        ("lit", "on"),
        ("lit", "off"),
        ("dark", "on"),
        ("dark", "off"),
    ] {
        let bytes = run(&["late", "+-", light, source]);
        let mut input = std::str::from_utf8(&bytes).unwrap().lines();
        assert_eq!(input.next(), Some("b1,b2,b3,b4,b5,b6,b7,b8"));
        let receipt: Vec<_> = input.next().unwrap().split(',').collect();
        assert_eq!(receipt.len(), 8);
        assert_eq!(input.next(), None);
        let record = rows
            .lines()
            .find(|r| r.starts_with(&format!("{light},240,240,+-,{source},")))
            .unwrap();
        for (a, b) in receipt.iter().zip(record.split(',').skip(23)) {
            assert!((a.parse::<f64>().unwrap() - b.parse::<f64>().unwrap()).abs() < 1e-12);
        }
    }
}
