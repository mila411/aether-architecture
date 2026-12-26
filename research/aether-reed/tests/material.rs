#![forbid(unsafe_code)]
use aether_reed::{contact::Return, pressure::specimen, Bench, Mount};
use aether_shuttle::thermal::{calibrate, dark_check};

#[test]
fn an_optical_copy_can_reverse_the_medium_order() {
    let a = specimen(0., 0., 256).run().unwrap();
    let b = specimen(0.375, -0.1875, 256).run().unwrap();
    let c = specimen(0.375, 0., 256).run().unwrap();
    assert!(a.lag().unwrap() < -0.33 && b.lag().unwrap() > 0.039);
    assert!((b.lag().unwrap() - a.lag().unwrap() - 0.375).abs() < 1e-10);
    for side in 0..2 {
        let x = a.window(side, 256).unwrap();
        let y = b.window(side, 256).unwrap();
        assert_eq!(x.len(), 1025);
        assert_eq!(y.len(), x.len());
        for (s, t) in x.iter().flatten().zip(y.iter().flatten()) {
            assert!((s - t).abs() < 1e-11);
        }
        let fit =
            |r: &aether_reed::Run| r.pressure(side, 2048).unwrap().fit(side, 0.1, 0.5).unwrap();
        assert!(fit(&b).drift.abs() < 0.001);
        assert!((fit(&c).drift - 0.375).abs() < 0.001);
        assert!((fit(&a).drift - fit(&b).drift).abs() < 1e-7);
    }
    let heat = |r: &aether_reed::Run| r.heat(1024, 1.).unwrap().last().unwrap().heat;
    assert!((heat(&a) - heat(&b)).abs() > 0.002);
}

#[test]
fn a_second_meter_separates_the_copy_locally() {
    let b = specimen(0.375, -0.1875, 1024);
    let r = b.run().unwrap();
    let h = r.heat(8192, 0.9).unwrap();
    let fit = calibrate(&h, b.meter.kept()).unwrap();
    let dark = dark_check(&h, b.meter.kept()).unwrap();
    assert!(fit.fit.accepted() && (dark / fit.captured - 1.).abs() < 0.03);
    assert!((fit.fit.drift - b.drift).abs() < 0.0001);
}

#[test]
fn pressure_fit_declines_unseen_clock_work_in_this_specimen() {
    let mut b = Bench {
        mount: Mount::Shared,
        n: 128,
        ..Bench::default()
    };
    b.meter.outlet = Return::Hold;
    b.meter.reflect = 0.5;
    let r = b.run().unwrap();
    for i in 0..2 {
        let p = r.pressure(i, 1024).unwrap();
        assert!(p.fit(i, 1., 1.).is_none());
    }
    b.post.skew = 2.;
    b.clock = b.post;
    assert!(b.run().is_err());
}
