#![forbid(unsafe_code)]
use aether_chime::{
    arm::{quiet, sounding, tuned, Arm, Route},
    drive::Lamps,
    end::End,
    Result, COST, MARGIN, STROKE,
};
#[test]
fn recover_the_silent_yoke() -> Result<()> {
    for n in [256, 1024] {
        let lamps = Lamps::new(n)?;
        let p = Arm::default().run(&lamps, |_, _| {})?;
        let old = aether_yoke::isolation::experiment("light", 1., n)?.posts;
        let a = p.hands;
        assert_eq!(a.spring_back, 0.);
        assert_eq!(a.report_back, 0.);
        assert_eq!(p.outcome(), Some(true));
        assert!((a.closure.unwrap() - old.hands[1].closure.unwrap()).abs() < 1. / n as f64);
        assert!((a.stroke[0].unwrap() - old.hands[0].stroke.unwrap()).abs() < 2. / n as f64);
        assert!((a.shaft[0] - old.hands[0].local.shaft).abs() < MARGIN);
        assert!(p.residual().abs() < 1e-11);
        assert!(lamps.reserve + lamps.energy[0] * STROKE / (STROKE + COST) < STROKE - MARGIN);
    }
    Ok(())
}
#[test]
fn the_same_motion_can_be_useful_or_wasted() -> Result<()> {
    let lamps = Lamps::new(512)?;
    for (spec, route) in [
        (quiet(), Route::Heat),
        (sounding(), Route::Idle),
        (tuned(), Route::Idle),
    ] {
        let (yes, y) = spec.record(&lamps)?;
        let (no, n) = Arm { route, ..spec }.record(&lamps)?;
        let held = Arm {
            release: false,
            ..spec
        }
        .run(&lamps, |_, _| {})?;
        assert_eq!(yes.outcome(), Some(true));
        for p in [no, held] {
            assert_eq!(p.outcome(), Some(false));
            assert!(p.hands.stroke[0].is_none() && p.residual().abs() < 1e-11);
        }
        assert!(yes.hands.closure.unwrap() < yes.hands.stroke[0].unwrap());
        assert!(yes.hands.spring_back > 0.0005 && no.hands.waste > 0.0005);
        assert_eq!(yes.load, no.load);
        assert_eq!(y.len(), 16 * lamps.mesh());
        assert_eq!(y.len(), n.len());
        assert!(y.iter().zip(&n).all(|(a, b)| a.same(*b)));
        assert_eq!(held.hands.spring_in, 0.);
        assert_eq!(held.hands.spring_read, 0.);
        assert!(held.hands.held > 0.1);
        assert!(
            (yes.hands.spring_in - yes.hands.spring_back - yes.load.removed() - yes.load.stored())
                .abs()
                < 1e-11
        );
    }
    Ok(())
}
#[test]
fn no_change_can_overtake_the_return_flight() -> Result<()> {
    let n = 512;
    let lamps = Lamps::new(n)?;
    for spec in [quiet(), sounding(), tuned()] {
        let (p, y) = spec.record(&lamps)?;
        let (q, z) = Arm {
            route: Route::Clutch,
            ..spec
        }
        .record(&lamps)?;
        let first = y.iter().zip(&z).position(|(a, b)| !a.same(*b)).unwrap();
        assert_eq!(p.hands.stroke[0], q.hands.stroke[0]);
        let release = (q.hands.stroke[0].unwrap() * n as f64).ceil() as usize;
        assert_eq!(first, release + 5 * n / 4);
        assert!(q.hands.spring_back > p.hands.spring_back);
        assert!(q.residual().abs() < 1e-11);
    }
    Ok(())
}
#[test]
fn returns_can_be_loud_without_buying_any_motion() -> Result<()> {
    let lamps = Lamps::new(256)?;
    for load in [End::Fixed, End::new(0.125, 0.25, 0.)] {
        let p = Arm { load, ..sounding() }.run(&lamps, |_, _| {})?;
        assert_eq!(p.outcome(), Some(false));
        assert_eq!(p.load.removed(), 0.);
        assert!(p.hands.spring_back > 0.01 && p.hands.spring_read > 0.01);
    }
    assert!(Lamps::new(63).is_err());
    Ok(())
}
