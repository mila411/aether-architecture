use aether_vigil::{
    circulation::ROUTE,
    optics::{Vigil, TOLL},
    returning::*,
    *,
};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};

fn actor(arg: &str) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_vigil"))
        .arg(arg)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn a_real_reader_acts_before_close_and_sends_nothing_on_close() {
    let mut child = actor("--eye");
    let mut w = Vigil::new(ROUTE);
    for j in 1..=60 {
        let phase = lab::packet(j, 1, 4, H, V) * 2.;
        let expected = listen(&mut w, phase);
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(&bytes(&[phase]))
            .unwrap();
        let mut out = vec![0; 1 + 32 * A_WIDTH];
        child.stdout.as_mut().unwrap().read_exact(&mut out).unwrap();
        assert_eq!(out[0], u8::from(expected[2].energy() >= TOLL));
        assert_eq!(&out[1..], bytes(&expected));
    }
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success() && result.stdout.is_empty());
}

#[test]
fn a_partial_field_is_not_a_contact() {
    let mut child = actor("--lamp");
    child.stdin.as_mut().unwrap().write_all(&[0; 31]).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
}

#[test]
fn pause_and_exit_share_a_nonempty_history() {
    let path = |peer| {
        trial(
            Trial {
                peer,
                ..Trial::default()
            },
            &mut Local,
        )
    };
    let killed = path(Peer::Relic);
    let held = path(Peer::Held);
    let resumed = path(Peer::Resume);
    assert!(killed.local == held.local);
    assert_eq!((killed.exits, held.exits, resumed.exits), (1, 0, 0));
    assert!(killed.initially_paid > 0. && killed.after_death > 0);
    let matched = killed
        .local
        .iter()
        .zip(resumed.local)
        .take_while(|(a, b)| **a == *b)
        .count()
        / (32 * (A_WIDTH + 1));
    assert_eq!(matched, 58);
    assert!(resumed.from_b > killed.from_b);
}
#[test]
fn compare_the_actual_optical_records_including_signs_and_each_effect() {
    let dump = |name: &str, pace: &str| {
        let p = Command::new(env!("CARGO_BIN_EXE_vigil"))
            .env_clear()
            .args(["transcript", name, "4", pace])
            .output()
            .unwrap();
        assert!(p.status.success());
        let s = String::from_utf8(p.stdout).unwrap();
        assert_eq!(s.lines().count(), LENGTH);
        assert!(s
            .lines()
            .all(|l| l.split_whitespace().count() == A_WIDTH + 2));
        s
    };
    let x = dump("dead", "stagger");
    assert!(x == dump("replacement", "stagger"));
    assert!(x != dump("replacement", "irregular"));
}
