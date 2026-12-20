#![forbid(unsafe_code)]
//! The ensemble can be separated by ordinary process boundaries. Each
//! receiver here starts a new process with only the previous stdout.
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct Room(PathBuf);

impl Room {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("refrain-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn invoke(&self, args: &[&str], input: &str) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_refrain"))
            .args(args)
            .current_dir(&self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut pipe = child.stdin.take().unwrap();
        std::thread::scope(|scope| {
            let writer = scope.spawn(move || pipe.write_all(input.as_bytes()));
            let result = child.wait_with_output().unwrap();
            let sent = writer.join().unwrap();
            if result.status.success() {
                sent.unwrap();
            }
            result
        })
    }

    fn run(&self, args: &[&str], input: &str) -> String {
        let output = self.invoke(args, input);
        assert!(
            output.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn sample(&self, name: &str, input: &str) {
        self.run(&["pass", "--save", name], input);
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn record(on: &[usize]) -> String {
    let mut s: String = (0..64)
        .map(|k| if on.contains(&k) { '1' } else { '0' })
        .collect();
    s.push('\n');
    s
}

#[test]
fn same_unlabelled_beam_and_eye_four_responses_and_a_serial_connection() {
    let r = Room::new("beam");
    let beam = r.run(&["beam", "00111010"], "");
    for (name, on) in [
        ("single", &[8, 9, 10, 12][..]),
        ("opposed", &[8, 11, 12, 13]),
        ("aligned", &[8, 9, 10, 11, 12, 13]),
        ("faint", &[9, 10]),
    ] {
        let prepared = r.run(&["expose", name], "");
        r.sample(name, &prepared);
        let power = r.run(&["pass", "--from", name, "--power"], &beam);
        assert_eq!(r.run(&["eye"], &power), record(on));
    }
    let both = r.run(&["tandem", "opposed", "aligned"], &beam);
    assert_eq!(r.run(&["eye", "tandem"], &both), record(&[15, 16, 18, 21]));
}

#[test]
fn optical_handoff_equals_a_new_process_with_no_checkpoint() {
    let r = Room::new("child");
    let prepared = r.run(&["expose", "opposed"], "");
    r.sample("old", &prepared);
    let light = r.run(&["handoff", "old", "32", "0.125"], "");
    assert_eq!(light.lines().count(), 329);
    assert_eq!(light, r.run(&["relay", "1"], &prepared));
    assert!(light.lines().all(|line| line
        .split_whitespace()
        .filter(|s| s.parse::<f64>().is_ok())
        .count()
        == 2));
    fs::remove_file(r.0.join("old")).unwrap();
    r.sample("child", &light);
    let beam = r.run(&["beam", "00111010"], "");
    let power = r.run(&["pass", "--from", "child", "--power"], &beam);
    assert_eq!(r.run(&["eye", "student"], &power), record(&[8, 11, 12, 13]));
    let two = r.run(&["relay", "2"], &prepared);
    assert_eq!(two, r.run(&["relay", "1"], &light));
}

#[test]
fn an_interval_can_survive_in_two_pieces_at_the_same_sensitivity() {
    let r = Room::new("duration");
    let beam = r.run(&["beam", "00111010"], "");
    let expected = record(&[15, 16, 17, 19]);
    for n in ["0", "32"] {
        for (name, gap) in [("a", "6"), ("b", "6"), ("c", "13")] {
            let mut incident = r.run(&["interval", gap], "");
            assert_eq!(incident.lines().count(), 328);
            if n != "0" {
                incident = r.run(&["relay", n], &incident);
            }
            r.sample(&format!("{name}{n}"), &incident);
        }
        let simple = r.run(&["pass", "--from", &format!("c{n}"), "--power"], &beam);
        let series = r.run(&["tandem", &format!("a{n}"), &format!("b{n}")], &beam);
        assert_eq!(r.run(&["eye", "tandem"], &series), expected);
        if n == "32" {
            for (args, first) in [(&["train"][..], 178), (&["train", "reverse"][..], 182)] {
                let train = r.run(args, "");
                let answers = r.run(&["tandem", "a32", "b32"], &train);
                let record = r.run(&["eye", "tandem"], &answers);
                let want = std::iter::repeat_n(b'0', 13).chain(train.lines().map(|s| {
                    if s.split_ascii_whitespace()
                        .next()
                        .unwrap()
                        .parse::<f64>()
                        .unwrap()
                        == 0.
                    {
                        b'0'
                    } else {
                        b'1'
                    }
                }));
                assert_eq!(record.trim_end().len(), 2112);
                assert_eq!(
                    record
                        .trim_end()
                        .bytes()
                        .zip(want)
                        .position(|(x, y)| x != y),
                    Some(first)
                );
            }
        }
        assert_eq!(
            r.run(&["eye", "tandem"], &simple),
            if n == "0" {
                expected.clone()
            } else {
                record(&[])
            }
        );
    }
}

#[test]
fn continuous_and_resumed_motion_agree_and_a_new_save_never_clobbers() {
    let r = Room::new("restarts");
    let a = r.run(&["expose", "opposed"], "");
    let b = r.run(&["beam", "10010000"], "").repeat(10);
    let all = r.run(&["pass"], &format!("{a}{b}"));
    let first = r.run(&["pass", "--save", "before"], &a);
    let second = r.run(&["pass", "--from", "before", "--save", "after"], &b);
    assert_eq!(all, first + &second);
    let before = fs::read(r.0.join("before")).unwrap();
    assert!(!r.invoke(&["pass", "--save", "before"], "").status.success());
    assert_eq!(fs::read(r.0.join("before")).unwrap(), before);
    assert_ne!(fs::read(r.0.join("after")).unwrap(), before);
    for bad in ["0 0 1\n", "NaN 1\n", "1\n", "0 2\n0 ?\n"] {
        assert!(!r.invoke(&["pass", "--save", "bad"], bad).status.success());
        assert!(!r.0.join("bad").exists());
    }
    assert!(!r.invoke(&["eye"], "1 -1\n").status.success());
    assert!(!r.invoke(&["interval", "0"], "").status.success());
    assert!(!r.invoke(&["relay", "0"], "").status.success());
}
