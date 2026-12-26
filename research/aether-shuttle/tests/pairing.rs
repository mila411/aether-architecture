#![forbid(unsafe_code)]
use aether_shuttle::{bridge::Side, combined::GAIN, pairing::*, shuttle::*, thermal};

#[test]
fn two_linear_readers_can_share_the_wrong_order() {
    let u = 0.15625;
    let v = race(u, STROKE, FEE, 3, 512).unwrap();
    let x = v.run.end;
    let truth = x.right.shaft.first.unwrap() - x.left.shaft.first.unwrap();
    assert!(truth < -0.001);
    let [l, r] = cards(&v, 512, 1024).unwrap();
    let a = l.threshold(Side::Left, GAIN, 1.).unwrap();
    let b = r.threshold(Side::Right, GAIN, 0.).unwrap();
    assert!(u > a.linear && u > b.linear);
    for t in [a, b] {
        assert!(t.integrated > u);
        assert!((t.lag(u).unwrap() * 2. - truth).abs() < 1e-7)
    }
    assert!((a.integrated - b.integrated).abs() < 2e-8);
}
#[test]
fn neither_a_partial_record_nor_an_unlit_meter_sets_a_threshold() {
    let v = race(0.25, STROKE, FEE, 3, 128).unwrap();
    assert!(cards(&v, 512, 128).is_err());
    let [mut a, _] = cards(&v, 128, 128).unwrap();
    assert!(a.threshold(Side::Left, 1., 1.).is_none());
    a.motion.pop();
    assert!(a.threshold(Side::Left, GAIN, 1.).is_none());
    let v = race(0., STROKE, 0., 3, 128).unwrap();
    assert!(cards(&v, 128, 128).is_err());
}
#[test]
fn dark_motion_can_challenge_a_good_looking_calibration() {
    let (_, s) = thermal::observe(0., 1024, 4096, true).unwrap();
    let kept = STROKE / (STROKE + FEE);
    for (gain, bend) in [(0.9, 0.), (1., 0.005)] {
        let v = s
            .iter()
            .map(|q| thermal::Sample {
                heat: q.heat * gain,
                slide: q.slide * (1. + bend * q.slide),
                ..*q
            })
            .collect::<Vec<_>>();
        let f = thermal::calibrate(&v, kept).unwrap();
        let d = thermal::dark_check(&v, kept).unwrap();
        assert!(f.fit.accepted());
        assert_eq!((d / f.captured - 1.).abs() < 0.03, bend == 0.);
    }
}
#[test]
fn the_clock_and_heat_readers_share_only_a_local_pipe() {
    use std::process::{Command, Stdio};
    let exe = env!("CARGO_BIN_EXE_shuttle");
    let mut producer = Command::new(exe)
        .env_clear()
        .args(["history", "0.15625", "0.9", "0"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let result = Command::new(exe)
        .env_clear()
        .args(["judge", "left"])
        .stdin(producer.stdout.take().unwrap())
        .output()
        .unwrap();
    assert!(result.status.success() && producer.wait().unwrap().success());
    let s = String::from_utf8(result.stdout).unwrap();
    assert!(
        s.contains("simultaneous_if=0.15815")
            && s.contains("conditional_lag_in_round_trips=-0.00095"),
        "{s}"
    );
}

#[test]
fn even_the_local_resolution_check_can_keep_the_wrong_sign() {
    use aether_shuttle::resolution::{stable, thin, Estimate};
    let fee = 0.027487;
    let keep = STROKE / (STROKE + fee);
    let (t, v) = thermal::observe_at(0.25, 1024, 8192, true, fee).unwrap();
    let end = t.run.end;
    let [card, _] = cards(&t, 1024, 1024).unwrap();
    let fine = Estimate::read(&card, &v, keep).unwrap();
    let half = thin(&card, &v, keep).unwrap();
    assert!(stable(fine.lag(), half.lag()));
    assert!(fine.lag().unwrap() < -2e-6);
    assert!(end.right.shaft.first.unwrap() - end.left.shaft.first.unwrap() > 2e-6);
    assert!(!stable(None, half.lag()));
    assert!(!stable(Some(0.), Some(0.)));
    assert!(thin(&card, &v[1..], keep).is_none());
}
