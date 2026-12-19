//! End-to-end tests. The readers only get the bytes printed by the simulator.
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};
const SEA: &str = env!("CARGO_BIN_EXE_sea");
fn read(args: &[&str], data: &[u8]) -> Output {
    let mut c = Command::new(SEA)
        .arg("paradox")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(data).unwrap();
    c.wait_with_output().unwrap()
}
#[test]
fn archived_traces_can_be_reread_in_a_fresh_process() {
    let x = read(
        &["listen", "1e-9"],
        include_bytes!("../../../docs/paradox/dials.csv"),
    );
    assert!(x.status.success());
    assert_eq!(
        x.stdout,
        include_bytes!("../../../docs/paradox/internal.csv")
    );
    let x = read(
        &["periods"],
        include_bytes!("../../../docs/paradox/ring.csv"),
    );
    assert!(x.status.success());
    assert_eq!(
        x.stdout,
        include_bytes!("../../../docs/paradox/periods.csv")
    );
    let x = read(
        &[
            "compare",
            "../../docs/paradox/dials.csv",
            "../../docs/paradox/fixed.csv",
            "1e-9",
        ],
        b"",
    );
    assert!(x.status.success());
    assert!(String::from_utf8(x.stdout).unwrap().contains(",88,44,"));
}
#[test]
fn incomplete_or_labelled_data_cannot_impersonate_an_observation() {
    let header = "ear,hand_x,hand_y,tilt,light";
    for row in [
        "A,1,0,0,0,17",
        "B,1,0,NaN,0",
        "A,1,0,0,0",
        "B,1,0,0,0.1",
        "X,1,0,0,0",
    ] {
        let data = format!("{header}\n{row}\n");
        let x = read(&["listen"], data.as_bytes());
        assert!(!x.status.success() && x.stdout.is_empty());
    }
    assert!(!read(&["voyage", "unknown"], b"").status.success());
    assert!(!read(&["ring", "NaN"], b"").status.success());
}

#[test]
fn drift_is_resumable_and_never_replaces_the_input() {
    let root = std::env::temp_dir().join(format!(
        "sea-paradox-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let run = |args: &[&str]| {
        Command::new(SEA)
            .current_dir(&root)
            .arg("paradox")
            .args(args)
            .output()
            .unwrap()
    };
    let ok = |args: &[&str]| {
        let response = run(args);
        assert!(
            response.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&response.stderr)
        );
        String::from_utf8(response.stdout).unwrap()
    };
    let first = ok(&["launch", "initial", "-0.25", "6"]);
    assert_eq!(first, ok(&["inspect", "initial"]));
    let load = |path: &str| std::fs::read(root.join(path)).unwrap();
    let original = load("initial");
    assert_eq!(original.len(), 192 * 32 * 32);
    assert!(!run(&["launch", "initial"]).status.success());
    assert!(!run(&["drift", "initial", "initial", "1"]).status.success());
    assert_eq!(original, load("initial"));
    let tape = ok(&["drift", "initial", "direct", "4"]);
    assert_eq!(tape.lines().next(), Some("ear,hand_x,hand_y,tilt,light"));
    assert_eq!(tape.lines().count(), 11);
    ok(&["drift", "initial", "half", "2"]);
    ok(&["drift", "half", "resumed", "2"]);
    assert_ne!(original, load("direct"));
    assert_eq!(load("direct"), load("resumed"));
    std::fs::write(root.join("truncated"), &original[..original.len() - 1]).unwrap();
    assert!(!run(&["inspect", "truncated"]).status.success());
    std::fs::remove_dir_all(root).unwrap();
}
