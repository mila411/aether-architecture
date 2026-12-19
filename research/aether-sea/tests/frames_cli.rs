//! End-to-end tests of the simulated instrument and the offline replay.
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

const SEA: &str = env!("CARGO_BIN_EXE_sea");
fn run(args: &[&str]) -> Output {
    Command::new(SEA).args(args).output().unwrap()
}
fn reread(input: &[u8]) -> Output {
    let mut reader = Command::new(SEA)
        .args(["paradox", "periods"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    reader.stdin.take().unwrap().write_all(input).unwrap();
    reader.wait_with_output().unwrap()
}

#[test]
fn two_separate_processes_share_only_an_unnamed_pair_of_traces() {
    let record = run(&["frames", "trace", "0.4"]);
    assert!(record.status.success());
    assert!(record.stdout.starts_with(b"ear,hand_x,hand_y,tilt,light\n"));
    let reading = reread(&record.stdout);
    assert!(reading.status.success());
    let a = String::from_utf8(reading.stdout).unwrap();
    let d: f64 = a
        .lines()
        .nth(1)
        .unwrap()
        .rsplit(',')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!((d - 0.2).abs() < 0.001);
    let archive = reread(include_bytes!("../../../docs/frames/trace.csv"));
    assert!(archive.status.success());
    assert_eq!(
        archive.stdout,
        include_bytes!("../../../docs/frames/periods.csv")
    );
    assert!(!reread(b"ear,hand_x,hand_y,tilt,light\nA,1,0,0,0\n")
        .status
        .success());
}

#[test]
fn the_observatory_can_be_rebuilt_without_running_a_simulation() {
    let result = run(&["frames", "report", "../../docs"]);
    assert!(result.status.success());
    let page = String::from_utf8(result.stdout).unwrap();
    assert!(!page.contains("@@RECORDS@@"));
    assert!(page.contains("@frames/grains\n") && page.contains("@paradox/pulse\n"));
    assert!(page == include_str!("../../../docs/frames/index.html"));
    assert!(!page.contains("<script src") && !page.contains("fetch("));
}

#[test]
fn the_static_figure_can_be_replayed_from_the_same_local_choices() {
    let result = run(&["frames", "figure", "../../docs"]);
    assert!(result.status.success());
    let svg = String::from_utf8(result.stdout).unwrap();
    assert!(svg == include_str!("../../../docs/frames/waiting.svg"));
    assert_eq!(svg.matches("href=\"#arrow\"").count(), 3 * 32);
    assert!(svg.contains("25366 contacts") && !svg.contains("<script"));
}

#[test]
fn malformed_arguments_and_missing_tables_are_not_empty_experiments() {
    for args in [
        &["frames", "trace", "NaN"][..],
        &["frames", "trace", "-0.8"],
        &["frames", "order", "1"],
        &["frames", "report", "absent"],
        &["frames", "figure", "absent"],
        &["frames", "absent"],
    ] {
        let bad = run(args);
        assert!(!bad.status.success());
        assert!(bad.stdout.is_empty());
        assert!(String::from_utf8_lossy(&bad.stderr).starts_with("sea:"));
    }
}
