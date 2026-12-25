use std::io::Write;
use std::process::{Command, Stdio};
fn run(args: &[&str], input: &str) -> std::process::Output {
    let mut p = Command::new(env!("CARGO_BIN_EXE_weft"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    p.wait_with_output().unwrap()
}
fn ok(args: &[&str], input: &str) -> String {
    let r = run(args, input);
    assert!(r.status.success());
    assert!(r.stderr.is_empty());
    String::from_utf8(r.stdout).unwrap()
}
#[test]
fn a_detector_receives_only_a_signed_stream() {
    assert_eq!(
        ok(&["judge", "4", "point"], "0\n4\n"),
        "tie 64 64 256\nfresh-only 0 64 4096\n"
    );
    let r = ok(&["shine", "aaab", "point", "4"], "");
    assert!(ok(&["judge", "4", "point"], &r).ends_with("leans-closed 131072 12288 1048576\n"));
    assert_eq!(ok(&["work", "aaabbab", "1111101", "48"], ""), "W\n");
    assert_eq!(ok(&["work", "abababa", "1111111", "48"], ""), "W\nW\n");
    assert_eq!(ok(&["receipt"], "2 -2 -2 2 -2 3 -2\n"), "1 5\n");
    assert!(ok(&["contact", "clasp", "ahqqh", "6"], "").ends_with("stopped\n"));
}
#[test]
fn bad_commands_leave_no_batch_output() {
    for a in [
        vec!["work", "aaabbab", "111110x", "10"],
        vec!["work", "aaabbab", "1111101", "9000"],
        vec!["contact", "clasp", "hh", "5"],
        vec!["flight", "free", "aaax", "2"],
        vec!["string", "abba", "5"],
        vec!["twins", "NaN", "0"],
        vec!["judge", "9", "field"],
        vec!["peer", "65535.1.0.0"],
        vec!["peer", "1.0.0.0"],
    ] {
        let r = run(&a, "");
        assert!(!r.status.success(), "{a:?}");
        assert!(r.stdout.is_empty());
    }
}

#[test]
fn the_same_two_levels_carry_different_evidence_if_a_dark_interval_is_known() {
    let x = ok(&["rises"], "2\n0\n2\n");
    assert_eq!(x, "2\n2\n");
    assert_eq!(ok(&["gaps", "levels"], &x), "possible\npossible\n");
    assert_eq!(ok(&["gaps", "rises"], &x), "possible\nruled-out\n");
    assert_eq!(ok(&["rises"], "2\n2\n2\n"), "2\n");
    assert!(ok(&["rises"], "0\n0\n").is_empty());
    assert!(ok(&["gaps", "rises"], "").is_empty());
    assert!(!run(&["gaps", "rises"], "0\n").status.success());
}
