//! Compare independent runs across a six-value optical boundary.
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str]) -> Vec<u8> {
    let r = Command::new(env!("CARGO_BIN_EXE_sea"))
        .arg("resonance")
        .args(args)
        .output()
        .unwrap();
    assert!(r.status.success(), "{:?}", r.stderr);
    r.stdout
}

fn compare(tape: &[u8]) -> Output {
    let mut task = Command::new(env!("CARGO_BIN_EXE_sea"))
        .args(["resonance", "compare"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    task.stdin.take().unwrap().write_all(tape).unwrap();
    task.wait_with_output().unwrap()
}

#[test]
fn a_mechanical_difference_can_be_visible_in_the_output_first() {
    for (long, expected) in [(false, "8,2,1,1,1,2,true"), (true, "64,2,,2,2,3,true")] {
        let get = |eye: &str| {
            if long {
                run(&["trace", eye, "remnant"])
            } else {
                run(&["trace", eye])
            }
        };
        let (a, b) = (get("a"), get("b"));
        let tape = [a, b].concat();
        let text = std::str::from_utf8(&tape).unwrap();
        assert!(text.lines().all(|line| line.split(',').count() == 6));
        let out = compare(&tape);
        assert!(out.status.success());
        assert_eq!(
            std::str::from_utf8(&out.stdout).unwrap().lines().nth(1),
            Some(expected)
        );
    }
}

#[test]
fn comparison_rejects_handles_invalid_light_and_misaligned_histories() {
    let a = String::from_utf8(run(&["trace", "a"])).unwrap();
    for invalid in [
        a.clone(),
        a.replace("in_red", "in_red,id"),
        a.replace("1,1,0,0,0,0", "1,1,0,0,0,NaN"),
        a.replace("1,1,0,0,0,0", "1,1,0,0,-1,0"),
        a.replace("1,0,0,", "1,1,0,"),
        a.lines().take(2).collect::<Vec<_>>().join("\n"),
    ] {
        let tape = if invalid == a {
            a.clone()
        } else {
            format!("{a}{invalid}")
        };
        let out = compare(tape.as_bytes());
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
    }
    let same = compare(format!("{a}{a}").as_bytes());
    assert!(same.status.success());
    assert_eq!(
        std::str::from_utf8(&same.stdout).unwrap().lines().nth(1),
        Some("8,2,2,9,,,")
    );
}

#[test]
fn the_offline_report_is_reproducible_from_the_local_tables() {
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");
    let page = run(&["report", docs]);
    assert_eq!(
        page.as_slice(),
        include_bytes!("../../../docs/resonance/index.html").as_slice()
    );
    let s = std::str::from_utf8(&page).unwrap();
    assert!(s.contains("@resonance/remnant"));
    assert!(!s.contains("@@RECORDS@@"));
    assert!(!s.contains("<script src="));
}
