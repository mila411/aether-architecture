#![forbid(unsafe_code)]
use std::process::Command;
fn read(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_cradle"))
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}
#[test]
fn two_disappearances_and_the_coarse_exception() {
    let s = read(&["edge", "159"]);
    assert!(s.contains("tick 727") && s.contains("+0.442137431") && s.contains("+0.438472804"));
    assert!(s.contains("peak +0.997237352  first tick   none"));
    assert!(read(&["edge", "402"]).contains("tick 3102"));
    assert!(!read(&["edge", "159", "16", "probe"]).contains("At the first blank mark"));
}
#[test]
fn a_large_error_is_not_promoted_to_a_claim() {
    let s = read(&["gauge", "0", "32", "0.01"]);
    assert!(s.contains("1469/4096") && s.contains("1463/4096"));
    let exact = read(&["gauge", "0", "32", "0"]);
    assert_eq!(2, exact.matches("4096/4096").count());
}
#[test]
fn malformed_trials_fail() {
    for args in [
        &["edge", "1", "17", "hand"][..],
        &["edge", "bad"],
        &["gauge", "1", "512", "NaN"],
        &["bridge", "like", "0", "-1"],
        &["run", "blank", "0", "10"],
    ] {
        assert!(!Command::new(env!("CARGO_BIN_EXE_cradle"))
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    }
}
