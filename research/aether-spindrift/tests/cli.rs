#![forbid(unsafe_code)]
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn anonymous_ring_recurs_in_the_dark() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_spindrift"))
        .args(["ring", "32", "8", "0.5", "0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lamp = child.stdin.take().unwrap();
    writeln!(lamp, "0 4 1").unwrap();
    for _ in 1..=16 {
        writeln!(lamp, ".").unwrap();
    }
    drop(lamp);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    let runs: Vec<_> = s.lines().filter(|x| !x.contains("paid []")).collect();
    assert_eq!(runs.len(), 2);
    assert!(runs[0].starts_with("0 paid [0]"));
    assert!(runs[1].starts_with("8 paid [16]"));
}
#[test]
fn a_counter_can_lose_an_input_until_the_last_collision() {
    let trace = |word| {
        let out = Command::new(env!("CARGO_BIN_EXE_spindrift"))
            .args(["count", word, "lean"])
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    let a = trace("11011000");
    let b = trace("11100100");
    assert!(a.lines().take(11).eq(b.lines().take(11)));
    assert_eq!(a.lines().last(), Some("10,0,8,0"));
    assert_eq!(b.lines().last(), Some("10,0,0,0"));
}
#[test]
fn invalid_material_and_beams_are_rejected() {
    for (law, line) in [
        ("nan", ""),
        ("pass", "2 inf 1"),
        ("0.2", "0 1 1 0 3 0"),
        ("1", "5 4 1"),
    ] {
        let mut p = Command::new(env!("CARGO_BIN_EXE_spindrift"))
            .args(["ring", "5", "8", law, "0"])
            .stdin(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        if !line.is_empty() {
            writeln!(p.stdin.take().unwrap(), "{line}").unwrap();
        }
        drop(p.stdin.take());
        assert!(!p.wait().unwrap().success());
    }
}
