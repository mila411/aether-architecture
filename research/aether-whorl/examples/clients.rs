use super::label;
use aether_ebb::{Standby, Stroke};
use aether_whorl::{
    contact::Mount,
    light::Past,
    release::{Query, Silence},
    trial::Trial,
};
use std::{
    env,
    io::Write,
    process::{Command, Stdio},
};

fn child(name: &str, command: &[&str], input: &str) -> String {
    let path = env::current_exe().unwrap();
    let bin = path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!("{name}{}", env::consts::EXE_SUFFIX));
    assert!(input.len() <= 16);
    let mut child = Command::new(bin)
        .env_clear()
        .args(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let r = child.wait_with_output().unwrap();
    assert!(r.status.success() && r.stderr.is_empty());
    String::from_utf8(r.stdout).unwrap()
}

fn row(native: bool, sign: &str, task: &str, local: &str, cmd: &[&str], symbols: &str) {
    let mut standby = Standby::new(Some(1)).unwrap();
    let mut log = String::new();
    for message in symbols.chars() {
        let x = match message {
            'T' => Stroke::Tick,
            'W' => Stroke::Work,
            _ => panic!(),
        };
        if !log.is_empty() {
            log.push('+')
        }
        log.push_str(standby.receive(x));
    }
    if native {
        let wire = child("whorl", cmd, "");
        assert_eq!(
            wire,
            symbols
                .chars()
                .map(|c| format!("{c}\n"))
                .collect::<String>()
        );
        let answers = child("ebb", &["standby", "1"], &wire);
        assert_eq!(log, answers.lines().collect::<Vec<_>>().join("+"));
    }
    println!("{sign},{task},{local},{symbols},{log}");
}
pub fn receipts(native: bool) {
    println!("past,trial,local,wire,standby");
    for past in [Past::Positive, Past::Negative] {
        let name = label(past);
        for (width, length) in [("short", 0.3), ("long", 1.)] {
            let r = Trial {
                past,
                length,
                ..Trial::FORWARD
            }
            .run(512)
            .unwrap();
            let ports = r.passage.label();
            if native {
                let observation = child("whorl", &["race", name, width], "");
                assert_eq!(observation.lines().collect::<String>(), ports);
            }
            row(
                native,
                name,
                width,
                ports,
                &["work", name, width],
                &"W".repeat(ports.len()),
            );
        }
        for q in [Query::Level, Query::Reversed] {
            let r = q.illuminate(past, 0.125, Mount::FREE, 1024).unwrap();
            let (port, t) = Silence::after(r.end).unwrap().sole().unwrap().unwrap();
            if native {
                assert_eq!(
                    child("whorl", &["listen", name, q.label(), "0.125"], ""),
                    format!("{port}\n")
                )
            }
            row(
                native,
                name,
                q.label(),
                port,
                &["deliver", name, q.label(), "0.125", "60"],
                if t < 60. { "WT" } else { "TW" },
            );
        }
    }
}
