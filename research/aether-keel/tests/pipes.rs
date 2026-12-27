#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn run(args: &[&str], input: &str) -> (bool, String) {
    let mut p = Command::new(env!("CARGO_BIN_EXE_keel"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = p.wait_with_output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}
#[test]
fn no_labels_in_optical_streams() {
    let tape = |kind, name, n| {
        let (ok, x) = run(&[kind, name, n], "");
        assert!(ok && !x.is_empty());
        assert!(x
            .split_whitespace()
            .all(|v| v.parse::<f64>().unwrap().is_finite()));
        x
    };
    assert_eq!(tape("twin", "toward", "128"), tape("twin", "away", "128"));
    assert_ne!(tape("twin", "toward", "256"), tape("twin", "away", "256"));
    assert_eq!(tape("wave", "toward", "16"), tape("wave", "away", "16"));
    assert_ne!(tape("wave", "toward", "128"), tape("wave", "away", "128"));
    let x = run(&["stroke", "free", "1.734375", "light"], "");
    assert!(x.0 && x.1.split_whitespace().count() == 3);
    assert_eq!(x, run(&["stroke", "free", "1.75", "light"], ""));
}

#[test]
fn one_more_lap_separates_the_optical_triples() {
    let short = run(&["orbit", "1.734375", "3", "light"], "");
    let long = run(&["orbit", "1.75", "3", "light"], "");
    assert!(short.0 && long.0);
    let a: Vec<_> = short.1.lines().collect();
    let b: Vec<_> = long.1.lines().collect();
    assert_eq!((a.len(), b.len()), (3, 3));
    assert_eq!(a[0], b[0]);
    assert_ne!(a[1], b[1]);
    for data in [a, b] {
        for l in &data {
            assert_eq!(l.split_whitespace().count(), 3);
            assert!(l.split_whitespace().all(|s| s.parse::<f64>().unwrap() > 0.));
        }
        for pair in data.windows(2) {
            assert_eq!(
                pair[0].split_whitespace().last(),
                pair[1].split_whitespace().next()
            );
        }
    }
    let fourth = run(&["orbit", "1.75", "4", "light"], "");
    assert!(!fourth.0);
    assert_eq!(fourth.1, long.1);
    assert!(!run(&["orbit", "1.75", "0"], "").0);
}

#[test]
fn the_client_sees_two_energies() {
    let mut all = String::new();
    for (name, e, tag, total) in [
        ("toward", "0.000244140625", "W", 1),
        ("aligned", "0.000244140625", "W", 0),
        ("away", "0.000244140625", "T", 1),
        ("away", "0.5", "T", 2),
    ] {
        let (ok, light) = run(&["probe", name, e], "");
        assert!(ok && light.split_whitespace().count() == 2);
        all.push_str(&light);
        let (_, read) = run(&["listen"], &light);
        assert_eq!(read.trim(), tag);
        let cmd = if read.trim() == "W" {
            "original\n"
        } else {
            "copy\n"
        };
        let (ok, line) = run(&["retry", name, e], cmd);
        assert!(ok && line.contains(&format!("total={total} ")));
    }
    assert_eq!(run(&["listen"], &all), (true, "W\nW\nT\nT\n".into()));
}
#[test]
fn no_stroke_from_eof_or_bad_inputs() {
    for args in [&["listen"][..], &["retry", "away", "0.000244140625"][..]] {
        assert_eq!(run(args, ""), (true, String::new()));
        for bad in [
            "\n", "NaN 0\n", "1 inf\n", "1 2 3\n", "0 1\n", "1 -2\n", "work\n",
        ] {
            assert_eq!(run(args, bad), (false, String::new()));
        }
    }
    assert!(!run(&["stroke", "ghost", "-1"], "").0);
    assert!(!run(&["probe", "bad", "1"], "").0);
}

#[test]
fn one_live_machine_supplies_the_evidence_and_accepts_the_copy() {
    use std::io::{BufRead, BufReader, Read};
    let mut child = Command::new(env!("CARGO_BIN_EXE_keel"))
        .args(["exchange", "away", "0.5"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut tx = child.stdin.take().unwrap();
    let mut rx = BufReader::new(child.stdout.take().unwrap());
    let (sender, receiver) = std::sync::mpsc::channel();
    let thread = std::thread::spawn(move || {
        let mut line = String::new();
        rx.read_line(&mut line).unwrap();
        sender.send(line).unwrap();
        let mut rest = String::new();
        rx.read_to_string(&mut rest).unwrap();
        rest
    });
    let lamp = receiver
        .recv_timeout(std::time::Duration::from_secs(3))
        .unwrap();
    assert_eq!(run(&["listen"], &lamp), (true, "T\n".into()));
    tx.write_all(b"copy\n").unwrap();
    drop(tx);
    assert!(child.wait().unwrap().success());
    let report = thread.join().unwrap();
    assert!(report.contains("prior=0 probe=1 copy=1 tail=0 total=2"));
}

#[test]
fn the_order_leaves_on_light_without_a_timestamp() {
    let pair = |s, d| {
        let (ok, line) = run(&["relay", "away", s, d, "light"], "");
        assert!(ok);
        let two = line
            .split_whitespace()
            .map(|v| v.parse::<f64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(two.len(), 2);
        [two[0], two[1]]
    };
    let [l, r] = pair("0.5", "0");
    assert!(l > r);
    assert_eq!([r, l], pair("1.5", "0"));
    assert_eq!([r, l], pair("0.5", "0.00048828125"));
    assert_eq!(
        run(&["relay", "away", "1", "0", "light"], ""),
        (false, String::new())
    );
    let (ok, x) = run(
        &[
            "relay",
            "away",
            "0.5",
            "0",
            "1",
            "0.020833333333333332",
            "light",
        ],
        "",
    );
    assert!(ok);
    let (l, r) = x.trim().split_once(' ').unwrap();
    assert_eq!(l, r);
}
