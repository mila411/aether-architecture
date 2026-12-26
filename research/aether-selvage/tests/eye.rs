#![forbid(unsafe_code)]
use aether_selvage::{
    experiment::CARRIAGE,
    eye::{infer, Pose},
    law::Material,
    solver::{compose, film, watch, Frame},
    source::Source,
};
use std::process::Command;

#[test]
fn uniform_but_unlabelled_snapshots_can_indicate_drift() {
    for v in [-0.375, -0.25, -0.125, 0.125, 0.25, 0.375] {
        let m = Material {
            drift: v,
            ..CARRIAGE
        };
        let l = Source::calibration(512, 1., 0., 0.713).unwrap();
        for world in [m, m.stationary_twin().unwrap()] {
            let poses = film(&l, world, 1024, 16).unwrap();
            let answer = infer(&poses).unwrap();
            assert!((answer.drift - world.drift).abs() < 0.0003);
            assert_eq!(infer(&poses[..answer.samples]).unwrap().drift, answer.drift);
            assert!(infer(&poses[..answer.samples - 1]).is_none());
        }
    }
}

#[test]
fn no_reading_and_a_wrong_reading_are_both_possible() {
    let level = Source::calibration(512, 1., 0., 0.).unwrap();
    assert!(infer(&film(&level, CARRIAGE, 512, 16).unwrap()).is_none());
    let oblique = Source::calibration(512, 1., 0., 0.713).unwrap();
    for drift in [-0.5, 0., 0.5] {
        let m = Material { drift, ..CARRIAGE };
        assert!(infer(&film(&oblique, m, 1024, 16).unwrap()).is_none());
    }
    let taper = Source::calibration(512, 1., 1e-8, 0.713).unwrap();
    let hit = infer(&film(&taper, CARRIAGE, 1024, 16).unwrap()).unwrap();
    assert!((hit.drift - 0.25).abs() > 0.05);
    assert!(infer(&[]).is_none());
    assert!(Pose::from_values([f64::NAN; 6]).is_err());
}

#[test]
fn prepare_a_stationary_copy_then_take_away_the_first_source() {
    let l = Source::calibration(512, 1., 0., 0.713).unwrap();
    let mut target = Frame::default();
    let movie = watch(&l, CARRIAGE, 512, 16, |f| target = f).unwrap();
    drop(l);
    let (other, fields) = compose(CARRIAGE, 0.713, 512).unwrap();
    assert_eq!(other.drift, 0.);
    assert!(fields.supply().sum() < 1.);
    let mut second = Frame::default();
    let replay = fields.play(other, 512, 16, |f| second = f).unwrap();
    assert!(second.balance(other).abs() < 1e-10);
    assert!((second.motion.stretch - target.motion.stretch).norm2() > 1.);
    assert!((infer(&replay).unwrap().drift - 0.25).abs() < 0.001);
    assert_eq!(movie.len(), replay.len());
    for (a, b) in movie.iter().zip(&replay) {
        for (x, y) in a.values().into_iter().zip(b.values()) {
            assert!((x - y).abs() < 2e-12)
        }
    }
    let wrong = fields.play(Material::FREE, 512, 16, |_| {}).unwrap();
    assert!((movie[900].x[1] - wrong[900].x[1]).norm2() > 0.01);
}

#[test]
fn positions_only_cross_a_process_boundary() {
    use std::io::Write;
    use std::process::Stdio;
    let exe = env!("CARGO_BIN_EXE_selvage");
    for launch in [
        vec!["replay", "0.25", "512", "16"],
        vec!["film", "moving", "0.25", "0.713", "1", "0", "512", "16"],
    ] {
        let frames = Command::new(exe).env_clear().args(launch).output().unwrap();
        assert!(frames.status.success());
        assert!(std::str::from_utf8(&frames.stdout)
            .unwrap()
            .lines()
            .all(|s| s.split_whitespace().count() == 6));
        let mut child = Command::new(exe)
            .env_clear()
            .arg("infer")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(&frames.stdout)
            .unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        let output = String::from_utf8(result.stdout).unwrap();
        assert!(output.contains("arm=C inferred=0.249"));
    }
}
