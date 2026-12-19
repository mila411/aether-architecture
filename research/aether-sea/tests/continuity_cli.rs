//! Exercise the process boundary, not a call back into the solver.
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn sea() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_sea"));
    c.arg("continuity");
    c
}

fn ok(args: &[&str]) -> String {
    let r = sea().args(args).output().unwrap();
    assert!(
        r.status.success(),
        "{:?}",
        String::from_utf8_lossy(&r.stderr)
    );
    String::from_utf8(r.stdout).unwrap()
}

fn pipe(command: &str, data: &str) -> Output {
    let mut p = sea()
        .arg(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(data.as_bytes()).unwrap();
    p.wait_with_output().unwrap()
}

fn hear(data: &str) -> Output {
    pipe("listen", data)
}

fn readings(data: &str) -> Vec<String> {
    let result = hear(data);
    assert!(result.status.success());
    String::from_utf8(result.stdout)
        .unwrap()
        .lines()
        .nth(1)
        .unwrap()
        .split(',')
        .map(String::from)
        .collect()
}

#[test]
fn a_single_ancestor_and_two_bright_initial_conditions_can_give_identical_records() {
    for port in ["a", "b"] {
        let one = ok(&["record", "fork", port]);
        let two = ok(&["record", "pair", port]);
        assert_eq!(one, two);
        assert_ne!(
            ok(&["record", "fork", port, "8"]),
            ok(&["record", "pair", port, "8"])
        );
    }
}

#[test]
fn order_is_readable_only_under_the_stated_conditions() {
    let parent = ok(&["trace", "parent"]);
    let a = ok(&["trace", "a"]);
    let b = ok(&["trace", "b"]);
    for tape in [&parent, &a, &b] {
        assert_eq!(tape.lines().next(), Some("early,crest,late"));
        assert_eq!(tape.lines().count(), 2);
        assert!(tape.lines().all(|s| s.split(',').count() == 3));
    }
    assert_eq!(readings(&parent)[1], "forward");
    assert_eq!(readings(&a)[1], "forward");
    assert_eq!(readings(&b)[1], "reverse");
    for tape in [format!("{a}{b}"), format!("{b}{a}")] {
        assert_eq!(readings(&tape)[5], "forward");
    }
    assert_eq!(readings(&format!("{a}{a}"))[5], "unresolved");
    let delayed = ok(&["trace", "a", "forward", "12.025"]);
    assert_eq!(readings(&format!("{delayed}{b}"))[5], "reverse");
    let quiet = ok(&["trace", "a", "quiet"]) + &ok(&["trace", "b", "quiet"]);
    assert_eq!(readings(&quiet)[5], "unresolved");
}

#[test]
fn the_reader_accepts_no_identity_time_or_invalid_bands() {
    let header = "early,crest,late\n";
    let one = format!("{header}1,2,1\n");
    for input in [
        "".to_owned(),
        header.to_owned(),
        format!("{one}{one}{one}"),
        format!("{header}1,2,1,42\n"),
        format!("{header}1,NaN,1\n"),
        format!("{header}-1,2,1\n"),
        format!("{header}0,1,0\n"),
        format!("{header}1,2,inf\n"),
        format!("{one}1,2,3\n"),
        one.replace("late", "late,port"),
        "1".repeat(1025),
    ] {
        let out = hear(&input);
        assert!(!out.status.success() && out.stdout.is_empty());
    }
    for args in [
        vec!["trace", "a", "quiet", "9.5"],
        vec!["record", "fork", "a", "1"],
        vec!["trace", "a", "forward", "NaN"],
        vec!["trace", "parent", "reverse", "12"],
        vec!["listen", "-0.01"],
        vec!["listen", "NaN"],
        vec!["life", "extra"],
    ] {
        let out = sea().args(args).output().unwrap();
        assert!(!out.status.success() && out.stdout.is_empty());
    }
}

#[test]
fn the_report_is_generated_entirely_from_archived_records() {
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");
    let html = ok(&["report", docs]);
    assert_eq!(
        html.as_bytes(),
        include_bytes!("../../../docs/continuity/index.html")
    );
    assert!(html.contains("@continuity/lineage") && html.contains("@continuity/profiles"));
    assert!(html.contains("@continuity/inherit") && html.contains("pane-self"));
    assert!(!html.contains("@@RECORDS@@") && !html.contains("<script src="));
}

#[test]
fn a_spontaneous_self_report_uses_only_one_brightness_event() {
    // Never pipe the earlier record to a later reader.
    for (port, level, expected) in [
        ("parent", "2.7", "late"),
        ("a", "3.2", "early"),
        ("b", "3.2", "late"),
        ("a-late", "3.6", "unresolved"),
    ] {
        let tape = ok(&["emit", "102", port]);
        let mut lines = tape.lines();
        assert_eq!(lines.next(), Some("early,crest,late"));
        let row = lines.next().unwrap().split(',').collect::<Vec<_>>();
        assert_eq!(row.len(), 3);
        assert_eq!(row[1], level);
        assert!(lines.next().is_none());
        let result = pipe("recall", &tape);
        assert!(result.status.success());
        let report = String::from_utf8(result.stdout).unwrap();
        assert_eq!(
            report.lines().nth(1).unwrap().split(',').nth(1),
            Some(expected)
        );
    }
    let row = "early,crest,late\n1,3.2,1\n";
    assert_eq!(
        String::from_utf8(pipe("recall", row).stdout)
            .unwrap()
            .trim(),
        "signal,brighter_wing\n0,unresolved"
    );
    for bad in [
        String::new(),
        format!("{row}{row}"),
        row.replace("3.2", "3.21"),
        row.replace("late", "id"),
        row.replace("3.2", "NaN"),
    ] {
        let result = pipe("recall", &bad);
        assert!(!result.status.success() && result.stdout.is_empty());
    }
}
