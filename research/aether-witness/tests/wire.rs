#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};
const APP: &str = env!("CARGO_BIN_EXE_witness");
fn words(past: &str, until: &str, mode: &str) -> String {
    let r = Command::new(APP)
        .args(["wire", past, until, "64", mode])
        .output()
        .unwrap();
    assert!(r.status.success());
    assert!(r.stderr.is_empty());
    String::from_utf8(r.stdout).unwrap()
}
fn read(bytes: &[u8]) -> Output {
    let mut c = Command::new(APP)
        .arg("read")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(bytes).unwrap();
    c.wait_with_output().unwrap()
}

#[test]
fn a_fresh_reader_knows_no_clock_or_silence() {
    for (word, expected) in [
        ("", ""),
        ("ROOF\n", ""),
        ("LIP\n", "PRESS\n"),
        ("LIP\nLIP\n", "PRESS\nPRESS\n"),
    ] {
        let r = read(word.as_bytes());
        assert!(r.status.success());
        assert_eq!(r.stdout, expected.as_bytes())
    }
    for bad in [
        b"LI".as_slice(),
        b"LIP",
        b"ROOF",
        b"ROOF ",
        b"press\n",
        b"\xff\n",
        b"1458\n",
    ] {
        let r = read(bad);
        assert!(!r.status.success() && r.stdout.is_empty())
    }
}

#[test]
fn the_pipe_cannot_label_an_operation() {
    assert_eq!(words("once", "28", "solo"), "");
    assert_eq!(words("once", "29", "solo"), "LIP\n");
    assert_eq!(words("late", "48", "solo"), "ROOF\n");
    assert_eq!(words("once", "48", "off"), "");
    assert_eq!(words("once", "48", "narrow"), "");
    assert_eq!(words("bare", "48", "narrow"), "");
    let false_alarm = words("bare", "48", "return");
    assert_eq!(false_alarm, "ROOF\nLIP\nROOF\nROOF\nROOF\n");
    assert_eq!(read(false_alarm.as_bytes()).stdout, b"PRESS\n");
    assert_eq!(words("bare", "48", "rub"), "ROOF\n");
}

#[test]
fn more_readers_can_create_a_false_agreement() {
    for (mode, expected) in [
        ("solo", ""),
        ("twin", "PRESS\nPRESS\n"),
        ("halves", ""),
        ("rub", ""),
    ] {
        let mut w = Command::new(APP)
            .args(["wire", "bare", "48", "64", mode])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let result = Command::new(APP)
            .arg("read")
            .stdin(w.stdout.take().unwrap())
            .output()
            .unwrap();
        assert!(w.wait().unwrap().success() && result.status.success());
        assert_eq!(result.stdout, expected.as_bytes())
    }
}

#[test]
fn contact_order_can_disappear_from_the_positive_stream() {
    for (i, past) in ["live", "once", "late", "bare"].into_iter().enumerate() {
        let free = words(past, "48", "return");
        let braked = words(past, "48", "rub");
        let (first, expected) = if i < 2 {
            ("LIP\n", "PRESS\n")
        } else {
            ("ROOF\n", "")
        };
        assert!(free.starts_with(first));
        assert_eq!(braked, first);
        let a = read(free.as_bytes());
        let b = read(braked.as_bytes());
        assert!(a.status.success() && b.status.success());
        assert_eq!(a.stdout, b"PRESS\n");
        assert_eq!(b.stdout, expected.as_bytes());
    }
}

#[test]
fn reject_unusable_settings() {
    for v in [
        ["wire", "once", "0", "64", "slide"],
        ["wire", "once", "48", "11", "slide"],
        ["wire", "other", "48", "64", "solo"],
        ["bench", "bare", "10", "64", "NaN"],
        ["wire", "once", "48", "64", "bad"],
    ] {
        let r = Command::new(APP).args(v).output().unwrap();
        assert!(!r.status.success() && r.stdout.is_empty())
    }
}
