#![forbid(unsafe_code)]
use aether_vestige::reader::{read, Reading};
use std::{
    io::Write,
    process::{Command, Stdio},
};

const BIN: &str = env!("CARGO_BIN_EXE_vestige");

#[test]
fn one_code_only() {
    for (value, expected) in [
        ("", ""),
        ("-36 1", ""),
        ("x", ""),
        ("19\n62", ""),
        ("-102", "abstain\n"),
        ("-62", "aligned\n"),
        ("88", "reversed\n"),
    ] {
        let mut child = Command::new(BIN)
            .arg("hear")
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(value.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.success(), !expected.is_empty());
        assert_eq!(out.stdout, expected.as_bytes());
    }
    assert_eq!(read(i32::MIN), Reading::Abstain);
}

#[test]
fn independent_readers_repeat_a_receipt() {
    let run = |arg: &str| {
        let out = Command::new(BIN).arg(arg).env_clear().output().unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    let separate = run("processes");
    assert_eq!(separate, run("inline"));
    assert_eq!(separate.lines().count(), 25);
    for net in ["ring", "advance"] {
        for sign in ["1", "-1"] {
            let prefix = format!("{net},{sign},{sign},");
            let events = separate
                .lines()
                .filter(|r| r.starts_with(&prefix) && r.contains(",aligned,1,"))
                .map(|r| r.split(',').nth(3).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(events, ["39", "44"]);
        }
    }
}
