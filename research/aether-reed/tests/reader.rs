#![forbid(unsafe_code)]
use aether_reed::{
    contact::{Return, Rule},
    reader::{Notch, Strip},
    Bench, Mount,
};
use aether_shuttle::{
    bridge::Side,
    combined::GAIN,
    shuttle::{FEE, STROKE},
    thermal,
};

#[test]
fn two_agreeing_errors_with_the_exact_drift() {
    let mut b = Bench {
        drift: 0.328125,
        n: 256,
        ..Bench::default()
    };
    b.meter.reflect = 0.5;
    let r = b.run().unwrap();
    let exact = r.lag().unwrap();
    assert!(exact < -0.016);
    for i in 0..2 {
        let old = r
            .card(i, 512)
            .unwrap()
            .threshold([Side::Left, Side::Right][i], GAIN, [1., 0.][i])
            .unwrap();
        assert!(old.lag(b.drift).unwrap() > 0.003);
        let local = r.strip(i, 512).unwrap();
        let new = local.read(i).unwrap();
        assert!((new.lag(b.drift).unwrap() - exact).abs() < 1e-6);
        assert!((new.incident - local.thin().read(i).unwrap().incident).abs() < 1e-6);
        assert!(new.lag(f64::NAN).is_none());
    }
}

#[test]
fn compare_even_when_the_old_bracket_is_empty() {
    let mut b = Bench::soft(0.0095, Rule::Energy, Return::Shaft(1.));
    b.meter.reflect = 0.25;
    let r = b.run().unwrap();
    let exact = r.lag().unwrap();
    assert!(r.card(0, 1024).is_none());
    for i in 0..2 {
        let v = r.strip(i, 1024).unwrap().read(i).unwrap();
        assert!((v.lag(b.drift).unwrap() - exact).abs() < 0.001);
        assert!((v.apparent + b.drift - exact).abs() > 0.1);
        assert!(v.min_gain < 0.8 && v.max_gain > 1.);
    }
}

#[test]
fn no_measurement_through_a_dark_piece_or_an_absent_return() {
    let p = |x: f64, light: f64| Notch {
        guide: x,
        mass: x,
        area: light,
        dose: light,
    };
    let mut s = Strip {
        other_first: true,
        samples: vec![p(1., 0.), p(2., 1.), p(3., 1.), p(4., 2.)],
    };
    assert!(s.read(0).is_none());
    s.samples.remove(2);
    assert!(s.read(0).is_some());
    s.samples[1].mass = f64::NAN;
    assert!(s.read(0).is_none());
    let a = Bench::default().run().unwrap();
    assert!(a.strip(1, 512).is_none());
    assert!(a.card(2, 512).is_none());
    assert!(a.heat(usize::MAX, 0.9).is_none());
}

#[test]
fn compare_shuttle_heat_before_changing_the_flight() {
    let b = Bench {
        mount: Mount::Clamped,
        extra: true,
        n: 128,
        ..Bench::default()
    };
    let r = b.run().unwrap();
    let old = thermal::sample(b.drift, b.n, 256, true).unwrap();
    let new = r.heat(256, 1.).unwrap();
    assert_eq!(old.len(), new.len());
    assert_eq!(b.meter.kept(), STROKE / (STROKE + FEE));
    for (a, b) in old.iter().zip(&new) {
        for (x, y) in a.values().iter().zip(b.values()) {
            assert!((x - y).abs() < 2e-13);
        }
    }
}
