use aether_vigil::{duet::*, lab::packet, *};
use std::{
    io::Write,
    process::{Command, Stdio},
};
#[test]
fn a_return_can_create_two_late_contacts_in_the_first_body() {
    let mut full = Duet::default();
    let mut cut = Duet::new([0., 1.]);
    let mut diff = vec![];
    for i in 1..=288 {
        let beam = packet(i, 1, 24, V, H) * 16.;
        let x = full.contact(0, beam);
        let y = cut.contact(0, beam);
        if x.reaction.body.arm() != y.reaction.body.arm() {
            diff.push((i, x.reaction.body.arm(), y.reaction.body.arm()));
        }
        let z = if i == 1 { H * 32. } else { DARK };
        full.contact(1, z);
        cut.contact(1, z);
    }
    assert_eq!(diff, [(85, -1, 0), (88, -1, 0)]);
}

#[test]
fn light_from_another_body_can_release_a_single_existing_motion() {
    for old in [false, true] {
        for peer in [false, true] {
            let mut pair = Duet::new([if peer { 0. } else { 1. }, 0.]);
            let (mut sent, mut delivered, mut body) = (0., 0., 0.);
            for i in 1..=288 {
                let x = if i == 1 && old { H * 32. } else { DARK };
                let b = pair.contact(1, x);
                sent += b.reaction.routed.energy();
                delivered += b.arrived.energy();
                if x == DARK {
                    body += b.reaction.received.energy();
                }
                for t in [2 * i - 1, 2 * i] {
                    pair.contact(0, packet(t, 1, 1, V, H) * 8.);
                }
            }
            if old && peer {
                assert!(sent > body && sent < delivered);
            } else {
                assert_eq!(sent, 0.);
            }
        }
    }
}

#[test]
fn an_interleaving_has_no_privileged_name_for_a_body() {
    let mut a = Duet::default();
    let mut b = Duet::default();
    let mut left = 0.;
    for j in 1..=705 {
        let side = usize::from(j % 7 < 3);
        let x = match j % 37 {
            1 => V * 14.,
            5 => H * 24.,
            19 => V.turn(0.7),
            _ => DARK,
        };
        let w = a.contact(side, x);
        let v = b.contact(1 - side, x);
        assert_eq!(w.reaction, v.reaction);
        assert_eq!(w.arrived, v.arrived);
        left += x.energy() - w.spent;
        assert!((a.energy() - left).abs() < 1e-8);
    }
}

#[test]
fn the_open_instrument_does_not_finish_a_story_at_eof() {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vigil"))
        .arg("duet")
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin
        .as_mut()
        .unwrap()
        .write_all(b"b H 8\na V 2\na H 2\nb .\na 1 0 0 0\n")
        .unwrap();
    let result = c.wait_with_output().unwrap();
    assert!(result.status.success());
    let text = String::from_utf8(result.stdout).unwrap();
    let labels: Vec<_> = text
        .lines()
        .map(|row| row.split(',').next().unwrap())
        .collect();
    assert_eq!(labels, ["side", "b", "a", "a", "b", "a"]);
}
