//! The second process has no access to the first clock or the writer.
mod support;
use std::process::Command;

fn sea(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_sea"));
    command.arg("recall").args(args);
    command
}
fn run(args: &[&str]) -> Vec<u8> {
    let result = sea(args).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    result.stdout
}
fn read(amounts: &[u8], args: &[&str]) -> String {
    let result = support::pipe(&mut sea(args), amounts);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn eight_payments_are_the_only_evidence() {
    let x = run(&["past", "+-", "-+"]);
    let same = run(&["past", "+-", "-+", "shift"]);
    assert_eq!(x, same);
    let text = std::str::from_utf8(&x).unwrap();
    assert_eq!(text.lines().count(), 2);
    assert_eq!(text.lines().next(), Some("b1,b2,b3,b4,b5,b6,b7,b8"));
    assert_eq!(text.lines().nth(1).unwrap().split(',').count(), 8);
    assert!(read(&x, &["read"]).ends_with("+-,-+,1,unique\n"));
    assert!(read(&x, &["read", "6"]).ends_with("?,?,34,tie\n"));
    let faster = run(&["past", "+-", "-+", "clock"]);
    assert!(read(&faster, &["read"]).ends_with("?,?,0,outside\n"));
    assert!(read(&faster, &["read", "8", "near"]).ends_with("-0,+-,1,unique\n"));
    let empty = run(&["measure", "opposite"]);
    assert_eq!(empty, b"b1,b2,b3,b4,b5,b6,b7,b8\n");
    assert!(read(&empty, &["read"]).ends_with("?,?,0,missing\n"));
}

#[test]
fn invented_fields_and_partial_records_are_rejected() {
    for row in [
        "1",
        "0,0,0,0,0,0,0",
        "0,0,0,0,0,0,0,0,0",
        "0,0,0,0,0,0,0,NaN",
        "0,0,0,0,0,0,0,-0.1",
        "0,0,0,0,0.04,0.04,0,0",
        "0,0,0,0,0,0,0,0\n0,0,0,0,0,0,0,0",
    ] {
        let text = format!("b1,b2,b3,b4,b5,b6,b7,b8\n{row}\n");
        assert!(!support::pipe(&mut sea(&["read"]), text.as_bytes())
            .status
            .success());
    }
    assert!(!sea(&["past", "copied", "cue"]).status().unwrap().success());
}

#[test]
fn the_archive_rebuilds_without_a_hidden_clock() {
    let docs = "../../docs/recall";
    assert_eq!(
        run(&["calibrate", "../../docs/recall/histories.csv"]),
        include_bytes!("../../../docs/recall/library.csv")
    );
    assert_eq!(
        run(&["scores", docs]),
        include_bytes!("../../../docs/recall/scores.csv")
    );
    assert_eq!(
        run(&["report", "../../docs"]),
        include_bytes!("../../../docs/recall/index.html").as_slice()
    );
}

#[test]
fn the_live_dark_and_prompted_sources_match_the_archive() {
    let actual = run(&["source"]);
    let fresh = std::str::from_utf8(&actual).unwrap();
    let archived = include_str!("../../../docs/recall/source.csv");
    assert_eq!(fresh.lines().count(), archived.lines().count());
    for (x, y) in fresh.lines().zip(archived.lines()).skip(1) {
        let a = x.split(',').collect::<Vec<_>>();
        let b = y.split(',').collect::<Vec<_>>();
        assert_eq!(&a[..23], &b[..23]);
        assert_eq!(a.len(), b.len());
        for (v, w) in a[23..].iter().zip(&b[23..]) {
            assert!((v.parse::<f64>().unwrap() - w.parse::<f64>().unwrap()).abs() < 1e-10);
        }
    }
}
