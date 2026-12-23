#![forbid(unsafe_code)]
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

const BIN: &str = env!("CARGO_BIN_EXE_ebb");

#[test]
fn the_port_has_no_end_message() {
    for (arg, expected) in [("0", "T\nT\nT\nT\n"), ("0.25", "T\nT\nT\nT\nW\n")] {
        let result = Command::new(BIN).args(["fork", arg]).output().unwrap();
        assert!(result.status.success());
        assert_eq!(result.stdout, expected.as_bytes());
        assert!(result.stderr.is_empty());
    }
    let result = Command::new(BIN)
        .args(["listen", "6", "0", "0"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(result.stdout.is_empty());
    for args in [
        &["fork", "3"][..],
        &["listen", "1", "NaN"],
        &["standby", "0"],
    ] {
        let result = Command::new(BIN).args(args).output().unwrap();
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
    }
}
#[test]
fn one_line_is_enough_and_no_more_than_one_is_owed() {
    let mut p = Command::new(BIN)
        .args(["standby", "2"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(p.stdout.take().unwrap());
    for (msg, expected) in [("T", "wait"), ("T", "copy"), ("W", "duplicate")] {
        writeln!(p.stdin.as_mut().unwrap(), "{msg}").unwrap();
        let mut reply = String::new();
        out.read_line(&mut reply).unwrap();
        assert_eq!(reply, format!("{expected}\n"));
    }
    assert!(p.wait().unwrap().success());
    assert_eq!(out.read_line(&mut String::new()).unwrap(), 0);
}
