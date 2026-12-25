use aether_undertow::exchange::{Material, Past, State};

fn close(u: f64, v: f64) {
    assert!((u - v).abs() < 2e-13, "{u:e} vs {v:e}");
}

#[test]
fn the_generator_keeps_the_lost_stream_in_the_material() {
    let input = State {
        a: 0.7,
        b: -0.2,
        g: 0.4,
    };
    for u in [0., 0.125, 0.5, 1., 4., 16.] {
        let m = Material::new(u).unwrap();
        for c in [0., 0.25, 0.75, 1.] {
            let first = m.advance(input, c, 1.25);
            let last = m.advance(first, c, 2.);
            let full = m.advance(input, c, 3.25);
            close(first.energy(), input.energy());
            close(u * first.a + first.g, u * input.a + input.g);
            close(last.a, full.a);
            close(last.b, full.b);
            close(last.g, full.g);
            let back = m.advance(last, c, -3.25);
            close(back.a, input.a);
            close(back.b, input.b);
            close(back.g, input.g);
        }
    }
    assert!(Material::new(f64::NAN).is_err());
    assert!(Material::new(-0.01).is_err());
    assert!(Material::new(17.).is_err());
}

#[test]
fn the_first_minimum_is_a_double_zero_only_at_the_critical_coupling() {
    let m = Material::critical();
    let t = m.trough();
    close(t, 4.072761926220943);
    close(m.coupling(), 0.46608328462971255);
    close(m.cold_light(t), 0.);
    for dt in [-0.001, 0.001] {
        assert!(m.cold_light(t + dt) > 1e-7);
    }
    for u in [0., 0.25, m.coupling() - 1e-5, m.coupling() + 1e-5, 0.5, 2.] {
        let v = Material::new(u).unwrap();
        let cut = v.cut(Past::Cold, v.trough(), 32);
        assert_eq!(cut.light < 0., u < m.coupling());
        close(cut.flux, 0.);
        close(cut.light, v.cold_light(v.trough()));
    }
}

#[test]
fn different_preparations_can_agree_in_each_moving_direction() {
    for m in [
        Material::new(0.25).unwrap(),
        Material::critical(),
        Material::new(0.5).unwrap(),
    ] {
        for j in 0..=512 {
            let c = j as f64 / 512.;
            let v = m.launch(c, Past::Prepared);
            close(v.energy(), 1.);
            let a = m.advance(State::COLD, c, m.trough());
            let b = m.advance(v, c, m.trough());
            close(a.a, b.a);
            close(a.b, b.b);
            close(a.g, -b.g);
            let future_a = m.advance(a, c, m.trough());
            let future_b = m.advance(b, c, m.trough());
            close(future_a.a - future_b.a, 2. * a.g.powi(2));
        }
    }
}

#[test]
fn the_difference_of_later_amplitudes_counts_the_local_energy_twice() {
    let m = Material::critical();
    let t = m.trough();
    let r = m.coupling().powi(2);
    let share = r * (3. + r) / (2. * (1. + r));
    let mut future = [0.; 2];
    for (i, p) in [Past::Cold, Past::Prepared].into_iter().enumerate() {
        let start = m.cut(p, 0., 64);
        let cut = m.cut(p, t, 64);
        let later = m.cut(p, 2. * t, 64);
        close(start.light, if i == 0 { 1. } else { 1. - 2. * share });
        if i == 1 {
            assert!(start.local > 0.55 && cut.local_gap > 1.5);
        }
        close(cut.stream_gap, 0.);
        close(cut.density_gap, 0.);
        close(cut.local, share);
        close(cut.light, 0.);
        close(cut.flux, 0.);
        for v in [&start, &cut, &later] {
            close(v.light.powi(2) + v.variance + v.odd + v.local, 1.);
            close(
                v.standing,
                if i == 0 { r / (1. + r) } else { -r / (1. + r) },
            );
            close(v.total, 1.);
        }
        future[i] = later.light;
    }
    close(future[0], r);
    close(future[1], -2. * r / (1. + r));
    close(future[0] - future[1], 2. * share);
}

// No trigonometric propagator or trough date enters this integration.
fn integrate(mut y: State, c: f64, u: f64, age: f64) -> State {
    let rhs = |q: State| State {
        a: -c * q.b,
        b: c * (q.a - u * q.g),
        g: c * u * q.b,
    };
    let step = |q: State, k: State, h: f64| State {
        a: q.a + h * k.a,
        b: q.b + h * k.b,
        g: q.g + h * k.g,
    };
    let dt = age / 512.;
    for _ in 0..512 {
        let a = rhs(y);
        let b = rhs(step(y, a, dt / 2.));
        let d = rhs(step(y, b, dt / 2.));
        let e = rhs(step(y, d, dt));
        for (v, n) in [(a, 1.), (b, 2.), (d, 2.), (e, 1.)] {
            y = step(y, v, dt * n / 6.);
        }
    }
    y
}

#[test]
fn a_local_differential_solve_uses_only_the_start_and_the_elapsed_time() {
    let m = Material::critical();
    for p in [Past::Cold, Past::Prepared] {
        for c in [0., 0.01, 0.25, 0.7, 1.] {
            let initial = m.launch(c, p);
            for t in [0.6, m.trough(), 2. * m.trough()] {
                let exact = m.advance(initial, c, t);
                let actual = integrate(initial, c, m.coupling(), t);
                for d in [exact.a - actual.a, exact.b - actual.b, exact.g - actual.g] {
                    assert!(d.abs() < 8e-9);
                }
            }
        }
    }
}

// Ask for one more scalar at the cut. This calculation uses the
// instantaneous generator and a separate composite Simpson rule.
#[test]
fn which_one_extra_reading_breaks_the_tie() {
    let m = Material::critical();
    let k = m.coupling();
    let q = k * k;
    const N: usize = 2048;
    for past in [Past::Cold, Past::Prepared] {
        let mut local = 0.;
        let mut curvature = 0.;
        for j in 0..=N {
            let c = j as f64 / N as f64;
            let w = if j == 0 || j == N {
                1.
            } else if j % 2 == 1 {
                4.
            } else {
                2.
            };
            let v = m.advance(m.launch(c, past), c, m.trough());
            local += w * v.g;
            curvature -= w * c * c * (v.a - k * v.g);
        }
        let norm = 3. * N as f64;
        let cut = m.cut(past, m.trough(), 64);
        close(cut.signed_local, local / norm);
        close(cut.curvature, curvature / norm);
        let z = m.trough() * (1. + q).sqrt();
        let rate = q * (q * q - 1.) / (2. * z * (1. + q).powf(1.5));
        close(
            cut.local_rate,
            if past == Past::Cold { rate } else { -rate },
        );
        let prepared = past == Past::Prepared;
        close(local / norm, if prepared { -k } else { k });
        close(
            curvature / norm,
            if prepared {
                q * (1. / 3. - q) / (1. + q)
            } else {
                q
            },
        );
    }
}
