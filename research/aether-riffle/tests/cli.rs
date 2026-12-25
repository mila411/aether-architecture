#![forbid(unsafe_code)]
use std::process::{Command, Output};

fn run(args: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_riffle"))
        .args(args.split_whitespace())
        .output()
        .unwrap()
}

#[test]
fn a_bad_choice_cannot_issue_a_partial_payment() {
    for line in [
        "bind four 400000040000 1",
        "bind three 400000040000 0 8929 4294967295",
        "collisions flight 8080 0 2561 1",
        "glow three 400000040000 0 bad",
        "movie site 9",
        "hand old right 129",
        "stream invalid 0",
        "contact 4444 4",
    ] {
        let result = run(line);
        assert!(!result.status.success(), "{line}");
        assert!(result.stdout.is_empty(), "{line}");
        assert!(!result.stderr.is_empty(), "{line}");
    }
}

#[test]
fn valid_wires_only_report_their_own_observable() {
    for (line, expected) in [
        ("bind three 400000040000 0 8929", "W\n"),
        ("bind either 400000040000 0 1297 11", "W\nW\n"),
        ("bind three 400000040000 0 8383", ""),
        ("glow three 400000040000 0 496", "0 -1 1 0 -1 -2\n"),
        ("glow three 400000040000 0 8929", "0 -1 1 0 -1 -2\n"),
    ] {
        let result = run(line);
        assert!(result.status.success(), "{line}");
        assert!(result.stderr.is_empty(), "{line}");
        assert_eq!(result.stdout, expected.as_bytes());
    }
}
