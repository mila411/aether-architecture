#![forbid(unsafe_code)]
use aether_chime::{
    arm::{sounding, tuned, Arm, Light, Route},
    drive::Lamps,
    listen::{Calibration, Reader},
    Result, MARGIN, STROKE,
};
#[test]
fn six_wave_components_recover_only_the_visible_prefix() -> Result<()> {
    for n in [256, 1024] {
        let lamps = Lamps::new(n)?;
        for route in [Route::Shaft, Route::Clutch, Route::Heat, Route::Idle] {
            let mut history = vec![];
            let p = Arm { route, ..tuned() }.run(&lamps, |_, s| history.push(s))?;
            let mut reader = Reader::new(n, Calibration::default())?;
            let mut claim = None;
            let mut budget = false;
            let mut change = None;
            for (i, s) in history.iter().enumerate() {
                let r = reader.hear(s.right)?;
                if i >= 5 * n / 8 {
                    assert!((r.theta - history[i - 5 * n / 8].theta).abs() < 1e-8);
                }
                if i >= 5 * n / 4 {
                    let old = history[i - 5 * n / 4];
                    assert!((r.contact[0] - old.left.received[2]).abs() < 1e-8);
                    assert!((r.contact[1] - old.left.sent[2]).abs() < 1e-8);
                    assert!((r.removed - old.load.removed()).abs() < 1e-8);
                }
                if i >= 3 * n / 2 {
                    let old = history[i - 3 * n / 2];
                    assert!((r.aligned - old.load.removed()).abs() < 1e-8);
                    assert!((r.bill.unwrap() - old.hands.bill[0]).abs() < 1e-9);
                    assert!((r.travel.unwrap() - old.hands.bill[0]).abs() < 1e-9);
                }
                budget |= r.budget();
                if r.change() {
                    change.get_or_insert(i);
                }
                if r.necessary() {
                    claim.get_or_insert(i);
                    assert!(r.without().unwrap() < STROKE - MARGIN);
                }
            }
            assert_eq!(change.is_some(), route == Route::Clutch);
            assert_eq!(claim.is_some(), route != Route::Heat);
            assert_eq!(budget, route != Route::Heat);
            if let Some(date) = p.hands.stroke[0] {
                assert_eq!(
                    claim.unwrap() + 1,
                    (date * n as f64).ceil() as usize + 3 * n / 2
                );
            }
            if route == Route::Idle {
                assert_eq!(p.outcome(), Some(false));
            }
        }
    }
    Ok(())
}
#[test]
fn a_calibrated_device_can_go_blind() -> Result<()> {
    let n = 512;
    let lamps = Lamps::new(n)?;
    let (p, waves) = sounding().record(&lamps)?;
    let mut reader = Reader::new(
        n,
        Calibration {
            inertia: 0.001,
            drag: 0.001,
            muffler: sounding().muffler,
            ..Calibration::default()
        },
    )?;
    let i = waves
        .into_iter()
        .position(|l| reader.hear(l).is_err())
        .unwrap();
    assert!((i as f64) < p.hands.stroke[0].unwrap() * n as f64);
    Ok(())
}
#[test]
fn a_wrong_trip_can_imitate_a_clutch() -> Result<()> {
    let n = 512;
    let lamps = Lamps::new(n)?;
    let (_, waves) = tuned().record(&lamps)?;
    let mut bad = Reader::new(
        n,
        Calibration {
            right_trip: 1. + 1. / n as f64,
            ..Calibration::default()
        },
    )?;
    let mut change = false;
    for s in waves {
        let r = bad.hear(s)?;
        change |= r.change();
        assert!(!r.necessary());
        assert!(!r.budget());
    }
    assert!(change);
    assert!(Reader::new(
        n,
        Calibration {
            drag: f64::NAN,
            ..Calibration::default()
        }
    )
    .is_err());
    assert!(bad
        .hear(Light {
            received: [f64::NAN; 3],
            ..Light::default()
        })
        .is_err());
    Ok(())
}
