#![forbid(unsafe_code)]
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Output, Stdio},
    sync::mpsc,
    time::Duration,
};

fn yoke() -> Command {
    Command::new(env!("CARGO_BIN_EXE_yoke"))
}

fn cli(args: &[&str], input: &[u8]) -> Output {
    let mut child = yoke()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn ok(args: &[&str], input: &[u8]) -> Vec<u8> {
    let r = cli(args, input);
    assert!(r.status.success() && r.stderr.is_empty(), "{args:?}");
    r.stdout
}

#[test]
fn standby_gets_two_letters_with_no_dates() {
    for key in ["empty", "full", "one-percent"] {
        assert_eq!(
            ok(&["wire", key, "right", "reply", "4", "128"], b""),
            b"W\nT\n"
        );
        assert_eq!(
            ok(&["wire", key, "right", "reply", "3", "128"], b""),
            b"T\nW\n"
        );
    }
    for key in ["loop", "reed-empty"] {
        assert_eq!(
            ok(&["wire", key, "right", "reply", "4", "128"], b""),
            b"T\n"
        );
    }
}

#[test]
fn only_local_measurements_reach_the_optical_reader() {
    let expose = |seed, mode| ok(&["expose", seed, mode, "128"], b"");
    let a = expose("plus", "blind");
    let b = expose("minus", "blind");
    assert_eq!(a, b);
    assert!(String::from_utf8(ok(&["read"], &a))
        .unwrap()
        .contains("unresolved"));
    assert_ne!(
        ok(&["read"], &expose("plus", "pilot")),
        ok(&["read"], &expose("minus", "pilot"))
    );
    assert_ne!(a, expose("plus", "unlit"));
}

#[test]
fn the_load_receives_only_width_and_velocity() {
    for key in ["AB", "BA", "single", "primed", "erase"] {
        let data = ok(&["line", key, "128"], b"");
        assert!(std::str::from_utf8(&data)
            .unwrap()
            .lines()
            .all(|row| row.split_ascii_whitespace().count() == 2));
        let first = ok(&["trip"], &data);
        let active = matches!(key, "AB" | "single" | "primed");
        assert_eq!(
            first,
            if active {
                b"W\n".as_slice()
            } else {
                b"".as_slice()
            }
        );
        assert_eq!(ok(&["catch"], &data).starts_with(b"paid"), active);
    }
}

#[test]
fn the_work_fires_before_end_of_input() {
    let mut p = yoke()
        .arg("trip")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut sink = p.stdin.take().unwrap();
    let mut stream = BufReader::new(p.stdout.take().unwrap());
    let (tx, rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut heard = String::new();
        stream.read_line(&mut heard).unwrap();
        tx.send(heard).unwrap();
    });
    sink.write_all(b"0.01 1\n").unwrap();
    let event = rx.recv_timeout(Duration::from_secs(3));
    drop(sink);
    let status = p.wait().unwrap();
    reader.join().unwrap();
    assert_eq!(event.unwrap(), "W\n");
    assert!(status.success());
}

#[test]
fn malformed_records_are_refused() {
    for (args, bytes) in [
        (&["read"][..], "unknown\n"),
        (&["trip"], "0.25 10\n"),
        (&["catch"], "0.01 NaN\n"),
        (&["wire", "full", "top", "reply", "0", "128"], ""),
        (&["lab", "loop", "129"], ""),
    ] {
        let r = cli(args, bytes.as_bytes());
        assert!(!r.status.success() && r.stdout.is_empty() && !r.stderr.is_empty());
    }
}
