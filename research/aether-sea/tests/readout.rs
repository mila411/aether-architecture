use std::io::Write;
use std::process::{Command, Output, Stdio};
const SEA: &str = env!("CARGO_BIN_EXE_sea");
const OPTICAL: &str = include_str!("../../../docs/phase3/newborn.csv");
const AXIAL: &str = include_str!("../../../docs/phase3/hands.csv");

fn align(trace: &str) -> Output {
    let mut child = Command::new(SEA)
        .arg("align")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(trace.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn local_archives_reproduce_the_measured_offsets_without_lab_columns() {
    for (trace, offset) in [
        (include_str!("../../../docs/phase3/dials.csv"), -0.20791),
        (
            include_str!("../../../docs/phase3/independent.csv"),
            -0.20932,
        ),
        (OPTICAL, -0.13361),
        (AXIAL, -0.13077),
    ] {
        let output = align(trace);
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        let found: f64 = text
            .split("add to B ")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!((found - offset).abs() < 1e-5);
    }
    assert_eq!(AXIAL.lines().next().unwrap(), "ear,hand_x,hand_y,tilt");
    assert_eq!(AXIAL.lines().count(), OPTICAL.lines().count());
    for (a, b) in AXIAL.lines().skip(1).zip(OPTICAL.lines().skip(1)) {
        assert_eq!(a.rsplit_once(',').unwrap().0, b.rsplit_once(',').unwrap().0);
    }
}

#[test]
fn the_reader_needs_no_shared_sample_numbers_or_pace() {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for line in AXIAL.lines().skip(1) {
        if line.starts_with('A') {
            a.push(line);
        } else {
            b.push(line);
        }
    }
    assert_ne!(a.len(), b.len());
    let mut rows = vec![AXIAL.lines().next().unwrap()];
    rows.extend(b);
    rows.extend(a);
    let read = align(&rows.join("\n"));
    assert!(read.status.success());
    assert_eq!(read.stdout, align(AXIAL).stdout);
}

#[test]
fn no_exchange_is_fabricated_from_an_empty_or_malformed_trace() {
    for text in [
        "ear,hand_x,hand_y,light\nA,1,0,0.03\n",
        "ear,hand_x,hand_y,light,lab_time\nA,1,0,0.03,1\n",
        "ear,hand_x,hand_y,light\nA,NaN,0,0.03\n",
        "ear,hand_x,hand_y,light\nA,1,0,0.03,0.2\n",
        "ear,hand_x,hand_y,tilt\nB,0,0,0.03\n",
    ] {
        let output = align(text);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn restart_in_a_different_process_never_overwrites_the_previous_state() {
    use std::fs;
    let d = std::env::temp_dir().join(format!(
        "aether-sea-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&d).unwrap();
    let call = |args: &[&str]| {
        Command::new(SEA)
            .args(args)
            .current_dir(&d)
            .output()
            .unwrap()
    };
    assert!(call(&["make", "start", "21"]).status.success());
    let a = fs::read(d.join("start")).unwrap();
    assert_eq!(a.len(), 21 * 21 * aether_sea::BYTES);
    assert!(!call(&["make", "start", "22"]).status.success());
    assert!(call(&["coast", "start", "end", "2", "2"]).status.success());
    let inspect = call(&["inspect", "end"]);
    assert!(inspect.status.success());
    assert!(String::from_utf8(inspect.stdout)
        .unwrap()
        .contains("holes=1"));
    assert_eq!(a, fs::read(d.join("start")).unwrap());
    assert_ne!(a, fs::read(d.join("end")).unwrap());
    for file in ["start", "end"] {
        fs::remove_file(d.join(file)).unwrap();
    }
    fs::remove_dir(d).unwrap();
}

#[cfg(unix)]
#[test]
fn a_saved_relaxing_tank_can_change_workers_without_a_trace() {
    use std::fs;
    let d = std::env::temp_dir().join(format!(
        "aether-shear-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&d).unwrap();
    let call = |args: &[&str]| {
        Command::new(SEA)
            .arg("dilemma")
            .args(args)
            .current_dir(&d)
            .output()
            .unwrap()
    };
    assert!(!call(&["trial", "0.25", "4", "0"]).status.success());
    assert!(!call(&["launch", "bad", "NaN"]).status.success());
    assert!(!d.join("bad").exists());
    assert!(call(&["launch", "start"]).status.success());
    let a = fs::read(d.join("start")).unwrap();
    assert_eq!(a.len(), 72 * 72 * 160);
    assert!(!call(&["sail", "start", "bad", "0.12", "unknown"])
        .status
        .success());
    let fresh = call(&["inspect", "start", "joint"]);
    assert!(fresh.status.success());
    assert!(String::from_utf8(fresh.stdout)
        .unwrap()
        .contains("joint,core,196,2.0000000000e0,2.0000000000e0,2.0000000000e0"));
    let first = call(&["sail", "start", "middle", "0.12", "joint"]);
    assert!(first.status.success());
    let hands = String::from_utf8(first.stdout).unwrap();
    assert_eq!(hands.lines().next().unwrap(), "ear,hand_x,hand_y,tilt");
    assert!(hands.lines().any(|r| r.starts_with("B,")));
    let median = |mode| {
        let probe = call(&["inspect", "middle", mode]);
        assert!(probe.status.success());
        String::from_utf8(probe.stdout)
            .unwrap()
            .lines()
            .find(|r| r.contains(",core,"))
            .unwrap()
            .split(',')
            .nth(4)
            .unwrap()
            .parse::<f64>()
            .unwrap()
    };
    assert!(median("joint") < 0.1 && median("split") > 1.);
    assert!(call(&["sail", "middle", "end", "0.12", "joint", "812"])
        .status
        .success());
    assert!(!call(&["sail", "middle", "start", "0.12", "split"])
        .status
        .success());
    assert_eq!(fs::read(d.join("start")).unwrap(), a);
    let b = fs::read(d.join("middle")).unwrap();
    let c = fs::read(d.join("end")).unwrap();
    assert_eq!(a.len(), b.len());
    assert_eq!(a.len(), c.len());
    assert_ne!(a, b);
    assert_ne!(b, c);
    for name in ["start", "middle", "end"] {
        fs::remove_file(d.join(name)).unwrap();
    }
    fs::remove_dir(d).unwrap();
}
