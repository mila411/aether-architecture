//! The optical interface is a process boundary, with no ambient clock or map.
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};
fn run(args: &[&str]) -> Vec<u8> {
    let r = Command::new(env!("CARGO_BIN_EXE_sea"))
        .arg("origin")
        .args(args)
        .output()
        .unwrap();
    assert!(r.status.success(), "{:?}", r.stderr);
    r.stdout
}
fn read(args: &[&str], bytes: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sea"))
        .arg("origin")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn the_first_emitter_can_be_heard_without_the_simulation() {
    let data = run(&["trace"]);
    let header = b"out_pilot,out_probe,out_red,in_pilot,in_probe,in_red\n";
    assert!(data.starts_with(header));
    let answer = read(&["hear"], &data);
    assert!(answer.status.success());
    assert!(String::from_utf8(answer.stdout)
        .unwrap()
        .contains("\n16,0.00001,1,0,0.5,"));
    let stored = read(&["hear"], include_bytes!("../../../docs/origin/trace.csv"));
    assert!(stored.status.success());
    let bare = run(&["trace", "bare"]);
    let dark = read(&["hear"], &bare);
    assert!(dark.status.success());
    assert!(String::from_utf8(dark.stdout)
        .unwrap()
        .contains("\n16,0.00001,,,,0."));
    for row in [
        "",
        "1,1,0,0,0",
        "1,1,0,0,0,0,7",
        "1,1,0,0,NaN,0",
        "1,1,0,0,0,-1",
    ] {
        assert!(!read(&["hear"], &[&header[..], row.as_bytes()].concat())
            .status
            .success());
    }
    for bad in ["0", "inf", "NaN"] {
        assert!(!read(&["hear", bad], &data).status.success());
    }
    assert!(!read(&["watch"], &data).status.success());
    assert!(!read(&["hear"], &vec![b'a'; 65537]).status.success());
}

#[test]
fn no_optical_only_reader_can_distinguish_identical_prefixes() {
    let pause = run(&["beacon", "pause", "2"]);
    let crash = run(&["beacon", "crash", "2"]);
    let shutter = run(&["beacon", "shutter", "2"]);
    assert_eq!(pause, shutter);
    let prefix = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .lines()
            .take(52)
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(prefix(&pause), prefix(&crash));
    assert_ne!(pause, crash);
    let a = read(&["watch"], &pause);
    let b = read(&["watch"], &crash);
    assert!(a.status.success() && b.status.success());
    assert_eq!(prefix(&a.stdout), prefix(&b.stdout));
    let words = String::from_utf8(a.stdout).unwrap();
    assert_eq!(words.lines().nth(50), Some("50,false,true,true"));
    assert_eq!(words.lines().nth(52), Some("52,true,true,false"));
    let frozen = run(&["beacon", "frozen"]);
    let stopped = read(&["watch"], &frozen);
    assert!(stopped.status.success());
    assert_eq!(
        String::from_utf8(stopped.stdout).unwrap().lines().count(),
        25
    );
    assert!(!read(&["watch", "0.1", "0"], &pause).status.success());
    assert!(!read(&["hear"], &pause).status.success());
}

#[test]
fn both_views_are_reproducible_without_a_network_or_another_simulation() {
    let report = run(&["report", "../../docs"]);
    assert!(report == include_bytes!("../../../docs/origin/index.html"));
    let page = String::from_utf8(report).unwrap();
    assert!(page.contains("@origin/voices\n") && page.contains("@origin/silence\n"));
    assert!(
        !page.contains("fetch(") && !page.contains("<script src") && !page.contains("@@RECORDS@@")
    );
    assert!(run(&["figure", "../../docs"]) == include_bytes!("../../../docs/origin/silence.svg"));
    for args in [
        &["report", "missing"][..],
        &["trace", "unknown"],
        &["beacon", "bad"],
        &["birth", "extra"],
        &["watch", "1", "3", "id"],
    ] {
        let r = Command::new(env!("CARGO_BIN_EXE_sea"))
            .arg("origin")
            .args(args)
            .output()
            .unwrap();
        assert!(!r.status.success() && r.stdout.is_empty());
    }
}

#[test]
fn a_process_receives_the_same_bytes_from_both_connected_worlds() {
    let record = run(&["trace", "dawn"]);
    assert_eq!(record, run(&["trace", "double"]));
    assert_ne!(record, run(&["trace", "muted"]));
}

#[test]
fn an_open_pipe_reports_each_flash_without_inventing_a_timeout() {
    use std::io::{BufRead, BufReader};
    use std::sync::mpsc;
    use std::time::Duration;

    let mut child = Command::new(env!("CARGO_BIN_EXE_sea"))
        .args(["origin", "watch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let read = child.stdout.take().unwrap();
    let mut input = child.stdin.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(read).lines() {
            tx.send(line.unwrap()).unwrap();
        }
    });
    let line = || rx.recv_timeout(Duration::from_secs(3)).unwrap();
    writeln!(
        input,
        "out_pilot,out_probe,out_red,in_pilot,in_probe,in_red"
    )
    .unwrap();
    writeln!(input, "1,0,0,0,0,1").unwrap();
    assert_eq!(line(), "mark,heard,armed,write");
    assert_eq!(line(), "1,true,true,false");
    assert_eq!(
        rx.recv_timeout(Duration::from_millis(25)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    for k in 2..=4 {
        writeln!(input, "1,0,0,0,0,0").unwrap();
        assert_eq!(line(), format!("{k},false,true,{}", k == 4));
    }
    drop(input);
    assert!(child.wait().unwrap().success());
    reader.join().unwrap();
}
