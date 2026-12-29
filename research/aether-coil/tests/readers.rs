#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Stdio},
};
fn worker(args: &[&str], input: &[u8]) -> Vec<u8> {
    let mut p = Command::new(env!("CARGO_BIN_EXE_coil"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input).unwrap();
    let o = p.wait_with_output().unwrap();
    assert!(o.status.success());
    o.stdout
}
#[test]
fn a_complete_nonempty_escape_triggers_the_same_wake() {
    let x = worker(&["light", "pair", "40", "32"], &[]);
    assert!(!x.is_empty());
    assert_eq!(x, worker(&["light", "pair", "40", "32", "bare"], &[]));
    assert_eq!(x, worker(&["light", "pair", "11", "32"], &[]));
    assert_eq!(worker(&["wait"], &x), b"WAKE\n");
    let dark = worker(&["light", "loop", "40", "32"], &[]);
    assert!(dark.is_empty() && worker(&["wait"], &dark).is_empty());
}

#[test]
fn a_clockless_reader_needs_two_completed_opposite_pushes() {
    for (case, time, read) in [
        ("short", "19", 3.75),
        ("loop", "19", 4.),
        ("long", "19", 4.25),
    ] {
        let data = worker(&["strip", case, time, "32"], &[]);
        let s = String::from_utf8(worker(&["dial"], &data)).unwrap();
        assert!((s.trim().parse::<f64>().unwrap() - read).abs() < 0.5 / 32.);
    }
    let same = worker(&["strip", "pair", "24", "32"], &[]);
    assert_eq!(worker(&["dial"], &same), b"UNREADABLE\n");
    // EOF cannot complete a payment.
    assert!(worker(&["dial"], b"0.0 0.125 0.25\n\n0.0 -0.25 0.5\n").is_empty());
}
