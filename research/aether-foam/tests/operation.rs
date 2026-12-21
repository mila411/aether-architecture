#![forbid(unsafe_code)]
use aether_foam::*;
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};
fn pipe(args: &[&str], input: &[u8]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_foam"))
        .args(args)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(input).unwrap();
    c.wait_with_output().unwrap()
}
fn emit(world: &str, mode: &str, first: &str, later: &str) -> Vec<(f64, f64)> {
    let input = format!("{first}\n{}{later}\n{}", ".\n".repeat(7), ".\n".repeat(96));
    let p = pipe(&["emit", world, "64", mode], input.as_bytes());
    assert!(p.status.success());
    String::from_utf8(p.stdout)
        .unwrap()
        .lines()
        .map(|row| {
            let (x, y) = row.split_once(' ').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect()
}
#[test]
fn a_new_receiver_can_only_see_the_current_mechanical_state() {
    for n in [0, 1, 2] {
        let mut w = Water::new(129, Material::default(), Boundary::Open);
        let mut paid = Vec::new();
        for t in 0..=150 {
            let mut here = Vec::new();
            w.step(
                |i| {
                    let hit = (n >= 1 && t == 0 && i == 64) || (n == 2 && t == 8 && i == 80);
                    (
                        if hit {
                            Beam::new(H * 4., false)
                        } else {
                            Beam::OFF
                        },
                        true,
                    )
                },
                |i, e| {
                    if e.active {
                        here.push(i)
                    }
                    if e.paid() {
                        paid.push((t, i))
                    }
                },
            );
            if (1..8).contains(&t) {
                assert!(here.is_empty())
            }
            if t == 8 && n == 2 {
                assert_eq!(here, [80])
            }
        }
        assert_eq!(w.energy(), 0.);
        if n == 2 {
            assert_eq!(paid, [(8, 80)])
        } else {
            assert!(paid.is_empty())
        }
    }
    assert!(emit("line", "odd", "19 4 1", "19 4 1").is_empty());
    assert!(emit("line", "odd", ".", "35 4 1").is_empty());
    let a = emit("line", "odd", "19 4 1", "35 4 1");
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].0, 0.);
    assert!(a[0].1 > 0.);
}
#[test]
fn paid_production_stream_has_no_frames_labels_or_empty_lines() {
    for left in 0..=1 {
        for right in 0..=1 {
            for kind in ["one", "two", "lost"] {
                let n = left + right;
                let extra = match kind {
                    "one" => n > 0,
                    "two" => n == 2,
                    _ => false,
                };
                let r = emit("line", kind, &format!("16 4 {left} 48 -4 {right}"), ".");
                assert_eq!(r.len(), n + usize::from(extra));
                if n == 2 && extra {
                    assert_eq!(r[2].0, 0.);
                    assert!(r[2].1 < 0.);
                }
            }
        }
    }
}
#[test]
fn malformed_frames_do_not_reach_the_load() {
    for s in [
        b"64 4 1\n".as_slice(),
        b"0 4 1 0 4 1\n",
        b"0 NaN 1\n",
        b"0 4 2\n",
        b"0 4\n",
        b"0 65 1\n",
    ] {
        let r = pipe(&["line", "64", "one"], s);
        assert!(!r.status.success() && r.stdout.is_empty())
    }
    let r = pipe(&["--strip", "3", "odd"], &[1; 5]);
    assert!(!r.status.success() && r.stdout.is_empty())
}
#[test]
fn separate_processes_match_the_inline_seams() {
    let a = pipe(&["processes"], &[]);
    let b = pipe(&["local"], &[]);
    assert!(a.status.success() && b.status.success());
    assert_eq!(
        a.stdout.iter().filter(|&&x| x == b'\n').count(),
        95 * 25 + 1
    );
    assert!(a.stdout == b.stdout)
}
