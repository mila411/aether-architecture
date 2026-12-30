#![forbid(unsafe_code)]
//! A missing return has no crossing work. The printed value must
//! not be interpreted as a measurement of zero.
use std::process::Command;
fn output(args: &[&str]) -> String {
    let r = Command::new(env!("CARGO_BIN_EXE_temper"))
        .args(args)
        .output()
        .unwrap();
    assert!(r.status.success());
    String::from_utf8(r.stdout).unwrap()
}
#[test]
fn a_return_reports_both_arrival_and_departure() {
    let s = output(&["case", "unwind", "2"]);
    assert!(s.contains("back 3192   opposite -   A port departure for return 2680"));
    assert!(s.contains("to hand return no crossing"));
    assert!(s.contains("return only with A flow in this window"));
    assert!(!s.contains("Some("));
}
#[test]
fn predicted_and_measured_bands_are_separate() {
    let s = output(&["balance", "-1", "1", "0", "2", "128", "near"]);
    assert!(s.contains("limiting hands [-0.6666667, +1.3333333, +0.6666667]"));
    assert!(s.contains("settled by the budget   true"));
    let s = output(&["balance", "-1", "1", "0", "2", "128", "sealed"]);
    assert!(s.contains("no limiting prediction"));
    assert!(!s.contains("settled by the budget"));
}
#[test]
fn reject_a_run_that_ends_before_the_copy() {
    let s = Command::new(env!("CARGO_BIN_EXE_temper"))
        .args(["case", "unwind", "2", "19"])
        .output()
        .unwrap();
    assert!(!s.status.success());
    assert!(s.stdout.is_empty());
}
