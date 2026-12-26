#![forbid(unsafe_code)]
use aether_selvage::{
    arc::{wind, View},
    experiment::CARRIAGE,
    law::{dark_twin, Material, Motion},
    solver::{coast, observe, Curve, Sampling},
    source::Source,
    Pair,
};
use std::process::{Command, Stdio};

#[test]
fn neither_source_speed_nor_a_uniform_shutter_is_needed_for_the_dark_fit() {
    for sampling in [Sampling::All, Sampling::Gaps, Sampling::Motion] {
        let camera = Curve {
            sampling,
            ..Curve::default()
        };
        for id in ["moving", "ramp", "taper", "replay", "twin"] {
            let curve = camera.expose(id, 0.25).unwrap();
            let expected = if id == "replay" || id == "twin" {
                0.
            } else {
                0.25
            };
            // On the stationary replay, a high cadence gives very
            // small extension increments compared with rounding.
            if id == "replay" && !matches!(sampling, Sampling::Motion) {
                let diagnostics = aether_selvage::arc::trial(&curve).unwrap();
                assert!(diagnostics.residual > 0.01);
                assert!(wind(&curve).is_none());
                continue;
            }
            let reading = wind(&curve).unwrap();
            assert!(
                (reading.drift - expected).abs() < 0.0003,
                "{id} {reading:?}"
            );
            assert!(reading.residual <= 0.01);
            assert!(wind(&curve[..curve.len() / 3]).is_none());
        }
        for speed in [-0.25, -0.125, 0.125] {
            let reading = wind(&camera.expose("moving", speed).unwrap()).unwrap();
            assert!((reading.drift - speed).abs() < 0.0003);
        }
    }
}

#[test]
fn a_ruler_can_stop_or_reverse_the_indicated_wind() {
    for (b, c, v) in [
        (2., 2., 0.25),
        (0.6, 1., 0.),
        (0.36, 1., -0.25),
        (1., 1.5, 1. / 19.),
    ] {
        let setup = Curve {
            scale: Pair(b, c),
            ..Curve::default()
        };
        let result = wind(&setup.expose("moving", 0.25).unwrap()).unwrap();
        assert!((result.drift - v).abs() < 0.00001);
        assert!((result.mobility - Pair(b * b, c * c)).norm2() < 1e-10);
    }
    let camera = Curve {
        scale: Pair(5. / 3., 1.),
        ..Curve::default()
    };
    assert!((wind(&camera.expose("replay", 0.25).unwrap()).unwrap().drift - 0.25).abs() < 0.0003);
}

#[test]
fn no_motion_an_early_cut_or_a_bad_scale_may_leave_no_fit() {
    let camera = Curve::default();
    assert!(wind(&camera.expose("crossed", 0.25).unwrap()).is_none());
    assert!(wind(&camera.expose("moving", 0.).unwrap()).is_none());
    assert!(wind(&camera.expose("moving", 0.375).unwrap()).is_none());
    let later = Curve {
        sampling: Sampling::Gaps,
        span: 8,
        ..camera
    };
    let a = wind(&later.expose("moving", 0.375).unwrap()).unwrap();
    assert!((a.drift - 0.375).abs() < 0.0001);
    let mut q = camera.expose("moving", 0.25).unwrap();
    for v in &mut q {
        v.stretch.0 = 0.;
    }
    assert!(wind(&q).is_none());
    assert!(View::from_values([f64::NAN; 8]).is_err());
    assert!(Curve {
        scale: Pair(0., 1.),
        ..camera
    }
    .expose("moving", 0.25)
    .is_err());
    assert!(Curve { span: 17, ..camera }.expose("moving", 0.25).is_err());
}

#[test]
fn inquiry_can_remove_the_useful_dark_arc() {
    let camera = Curve {
        sampling: Sampling::Gaps,
        span: 16,
        ..Curve::default()
    };
    let mut estimates = vec![];
    for id in ["closed", "closed-minus"] {
        let curve = camera.expose(id, 0.25).unwrap();
        let result = wind(&curve).unwrap();
        estimates.push(result.drift);
        assert!((result.drift - 0.25).abs() < 0.0001);
    }
    assert!((estimates[0] - estimates[1]).abs() < 1e-11);
    for id in ["level", "reversed", "clipped"] {
        assert!(wind(&camera.expose(id, 0.25).unwrap()).is_none());
    }
}

#[test]
fn coasting_copies_agree_even_on_the_motion_at_the_launch_supports() {
    let m = CARRIAGE;
    let q = observe(
        &Source::calibration(512, 1., 0., 0.713).unwrap(),
        m,
        4.15,
        512,
        |_| {},
    )
    .unwrap()
    .end;
    assert!(q.launch(m).0.min(q.launch(m).1) > 1.);
    let (s, start) = dark_twin(m, q.motion).unwrap();
    assert_eq!(s.drift, 0.);
    let mut a = vec![];
    coast(m, q.motion, 512, |x| a.push(x)).unwrap();
    let mut rows = a.into_iter();
    let mut different = false;
    coast(s, start, 512, |y| {
        let x = rows.next().unwrap();
        let c = x.meet(m, [Pair::ZERO; 2]).unwrap();
        let e = y.meet(s, [Pair::ZERO; 2]).unwrap();
        assert!((x.angle - y.angle).norm2() < 1e-24);
        for (i, g, l, h) in [
            (0, 1.25, m.length.0 + x.stretch.0, s.length.0 + y.stretch.0),
            (1, 0.75, m.length.1 + x.stretch.1, s.length.1 + y.stretch.1),
        ] {
            assert!((x.x[i] - y.x[i]).norm2() < 1e-24);
            assert!((c.outgoing[i] - e.outgoing[i]).norm2() < 1e-24);
            assert!((l / g - h).abs() < 1e-12);
            assert!((c.return_wave[i] * g - e.return_wave[i]).norm2() < 1e-24);
            different |= (c.return_wave[i] - e.return_wave[i]).norm2() > 1e-6;
        }
    })
    .unwrap();
    assert!(rows.next().is_none() && different);
}

#[test]
fn the_stationary_copy_must_be_subsonic_in_its_own_right() {
    let m = Material {
        drift: 0.5,
        ..CARRIAGE
    };
    let q = Motion {
        x: [Pair(2., 0.), Pair::ZERO],
        rate: Pair(1., 0.),
        ..Motion::default()
    };
    assert!(q.meet(m, [Pair::ZERO; 2]).is_ok());
    assert!(dark_twin(m, q).is_err());
}

#[test]
fn only_eight_coordinates_cross_the_pipe() {
    let exe = env!("CARGO_BIN_EXE_selvage");
    let mut emitter = Command::new(exe)
        .env_clear()
        .args(["curve", "moving", "0.25", "motion", "1024", "16", "1", "1"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let observer = Command::new(exe)
        .env_clear()
        .arg("recoil")
        .stdin(emitter.stdout.take().unwrap())
        .output()
        .unwrap();
    assert!(emitter.wait().unwrap().success() && observer.status.success());
    let answer = String::from_utf8(observer.stdout).unwrap();
    assert!(answer.contains("inferred=0.24999"));
}
