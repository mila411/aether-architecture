#![forbid(unsafe_code)]
use aether_ebb::{Standby, Stroke};
use std::process::{Command, Output};
fn call(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_whorl"))
        .env_clear()
        .args(args)
        .output()
        .unwrap()
}
fn read(args: &[&str]) -> String {
    let r = call(args);
    assert!(r.status.success() && r.stderr.is_empty());
    String::from_utf8(r.stdout).unwrap()
}
#[test]
fn identical_anonymous_turns_can_visit_different_sites_in_different_orders() {
    for s in ["plus", "minus"] {
        assert_eq!(
            read(&["race", s, "short"]),
            if s == "plus" { "B\n" } else { "C\n" }
        );
        assert_eq!(
            read(&["race", s, "long"]),
            if s == "plus" { "B\nC\n" } else { "C\nB\n" }
        );
        assert_eq!(read(&["work", s, "short"]), "W\n");
        assert_eq!(read(&["work", s, "long"]), "W\nW\n");
    }
}
#[test]
fn one_external_tick_can_make_the_only_work_a_duplicate() {
    for s in ["plus", "minus"] {
        let mut log = Vec::new();
        for p in ["level", "reversed"] {
            let mut client = Standby::new(Some(1)).unwrap();
            let x = read(&["deliver", s, p, "0.125", "60"]);
            let decisions = x
                .lines()
                .map(|l| {
                    client.receive(match l {
                        "W" => Stroke::Work,
                        "T" => Stroke::Tick,
                        _ => panic!("unexpected receipt"),
                    })
                })
                .collect::<Vec<_>>();
            log.push(decisions);
        }
        assert_eq!(log, [["original", "wait"], ["copy", "duplicate"]]);
    }
}
#[test]
fn listener_gets_only_the_exit() {
    assert_eq!(read(&["listen", "plus", "reversed", "0.125"]), "sum\n");
    assert_eq!(
        read(&["listen", "minus", "reversed", "0.125"]),
        "difference\n"
    );
    assert_eq!(
        read(&["listen", "plus", "orbit", "0.03125"]),
        "difference\n"
    );
}
#[test]
fn invalid_data_does_not_count_as_a_silent_trial() {
    for cmd in [
        &["race", "other", "long"][..],
        &["work", "minus", "third"],
        &["scope", "other"],
        &["run", "curl", "0", "0", "-1", "0", "1"],
        &["listen", "plus", "level", "NaN"],
        &["listen", "plus", "orbit", "0.001"],
        &["deliver", "plus", "level", "0.125", "32.8776"],
        &["dark", "plus", "level", "0.125", "-1"],
    ] {
        let r = call(cmd);
        assert!(!r.status.success() && !r.stderr.is_empty() && r.stdout.is_empty());
    }
}
