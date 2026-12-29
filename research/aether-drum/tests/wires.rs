#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Stdio},
};
fn run(args: &[&str], input: &str, ok: bool) -> String {
    let mut p = Command::new(env!("CARGO_BIN_EXE_drum"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = p.wait_with_output().unwrap();
    assert_eq!(out.status.success(), ok);
    String::from_utf8(out.stdout).unwrap()
}
#[test]
fn channels_carry_two_numbers_only() {
    let r = run(&["marks", "1", "0"], "", true);
    assert_eq!(r.split_whitespace().count(), 2);
    assert_eq!(run(&["infer"], &r, true), "gap=1.000000 shift=0.000000\n");
    let reply = run(&["order", "-2"], "", true);
    assert_eq!(run(&["read"], &reply, true), "R\n");
    assert_eq!(run(&["listen"], &reply, true), "W\n");
    for bad in ["-1 1", "1", "1 NaN", "0 0 1"] {
        assert!(run(&["read"], bad, false).is_empty());
    }
    assert!(run(&["infer"], "2 1", false).is_empty());
    assert!(run(&["listen"], "", true).is_empty());
    assert!(run(&["marks", "-10", "0"], "", false).is_empty());
}
#[test]
fn there_is_no_default_decision() {
    let empty = run(&["exchange", "2"], "", true);
    assert_eq!(empty.split_whitespace().count(), 2);
    assert_eq!(run(&["listen"], &empty, true), "T\n");
    assert_eq!(run(&["exchange", "2"], "x\n", false), empty);
    assert!(run(&["exchange", "0"], "copy", false).is_empty());
}
