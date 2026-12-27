#![forbid(unsafe_code)]
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};
fn call(args: &str) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_chime"));
    c.args(args.split_whitespace());
    c
}
fn send(args: &str, data: &[u8], ok: bool) -> Vec<u8> {
    let mut child = call(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(data).unwrap();
    let r = child.wait_with_output().unwrap();
    assert_eq!(
        r.status.success(),
        ok,
        "{}: {}",
        args,
        String::from_utf8_lossy(&r.stderr)
    );
    r.stdout
}
#[test]
fn a_meter_does_not_wait_for_eof() {
    for (args, strip, expected) in [
        ("catch", "0.015625 1 0\n", "long\n"),
        ("read tuned 128 echo 5", "0 0 0 0 0 1 1\n", "W\n"),
    ] {
        let mut child = call(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut writer = child.stdin.take().unwrap();
        let pipe = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        let t = thread::spawn(move || {
            let mut line = String::new();
            BufReader::new(pipe).read_line(&mut line).unwrap();
            tx.send(line).unwrap();
        });
        writer.write_all(strip.as_bytes()).unwrap();
        let observed = rx.recv_timeout(Duration::from_secs(3));
        drop(writer);
        assert!(child.wait().unwrap().success());
        t.join().unwrap();
        assert_eq!(observed.unwrap(), expected);
    }
}
#[test]
fn no_job_name_or_tick_in_the_velocity_pipe() {
    for (signs, gap, expected) in [
        ("++", "2.25", "long\n"),
        ("-+", "2.25", "short\n"),
        ("+-", "1.5", "long\n"),
        ("+-", "2.5", "short\nlong\n"),
        ("++", "3", ""),
    ] {
        let v = send(&format!("line {signs} {gap} 1 256"), b"", true);
        let text = std::str::from_utf8(&v).unwrap();
        assert_eq!(text.lines().count(), 12 * 256);
        assert!(text
            .lines()
            .all(|line| line.split_whitespace().count() == 3));
        assert_eq!(send("catch", &v, true), expected.as_bytes());
    }
}
#[test]
fn indistinguishable_expenditure_has_the_same_consequences() {
    let w = send("expose tuned shaft 256", b"", true);
    assert_eq!(w, send("expose tuned idle 256", b"", true));
    assert_eq!(send("read tuned 256 need 4", &w, true), b"T\nW\n");
    assert_eq!(send("read tuned 256 need 5", &w, true), b"W\nT\n");
    assert_eq!(send("read tuned 256 change 5", &w, true), b"T\n");
    let c = send("expose tuned clutch 256", b"", true);
    assert_eq!(send("read tuned 256 change 5", &c, true), b"W\nT\n");
    let h = send("expose tuned heat 256", b"", true);
    assert_eq!(send("read tuned 256 need 5", &h, true), b"T\n");
    assert_eq!(send("read tuned 256 echo 5", &h, true), b"W\nT\n");
}
#[test]
fn reject_invalid_strips_and_do_nothing_on_silence() {
    for row in [
        "0.01 2 NaN\n",
        "0.1 1 0\n",
        "0.01 2 0",
        "0.01 2 0 name\n",
        "\n",
        "0.01 2\n",
        &"1".repeat(513),
    ] {
        assert!(send("catch", row.as_bytes(), false).is_empty());
    }
    assert!(send("catch", b"", true).is_empty());
    assert!(send("read tuned 128 echo 5", b"", true).is_empty());
    assert!(send("read tuned 128 echo 5", b"0 0 0 0 0 1 5\n", false).is_empty());
    assert!(send("read tuned 128 echo 5", b"0 0 0 0 0 1 2 0\n", false).is_empty());
    assert!(send("line +- 2.251 1 128", b"", false).is_empty());
}
