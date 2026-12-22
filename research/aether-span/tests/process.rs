#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn invoke(args: &[&str], input: &str, ok: bool) -> String {
    let mut p = Command::new(env!("CARGO_BIN_EXE_span"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = p.wait_with_output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(if ok { 0 } else { 2 }),
        "{args:?} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}
fn launch(args: &[&str]) -> String {
    invoke(args, "", true)
}

#[test]
fn a_reader_can_restart_with_one_line_and_no_counter() {
    let lines = launch(&["marks", "71"]);
    let reading = invoke(&["read"], &lines, true);
    assert_eq!(reading.lines().count(), 6);
    let packet = lines.lines().nth(4).unwrap();
    assert_eq!(invoke(&["read"], packet, true), "2.909211 2.926519 +=\n");
    assert_eq!(
        invoke(&["read"], packet, true).trim(),
        reading.lines().nth(4).unwrap()
    );
    assert_eq!(invoke(&["read"], "_~0|0|0\n", true), "unresolved - ??\n");
}

#[test]
fn two_indistinguishability_tests_with_different_local_histories() {
    let geometry = launch(&["fork", "0"]);
    assert_eq!(geometry.lines().count(), 6);
    assert_eq!(geometry, launch(&["fork", "1"]));
    let reflected = launch(&["ends", "71"]);
    assert_eq!(reflected.lines().count(), 6);
    assert_eq!(reflected, launch(&["alone", "0"]));
    assert_eq!(reflected, launch(&["alone", "1"]));
    assert_ne!(reflected, geometry);
    assert!(invoke(&["diameter"], &reflected, true).ends_with("7.271853 1.194963 +-\n"));
}
#[test]
fn reject_malformed_readings_and_incomplete_exchanges() {
    for line in [
        "3~2|4|5",
        "000|2|3~_",
        "1|2|3|4~_",
        "_~4|2|65536",
        "_~2|3|4 trailing",
        "_~_~_",
        "\n",
        &"x".repeat(1040),
    ] {
        assert_eq!(invoke(&["read"], line, false), "");
    }
    for cmd in [
        vec!["marks", "72"],
        vec!["ends", "-1"],
        vec!["alone", "2"],
        vec!["fork"],
        vec!["read", "4"],
    ] {
        assert_eq!(invoke(&cmd, "", false), "")
    }
    assert_eq!(invoke(&["peer"], "_~_\n", false), "_~_\n");
    assert_eq!(invoke(&["peer"], "_~_\n_~_/_~_\n", false), "_~_\n");
}
#[test]
fn six_turns_of_equal_traffic_before_the_inputs_diverge() {
    let s = launch(&["processes"]);
    assert_eq!(s, launch(&["inline"]));
    assert_eq!(s, include_str!("../../../docs/span/processes.csv"));
    let rows: Vec<Vec<_>> = s
        .lines()
        .skip(1)
        .map(|line| line.split(',').collect())
        .collect();
    assert_eq!(rows.len(), 28);
    for mode in ["held", "fresh"] {
        let side = |b: &str| {
            rows.iter()
                .filter(|r| r[0] == mode && r[1] == b)
                .collect::<Vec<_>>()
        };
        let (a, b) = (side("0"), side("1"));
        for (x, y) in a.iter().zip(&b).take(6) {
            assert_eq!(x[2..9], y[2..9]);
        }
        assert_eq!(a[5][9..], ["+=", "+="]);
        assert_eq!(b[5][9..], ["=-", "+-"]);
        assert_eq!(a[5][7..9], ["+-", "+-"]);
        for i in [3, 4] {
            assert_ne!(a[6][i], b[6][i])
        }
        for r in [a, b] {
            assert_eq!(r[6][7..9], ["??", "??"]);
            for (j, v) in r.iter().enumerate() {
                for idx in [3, 4] {
                    let history = v[idx + 2].split('/').collect::<Vec<_>>();
                    assert_eq!(history.len(), if mode == "held" { j + 1 } else { 1 });
                    assert_eq!(*history.last().unwrap(), v[idx]);
                }
            }
        }
    }
}
