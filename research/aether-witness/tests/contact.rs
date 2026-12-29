#![forbid(unsafe_code)]
use aether_harp::{Lamp, Reading};
use aether_witness::{Carriage, Flyback, LampEnd, Load, Motion, Pointer, Rub, Shape, Travel};
const H: f64 = 1. / 64.;
fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 8e-14, "{x} != {y}")
}
fn total(s: [f64; 2], load: &impl Load) -> f64 {
    s[0] * s[0] + s[1] * s[1] + load.energy()
}

#[test]
fn no_input_no_pointer_no_schedule() {
    fn check(mut b: impl Load) {
        let mut pair = [0., 0.];
        for _ in 0..512 {
            let r = b.advance(&mut pair, H).unwrap();
            assert_eq!(r.heat, 0.);
            assert_eq!(r.work, [0.; 2]);
            assert!(r.throw.is_none() && r.impact.is_none())
        }
        assert_eq!(total(pair, &b), 0.)
    }
    check(Pointer::new(Shape::calibrated()).unwrap());
    check(Rub::new(1.).unwrap());
    check(Carriage::calibrated(true, false));
    check(Flyback::new(1., false).unwrap());
}

#[test]
fn first_motion_and_release_have_the_dark_solution() {
    for n in [1, 2, 4] {
        let g = Shape {
            copies: n,
            ..Shape::calibrated()
        };
        let mut p = Pointer::new(g).unwrap();
        let mut s = [0.32, 0.19];
        let [r, t] = s;
        let d = g.drive * t - g.reference * r;
        let m = f64::from(n);
        let c = 0.5 * m * (g.reference.powi(2) + g.drive.powi(2));
        let w = ((g.stiffness + c) / g.mass).sqrt();
        let before = total(s, &p);
        let mut release = false;
        let mut heat = 0.;
        for k in 1..=1024 {
            let tr = p.advance(&mut s, H).unwrap();
            if let Some(e) = tr.throw {
                close(e, d * g.lip - 0.5 * c * g.lip * g.lip);
                release = true
            }
            if p.phase == Travel::Driven {
                let x = d * (1. - (w * H * k as f64).cos()) / (g.stiffness + c);
                close(x, p.motion.x);
                close(s[0], r + 0.5 * m * g.reference * x);
                close(s[1], t - 0.5 * m * g.drive * x)
            }
            heat += tr.heat;
            close(before, total(s, &p) + heat);
            if tr.impact.is_some() {
                break;
            }
        }
        assert!(release && heat > 0. && p.landing().is_some())
    }
}

#[test]
fn rubbing_conserves_the_work_and_does_not_invent_a_floor() {
    let mut arm = Rub::new(1.).unwrap();
    let mut s = [1e-36, 0.25];
    let initial = total(s, &arm);
    let tr = arm.advance(&mut s, H).unwrap();
    assert!(s[0] > 0. && s[0] < 1e-36);
    let mut waste = tr.heat;
    let mut strict = [false; 2];
    for _ in 0..256 {
        let t = arm.advance(&mut s, H).unwrap();
        for (a, b) in strict.iter_mut().zip(t.stopped) {
            *a |= b.is_some_and(|v| v > 0.)
        }
        assert!(t.heat >= 0.);
        waste += t.heat;
        close(initial, total(s, &arm) + waste)
    }
    assert!(strict.into_iter().all(|v| v));
    assert_eq!(s.map(f64::to_bits), [0; 2]);
    assert!(arm.quiet());
    close(waste, initial)
}

#[test]
fn the_reference_can_receive_a_payment_from_the_measuring_pair() {
    let mut p = Pointer::new(Shape::calibrated()).unwrap();
    let mut s = [0.32, 0.14];
    assert_eq!(p.advance(&mut s, H).unwrap().work, [0., 0.]);
    assert_eq!(p.motion, Motion::default());
    s[1] = 0.18;
    let tr = p.advance(&mut s, H).unwrap();
    assert!(tr.work[0] < 0. && tr.work[1] > 0. && p.motion.x > 0.);
    close(tr.work[0] + tr.work[1], p.stored())
}

#[test]
fn a_spent_second_pair_cannot_keep_an_invisible_latch() {
    let mut m = LampEnd::new(
        Lamp {
            axial: -0.03,
            spin: 0.,
        },
        Rub::new(1.).unwrap(),
    );
    m.wheels.reference = 0.321;
    let pulse = |e| Reading {
        received: vec![e],
        ..Reading::default()
    };
    m.absorb(&pulse(1e-10), 64).unwrap();
    assert!(m.wheels.moving > 0.);
    for _ in 0..300 {
        m.move_for(H).unwrap();
    }
    assert_eq!(m.wheels.moving, 0.);
    m.absorb(&pulse(0.001), 64).unwrap();
    assert!(m.wheels.reference > 0. && m.wheels.moving == 0.);
}

#[test]
fn reject_invalid_preparations() {
    for v in [f64::NAN, f64::INFINITY, -1.] {
        assert!(Rub::new(v).is_err());
        assert!(Carriage::new(v, true, false).is_err());
        assert!(Pointer::new(Shape {
            mass: v,
            ..Shape::open()
        })
        .is_err());
    }
    for g in [
        Shape {
            roof: 0.01,
            ..Shape::open()
        },
        Shape {
            copies: 0,
            ..Shape::open()
        },
    ] {
        assert!(Pointer::new(g).is_err())
    }
    let mut x = LampEnd::new(
        Lamp {
            axial: -0.03125,
            spin: 0.,
        },
        Flyback::new(1., true).unwrap(),
    );
    for h in [0., -H, 0.25, f64::NAN] {
        assert!(x.move_for(h).is_err())
    }
}
