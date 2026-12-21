use aether_kindling::*;
fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 2e-12 * (1. + a.abs() + b.abs()),
        "{a:?} != {b:?}"
    );
}
fn hot() -> Field {
    let mut t = [AMBIENT; N];
    t[0] += 1.;
    t
}
#[test]
fn inputs_and_edges() {
    assert!(Sheet::new(Law::default(), DARK).is_err());
    for x in [-0.1, 0.50001, f64::NAN, f64::INFINITY] {
        assert!(Sheet::new(
            Law {
                exchange: x,
                ..Law::default()
            },
            hot()
        )
        .is_err());
    }
    for h in [0.001, 0.1, 1., 70.] {
        for l in [0.001, 1., 1000.] {
            for p in [0., 0.02, 0.5] {
                for r in [0., 0.75, 1.] {
                    let (a, b, w) = edge(h, l, p, r);
                    close(a + b + w, 0.);
                    assert!(w >= 0.);
                    assert!((h + a) * (l + b) >= h * l * (1. - 1e-12));
                    if h == l || r == 0. || p == 0. {
                        assert_eq!(w, 0.);
                    }
                }
            }
        }
    }
    let (a, b, q) = edge(9., 1., 0.5, 1.);
    close(9. + 2. * a, 3.);
    close(1. + 2. * b, 3.);
    close(2. * q, 4.);
}

#[test]
fn neither_uniform_heat_nor_an_empty_store_can_launch_light() {
    for law in [
        Law::default(),
        Law {
            recovery: 0.,
            ..Law::default()
        },
        Law {
            pressure: 0.,
            ..Law::default()
        },
        Law {
            exchange: 0.,
            ..Law::default()
        },
    ] {
        for t in [[AMBIENT; N], [2.; N], hot()] {
            let mut s = Sheet::new(law, t).unwrap();
            assert_eq!(s.stored(), 0.);
            if t == hot() && law.exchange * law.recovery * law.pressure > 0. {
                continue;
            }
            for _ in 0..256 {
                assert_eq!(s.step(&DARK).field, DARK);
            }
            if t != hot() {
                assert_eq!(s.temperatures(), &t);
                assert_eq!(s.available_heat(), 0.);
            }
            if t == hot() && law.pressure == 0. {
                assert!(s.stored() > 0.1);
            }
        }
    }
}

#[test]
fn absorption_erases_phase_before_the_engine() {
    let law = Law::default();
    let mut hot_copy = Sheet::new(law, hot()).unwrap();
    let mut a = Sheet::new(law, [AMBIENT; N]).unwrap();
    let mut b = a.clone();
    let mut radiated = 0.;
    for n in 0..1536 {
        let mut p = DARK;
        if n == 0 {
            p[0] = 1.;
        }
        let x = a.step(&p);
        let y = b.step(&p.map(|v| -v));
        let z = hot_copy.step(&DARK);
        assert_eq!(x.field, y.field);
        assert_eq!(y.field, z.field);
        assert_eq!(a.temperatures(), hot_copy.temperatures());
        assert_eq!(a.reserves(), b.reserves());
        radiated += energy(&x.field);
    }
    assert!(radiated > 0.5);
}

#[test]
fn thermal_and_mechanical_accounts_close_independently() {
    for law in [
        Law::default(),
        Law {
            reversed: true,
            ..Law::default()
        },
        Law {
            recovery: 1.,
            exchange: 0.5,
            loss: 0.,
            leak: 0.,
            ..Law::default()
        },
        Law {
            leak: 0.3,
            pressure: 0.4,
            ..Law::default()
        },
    ] {
        let mut s = Sheet::new(law, hot()).unwrap();
        let start = s.total();
        let mut exported = 0.;
        for n in 0..2048 {
            let (u, t, f, m, h) = (s.available(), s.heat(), s.stored(), s.motion(), s.entropy());
            let mut a = DARK;
            if n < 300 && n % 17 == 0 {
                a[(n * 7) % N] = 0.05;
            }
            let r = s.step(&a);
            let charged = r.charged.iter().sum::<f64>();
            let e = energy(&r.field);
            close(t + energy(&a) - charged + r.returned, s.heat());
            close(f + m + charged - r.returned - e, s.stored() + s.motion());
            assert!(s.entropy() >= h - 1e-11);
            assert!(s.available() + e <= u + energy(&a) + 1e-12);
            assert!(s.reserves().iter().all(|x| *x >= 0.));
            assert!(s.temperatures().iter().all(|x| *x > 0.));
            exported += e - energy(&a);
        }
        close(s.total() + exported, start);
    }
}

#[test]
fn location_is_equivariant_even_on_an_exact_tie() {
    let mut prep = hot();
    prep[N / 2] += 1.;
    let mut b = Sheet::new(Law::default(), prep).unwrap();
    prep.rotate_right(5);
    let mut c = Sheet::new(Law::default(), prep).unwrap();
    for _ in 0..640 {
        let mut r = b.step(&DARK);
        let a = c.step(&DARK);
        assert_eq!(r.field[..N / 2], r.field[N / 2..]);
        r.field.rotate_right(5);
        assert_eq!(a.field, r.field);
    }
}

#[test]
fn discharge_preserves_energy_and_increases_entropy() {
    let mut s = Sheet::new(Law::default(), hot()).unwrap();
    for _ in 0..40 {
        s.step(&DARK);
    }
    let (e, m, h) = (s.total(), s.motion(), s.entropy());
    assert!(s.stored() > 0.6);
    s.quench();
    close(e, s.total());
    assert_eq!(m, s.motion());
    assert_eq!(s.stored(), 0.);
    assert!(s.entropy() > h);
}
