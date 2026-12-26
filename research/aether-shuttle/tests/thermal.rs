#![forbid(unsafe_code)]
use aether_shuttle::{
    shuttle::{FEE, STROKE},
    thermal::{calibrate, infer, sample, Sample},
};
const PAID: f64 = STROKE / (STROKE + FEE);
#[test]
fn the_same_angles_plus_slide_loss_separate_the_brakes() {
    let a = sample(0.25, 1024, 2048, false).unwrap();
    let b = sample(0., 1024, 2048, false).unwrap();
    assert_eq!(a.len(), 896);
    assert!(a
        .iter()
        .zip(&b)
        .all(|(s, t)| (s.angle - t.angle).abs() < 1e-11 && (s.work - t.work).abs() < 1e-11));
    for (u, p) in [(0.25, a), (0., b)] {
        let base = infer(&p, PAID).unwrap();
        assert!(base.accepted() && (base.drift - u).abs() < 0.0002);
        assert!(calibrate(&p, PAID).is_none());
        assert!(infer(&p[..400], PAID).is_none());
        let mut x = p;
        for z in &mut x {
            z.slide *= 3.7;
        }
        let r = infer(&x, PAID).unwrap();
        assert!((r.drift - base.drift).abs() < 1e-8);
        for z in &mut x {
            z.heat = 0.;
        }
        assert!(infer(&x, PAID).is_none());
    }
}
#[test]
fn a_second_brightness_can_expose_a_loss_that_passed_the_first_check() {
    let mut data = sample(0., 1024, 4096, true).unwrap();
    for z in &mut data {
        z.heat *= 0.9;
    }
    let direct = infer(&data, PAID).unwrap();
    assert!(direct.accepted() && direct.drift > 0.03);
    let c = calibrate(&data, PAID).unwrap();
    assert!(c.fit.accepted() && c.fit.drift.abs() < 0.0001 && (c.captured - 0.9).abs() < 0.0001);
}
#[test]
fn calibrating_a_bent_ruler_as_heat_can_manufacture_a_wind() {
    let mut data = sample(0., 1024, 4096, true).unwrap();
    for z in &mut data {
        z.slide *= 1. + 0.005 * z.slide;
    }
    let c = calibrate(&data, PAID).unwrap();
    assert!(c.fit.accepted() && c.fit.drift < -0.05 && c.captured < 0.85);
}
#[test]
fn unresolved_or_out_of_order_inputs_do_not_supply_a_clock() {
    let p = sample(0.25, 256, 128, false).unwrap();
    assert!(infer(&p, PAID).is_none());
    assert!(infer(&[Sample::default(); 32], PAID).is_none());
    let mut x = sample(0.25, 512, 2048, false).unwrap();
    x[2].heat = f64::NAN;
    assert!(infer(&x, PAID).is_none());
    assert!(sample(0., 256, 3, true).is_err());
}
#[test]
fn actual_streams_contain_no_right_hand_or_epoch_fields() {
    use std::process::{Command, Stdio};
    let exe = env!("CARGO_BIN_EXE_shuttle");
    let mut input = Command::new(exe)
        .env_clear()
        .args(["meter", "0", "two", "4096", "0.9", "0"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let output = Command::new(exe)
        .env_clear()
        .arg("weigh")
        .stdin(input.stdout.take().unwrap())
        .output()
        .unwrap();
    assert!(input.wait().unwrap().success() && output.status.success());
    let s = String::from_utf8(output.stdout).unwrap();
    assert!(
        s.contains("3328 samples") && s.contains("gain=0.89999"),
        "{s}"
    );
}
