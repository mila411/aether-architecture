#![forbid(unsafe_code)]

use aether_selvage::{
    arc::{overlap, wind},
    solver::{Curve, Sampling},
    Pair,
};

#[test]
fn the_same_undated_positions_can_reverse_the_dark_answer() {
    for (id, gain, expected, dark) in [("moving", 0.36, 0.25, -0.25), ("replay", 5. / 3., 0., 0.25)]
    {
        let v = Curve {
            scale: Pair(gain, 1.),
            ..Curve::default()
        }
        .expose(id, 0.25)
        .unwrap();
        assert!((wind(&v).unwrap().drift - dark).abs() < 0.0001);
        let q = overlap(&v).unwrap();
        assert!(q.accepted() && (q.median - expected).abs() < 1e-6);
        assert!(q.low <= q.median && q.median <= q.high);
        assert!(q.samples > 500 && q.high - q.low < 1e-7);
    }
}

#[test]
fn unequal_light_and_gaps_preserve_a_reading_but_a_dark_tail_alone_cannot() {
    let camera = Curve {
        scale: Pair(0.36, 1.),
        sampling: Sampling::Gaps,
        ..Curve::default()
    };
    for (id, expected) in [("ramp", 0.25), ("twin", 0.)] {
        let q = overlap(&camera.expose(id, 0.25).unwrap()).unwrap();
        assert!(q.accepted() && (q.median - expected).abs() < 1e-6);
    }
    assert!(overlap(&camera.expose("crossed", 0.25).unwrap()).is_none());
    let v = Curve::default().expose("moving", 0.25).unwrap();
    let tail = &v[v.len() - 90..];
    assert!(wind(tail).is_some());
    assert!(overlap(tail).is_none());
    assert!(overlap(&v[..8]).is_none());
}

#[test]
fn a_recovered_speed_can_be_admissible_when_the_apparent_one_is_not() {
    let camera = Curve {
        scale: Pair(8., 0.125),
        ..Curve::default()
    };
    for (rig, expected) in [("moving", 0.25), ("twin", 0.)] {
        let mut movie = camera.expose(rig, 0.25).unwrap();
        for view in &mut movie {
            // The bend is outside the experiment. Together the two
            // marks supply one constant longitudinal ratio of 512.
            assert!(view.stretch.0 < 32.);
            *view = view.graduated(8., 32.).unwrap();
        }
        assert!(wind(&movie).is_none());
        let q = overlap(&movie).unwrap();
        assert!(q.accepted() && (q.median - expected).abs() < 1e-6);
    }
}

#[test]
fn agreement_inside_the_bright_arc_cannot_certify_the_ruler() {
    let v = Curve::default().expose("replay", 0.25).unwrap();
    let read = |knee| {
        let graduated: Vec<_> = v.iter().map(|p| p.graduated(1.1, knee).unwrap()).collect();
        overlap(&graduated).unwrap()
    };
    assert!(overlap(&v).unwrap().median.abs() < 1e-6);
    let spread = read(0.001);
    assert!(!spread.accepted() && spread.high - spread.low > 0.02);
    let false_alarm = read(0.002);
    assert!(false_alarm.accepted() && (false_alarm.median - 0.024132).abs() < 1e-5);
    for (gain, knee) in [(0., 1.), (1., -1.), (f64::NAN, 1.), (1., f64::INFINITY)] {
        assert!(v[0].graduated(gain, knee).is_err());
    }
}
