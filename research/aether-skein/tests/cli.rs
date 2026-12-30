#![forbid(unsafe_code)]
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_skein"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn refuse_invalid_settings_before_a_long_run() {
    for args in [
        "trace lag -2 1",
        "trace absent 0 0",
        "press 1024",
        "press 2 899",
        "sight 2 NaN",
        "sight 2 0.1 4",
        "hold 0 2 boiling",
        "unknown",
    ] {
        let output = run(&args.split_whitespace().collect::<Vec<_>>());
        assert!(!output.status.success(), "{args}");
        assert!(output.stdout.is_empty());
    }
}
#[test]
fn trace_has_a_charged_origin_and_a_complete_last_row() {
    let out = run(&["trace", "lag", "-1", "1"]);
    assert!(out.status.success());
    let csv = String::from_utf8(out.stdout).unwrap();
    assert_eq!(csv.lines().count(), 514);
    let rows: Vec<_> = csv
        .lines()
        .skip(1)
        .map(|line| {
            line.split(',')
                .map(|x| x.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(&rows[0][..10], &[0., 0., -4., -5., 0., 0., 4., 5., 4., 20.]);
    for (i, r) in rows.iter().enumerate() {
        assert_eq!(r.len(), 14);
        assert_eq!(r[0], (i * 16) as f64);
        assert!((r[9..13].iter().sum::<f64>() - 20.).abs() < 1e-8);
    }
}
#[test]
fn runs_are_bounded_and_explain_their_controls() {
    for (args, needle) in [
        ("fall", "ideal"),
        ("heat", "Flat"),
        ("hold 0", "indefinitely"),
        ("sight", "step 257"),
        ("press", "prior reads"),
    ] {
        let out = run(&args.split_whitespace().collect::<Vec<_>>());
        assert!(out.status.success(), "{args}");
        assert!(String::from_utf8(out.stdout).unwrap().contains(needle));
    }
}
