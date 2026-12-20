#![forbid(unsafe_code)]
use std::process::Command;

fn table(name: &str) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_ember"))
        .arg(name)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}
fn row<'a>(s: &'a str, case: &str, at: &str) -> Vec<&'a str> {
    let mut selected = s
        .lines()
        .map(|x| x.split(',').collect::<Vec<_>>())
        .filter(|f| f[0] == case && f[1] == at);
    let result = selected.next().unwrap();
    assert!(selected.next().is_none());
    result
}

#[test]
fn a_live_primary_and_a_killed_child_can_leave_the_same_survivor() {
    let s = table("closed");
    assert_eq!(s, table("closed_local"));
    let a = row(&s, "death", "8192");
    let b = row(&s, "shutter", "8192");
    assert_eq!(&a[6..8], ["1", "1"]);
    assert_eq!(&b[6..8], ["2", "2"]);
    assert_eq!(b[8], b[9]);
    assert_eq!(a[8], b[8]);
    assert!(a[17].parse::<f64>().unwrap() > 0.);
    assert_eq!(b[17].parse::<f64>().unwrap(), 0.);
    assert!(a[16].parse::<u64>().unwrap() > 4096 * 1024);
    let paused = row(&s, "pause", "8192");
    assert_eq!(&paused[6..8], ["1", "2"]);
    let app = row(&s, "app", "5632");
    assert_eq!(app[8], app[10]);
    assert_eq!(&app[6..8], ["0", "0"]);
    assert_eq!(&row(&s, "unborn", "8192")[6..8], ["0", "0"]);
}

#[test]
fn a_prior_interruption_can_spend_the_next_observation() {
    let s = table("replay");
    let a = row(&s, "fresh", "71024");
    let b = row(&s, "prior", "71024");
    assert_eq!(b[3], "0");
    assert!(b[5].parse::<usize>().unwrap() > 64000);
    assert_eq!(b[6].parse::<f64>().unwrap(), 0.);
    assert_eq!(&a[11..13], ["1", "1"]);
    assert_eq!(&b[11..13], ["1", "0"]);
    let c = table("late_local");
    let f = row(&c, "prior", "71024");
    assert!(f[3].parse::<usize>().unwrap() > 60_000);
    assert!(f[15].parse::<f64>().unwrap() > 1e-3);
    assert_eq!(&f[11..13], ["1", "0"]);
}

#[test]
fn a_missing_worker_frame_is_an_error_not_a_vote() {
    let out = Command::new(env!("CARGO_BIN_EXE_ember"))
        .args(["worker", "1", "16", "true"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
}
