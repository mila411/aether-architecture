#![forbid(unsafe_code)]
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_reed"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn the_wire_has_no_dates() {
    let wire = |id: &str, kind: &str| {
        let r = invoke(&["wire", id, "right", kind, "3", "128"]);
        assert!(r.status.success() && r.stderr.is_empty());
        String::from_utf8(r.stdout).unwrap()
    };
    assert_eq!(wire("empty", "closure"), "W\nT\n");
    assert_eq!(wire("loop", "closure"), wire("empty", "closure"));
    assert_eq!(wire("loop", "proof"), "T\nW\n");
    assert_eq!(wire("empty", "proof"), "T\n");
    assert_eq!(wire("quiet", "closure"), "T\n");
}

#[test]
fn a_pressure_copy_and_a_motion_control() {
    for hand in ["left", "right"] {
        let window = |id: &str| {
            let r = invoke(&["window", id, hand, "256", "256"]);
            assert!(r.status.success());
            r.stdout
        };
        let a = window("glass");
        assert_eq!(a, window("mask"));
        assert_ne!(a, window("motion"));
    }
}

#[test]
fn the_reader_can_use_an_undated_pipe() {
    let mut light = Command::new(env!("CARGO_BIN_EXE_reed"))
        .args(["expose", "wrong", "right", "512", "128"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let r = Command::new(env!("CARGO_BIN_EXE_reed"))
        .args(["read", "right"])
        .stdin(light.stdout.take().unwrap())
        .output()
        .unwrap();
    assert!(light.wait().unwrap().success() && r.status.success());
    assert!(String::from_utf8(r.stdout)
        .unwrap()
        .contains("incident=-0.344"));
    for args in [
        &["read", "left"][..],
        &["connect", "NaN", "128"],
        &["expose", "bare", "left", "512", "128"],
        &["lab", "fixed", "0"],
    ] {
        let d = invoke(args);
        assert!(!d.status.success() && d.stdout.is_empty());
    }
}
