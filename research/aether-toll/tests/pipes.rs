#![forbid(unsafe_code)]
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

fn run(args: &[&str], stdin: &[u8]) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_toll"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut tx = child.stdin.take().unwrap();
    let o = std::thread::scope(|scope| {
        let sender = scope.spawn(move || tx.write_all(stdin));
        let result = child.wait_with_output().unwrap();
        sender.join().unwrap().unwrap();
        result
    });
    (o.status.success(), String::from_utf8(o.stdout).unwrap())
}
#[test]
fn cold_start_record_contains_no_past_labels() {
    let tape = |name: &str, start: &str| {
        let (ok, x) = run(&["expose", name, "256", start], &[]);
        assert!(ok);
        assert!(x.lines().all(|l| l.split_whitespace().count() == 2));
        x
    };
    let a = tape("together", "4");
    assert_eq!(a, tape("opposed", "4"));
    assert_eq!(a, tape("fresh", "4"));
    assert_eq!(run(&["listen"], a.as_bytes()), (true, "T\n".into()));
    assert_eq!(
        run(&["listen"], tape("together", "2.375").as_bytes()),
        (true, "W\nT\n".into())
    );
}

#[test]
fn the_live_die_receives_only_light() {
    for (word, delay, msg) in [
        ("++", "8.25", "strike\nstrike\n"),
        ("++", "8.65625", "strike\n"),
        ("-+", "8.25", ""),
        ("-+", "8.65625", "strike\n"),
        ("--", "8.65625", ""),
    ] {
        let (ok, s) = run(&["launch", word, delay, "128"], &[]);
        assert!(ok);
        assert!(s.lines().all(|line| line.parse::<f64>().is_ok()));
        assert_eq!(run(&["strike", "128"], s.as_bytes()), (true, msg.into()));
    }
}

#[test]
fn the_die_flushes_without_end_of_input() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_toll"))
        .args(["strike", "64"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut tx = child.stdin.take().unwrap();
    let rx = child.stdout.take().unwrap();
    let (send, recv) = std::sync::mpsc::channel();
    let handle = std::thread::spawn(move || {
        let mut b = String::new();
        BufReader::new(rx).read_line(&mut b).unwrap();
        let _ = send.send(b);
    });
    tx.write_all("1\n".repeat(32).as_bytes()).unwrap();
    let output = recv.recv_timeout(std::time::Duration::from_secs(3));
    drop(tx);
    assert!(child.wait().unwrap().success());
    handle.join().unwrap();
    assert_eq!(output.unwrap(), "strike\n");
}

#[test]
fn no_event_on_eof_or_malformed_input() {
    for op in [&["strike", "256"][..], &["listen"][..]] {
        assert_eq!(run(op, b""), (true, String::new()));
        for x in [&b"0 0 0\n"[..], &b"NaN\n"[..], &b"\n"[..], &b"0 Inf\n"[..]] {
            assert_eq!(run(op, x), (false, String::new()));
        }
    }
    assert!(!run(&["launch", "+-", "8.001", "64"], b"").0);
}

#[test]
fn a_reply_larger_than_a_pipe_round_trips() {
    let (ok, wave) = run(&["launch", "++", "8.25", "2048"], b"");
    assert!(ok && wave.len() > 65536);
    let (ok, field) = run(&["field", "2048"], wave.as_bytes());
    assert!(ok && field.len() > 65536);
    assert_eq!(
        run(&["arrest"], field.as_bytes()),
        (true, "edge\nedge\n".into())
    );
}

#[test]
fn the_same_probe_can_produce_two_separate_motion_events() {
    for (prior, expected) in [("0", ""), ("4", "motion\n"), ("32", "motion\nmotion\n")] {
        let (ok, s) = run(&["touch", "++", "2048", prior, "0.625"], &[]);
        assert!(ok);
        let (read, text) = run(&["feel"], s.as_bytes());
        assert!(read);
        assert_eq!(text, expected);
    }
}
#[test]
fn a_reader_gets_one_final_lap_in_every_world() {
    for (w, k, phase, expect) in [
        ("++", "0", "0.625", false),
        ("++", "32", "0.375", false),
        ("++", "32", "0.625", true),
        ("-+", "32", "0.625", false),
    ] {
        let (ok, v) = run(&["touch", w, "512", k, phase], b"");
        assert!(ok);
        assert_eq!(v.lines().count(), 4 * 512);
        let (ok, answer) = run(&["feel"], v.as_bytes());
        assert!(ok);
        assert_eq!(!answer.is_empty(), expect);
    }
}

#[test]
fn the_four_channels_match_but_the_dies_disagree() {
    let pair = |v: &str, n: &str, mode: &str| {
        let (ok, s) = run(&["twin", v, n, mode], &[]);
        assert!(ok);
        s
    };
    let a = pair("toward", "128", "light");
    assert_eq!(a.lines().count(), 128 * 128);
    assert!(a.lines().all(|r| r.split_whitespace().count() == 4));
    assert!(a == pair("away", "128", "light"));
    assert!(pair("toward", "256", "light") != pair("away", "256", "light"));
    let both = pair("toward", "128", "blows");
    let one = pair("away", "128", "blows");
    assert_eq!((both.lines().count(), one.lines().count()), (2, 1));
    assert_eq!(both.lines().last(), one.lines().next());
    assert!(!run(&["twin", "sideways", "128", "light"], &[]).0);
}
