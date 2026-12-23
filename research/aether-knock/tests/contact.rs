use aether_knock::medium::{Law, Light, Line, Rotor};

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 3e-12 * (1. + x.abs()), "{x} vs {y}")
}

#[test]
fn both_signs_of_work_and_the_invariant_odd_mode() {
    let mut signs = [false; 2];
    for g in [0., 0.125, 1.] {
        let law = Law {
            exposure: g,
            ..Law::default()
        };
        for q in [-2.3, 0., 0.1, 2.4] {
            for p in [-0.5, 0., 4.] {
                let m = Rotor { q, p };
                for r in [
                    Light::DARK,
                    Light::new(2., 2.),
                    Light::new(-2., 3.),
                    Light::new(0., 1.),
                ] {
                    let c = law.meet(m, r);
                    let d = law.meet(m, r.flip());
                    assert_eq!(d.out, c.out.flip());
                    assert_eq!(c.after, d.after);
                    close(c.out.a - c.out.b, r.a - r.b);
                    close(
                        law.energy(m) + r.energy(),
                        law.energy(c.after) + c.out.energy(),
                    );
                    if c.deposit().abs() > 1e-3 {
                        signs[usize::from(c.deposit() > 0.)] = true
                    }
                }
            }
        }
    }
    assert_eq!(signs, [true; 2]);
}

#[test]
fn free_step_respects_the_saddle_and_reverses() {
    for stiffness in [0.5, 1., 4.] {
        for subdivisions in [2, 4, 16] {
            let law = Law {
                stiffness,
                subdivisions,
                ..Law::default()
            };
            law.validate();
            for p in [-4., -1.001, 0.1, 0.99, 1.001, 2.2] {
                let m = Rotor { q: 0.1, p };
                let next = law.coast(m);
                close(law.energy(next), law.energy(m));
                let past = law.coast(Rotor { p: -next.p, ..next });
                close(past.q, m.q);
                close(past.p, -m.p);
            }
        }
    }
}

#[test]
fn a_single_ray_traverses_an_empty_line_with_the_correct_delay() {
    for n in 2..30 {
        let mut line = Line::new(n, Law::default());
        let pulse = Light::new(-3., 0.);
        for t in 0..n * 2 {
            assert_eq!(
                line.step(if t == 0 { pulse } else { Light::DARK }),
                if t == n - 2 {
                    pulse.flip()
                } else {
                    Light::DARK
                }
            );
            assert_eq!(line.bound(), 0.);
        }
        assert_eq!(line.energy(), 0.);
    }
}
#[test]
fn a_question_can_buy_a_whole_turn_and_the_light_can_outlive_it() {
    let law = Law {
        exposure: 0.125,
        ..Law::default()
    };
    let mut l = Line::new(24, law);
    let mut read = 0.;
    let mut first = None;
    let mut turn = None;
    let mut end = None;
    for t in 0..128 {
        let x = l.observe(
            if t == 0 {
                Light::new(2., 2.)
            } else {
                Light::DARK
            },
            false,
            |i, c| {
                if i != 12 {
                    assert_eq!(c.after, Rotor::default());
                    return;
                }
                if c.after.q >= std::f64::consts::TAU {
                    turn.get_or_insert(t);
                }
                if t > 11 && law.energy(c.after) < 1. {
                    end.get_or_insert(t);
                }
                if t == 11 {
                    assert_eq!(c.deposit(), 4.);
                    assert_eq!(c.out, Light::DARK);
                }
            },
        );
        if x != Light::DARK {
            first.get_or_insert(t);
        }
        read += x.energy();
        close(l.energy() + read, 4.);
    }
    assert_eq!((turn, end, first), (Some(15), Some(22), Some(23)));
}

#[test]
fn reverse_iteration_and_exchange_of_ports_commute_with_the_motion() {
    let mut a = Line::new(19, Law::default());
    let mut b = a.clone();
    let mut c = a.clone();
    let mut stored = 0.;
    for t in 0..128 {
        let x = match t {
            0 => Light::new(2.1, 0.),
            1 => Light::new(0., 1.9),
            5 => Light::new(-1., 0.),
            11 => Light::new(1., 1.),
            _ => Light::DARK,
        };
        let u = a.step(x);
        assert_eq!(u, b.observe(x, true, |_, _| {}));
        assert_eq!(u.flip(), c.step(x.flip()));
        assert_eq!(a.motion(), b.motion());
        assert_eq!(a.light(), b.light());
        assert!(a.motion().iter().eq(c.motion().iter().rev()));
        assert!(a
            .light()
            .iter()
            .copied()
            .map(Light::flip)
            .eq(c.light().iter().rev().copied()));
        stored += x.energy() - u.energy();
        close(stored, a.energy());
    }
    let old = a.energy();
    let drain = a.drain();
    close(old, a.energy() + drain);
    let work = a.replace(10, Rotor::default());
    close(old + work, a.energy() + drain);
}

#[test]
fn midpoint_on_a_long_unwrapped_turn() {
    let law = Law {
        flight: 0.75,
        subdivisions: 1,
        ..Law::default()
    };
    let m = Rotor {
        q: 131.03439861614737,
        p: 0.5989340559132873,
    };
    let next = law.coast(m);
    close(next.q - m.q, 0.4922263602797165);
    close(law.energy(m), law.energy(next));
    let prior = law.coast(Rotor { p: -next.p, ..next });
    close(prior.p, -m.p);
    close(prior.q, m.q);
}
