#![forbid(unsafe_code)]
//! Launch real processes. Only the signed field crosses each pipe.
use std::io::Write;
use std::process::{Command, Stdio};

fn program(args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_undertone"));
    c.args(args);
    c
}

#[test]
fn full_beam_crosses_two_processes_before_the_isolated_reading() {
    let mut source = program(&["flash", "1"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut first = program(&["send"])
        .stdin(source.stdout.take().unwrap())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut second = program(&["via", "1"])
        .stdin(first.stdout.take().unwrap())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let last = program(&["receive", "2"])
        .stdin(second.stdout.take().unwrap())
        .output()
        .unwrap();
    for mut child in [second, first, source] {
        assert!(child.wait().unwrap().success());
    }
    assert!(last.status.success());
    let csv = String::from_utf8(last.stdout).unwrap();
    let fields = csv.lines().nth(1).unwrap().split(',').collect::<Vec<_>>();
    assert_eq!(fields[0], "2");
    let fraction = fields[2].parse::<f64>().unwrap();
    assert!((fraction - 0.0431351893537424).abs() < 1e-10);
    assert!(fields[5].parse::<f64>().unwrap() < 1e-9);
}

#[test]
fn accepts_nonstandard_beams_and_fails_closed_on_incomplete_or_labelled_input() {
    let run = |args: &[&str], text: &str| {
        let mut cmd = program(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        cmd.stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        cmd.wait_with_output().unwrap()
    };
    let arbitrary = run(&["pass"], "-0.375\n0\n0.125\n");
    assert!(arbitrary.status.success());
    let out = String::from_utf8(arbitrary.stdout).unwrap();
    assert_eq!(out.lines().count(), 3);
    assert!(out.lines().all(|s| s.parse::<f64>().unwrap().is_finite()));
    for text in ["0\ngap 2\n", "NaN\n", "1 2\n", "\n", "", "1e300\n"] {
        assert!(!run(&["pass"], text).status.success());
    }
    let short = run(&["receive", "1"], "0.25\n");
    assert!(!short.status.success() && short.stdout.is_empty());
    for args in [
        &["flash", "328"][..],
        &["via", "0"],
        &["ring", "1", "0"],
        &["receive", "1", "10", "NaN"],
    ] {
        assert!(!program(args).output().unwrap().status.success());
    }
}
