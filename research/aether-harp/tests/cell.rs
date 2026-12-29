#![forbid(unsafe_code)]
//! Isolated cells. Prescribed drives here are analytical controls. The ring
//! experiments have to generate their own drives and pay for them.
use aether_harp::{Instrument, Pair, Spring};
use std::f64::consts::{PI, SQRT_2};

fn close(got: f64, expected: f64, tol: f64) {
    assert!(
        (got - expected).abs() <= tol,
        "got {got:.17e}, expected {expected:.17e} within {tol:.2e}"
    );
}

fn wells() -> Instrument {
    Instrument {
        spring: Spring::Wells { d: 0.25, omega: 2. },
        mu: 0.75,
        gear: 0.,
        yield_speed: 0.,
    }
}

#[test]
fn a_closed_contact_still_allows_internal_motion() {
    let h = 0.125;
    let m = Instrument {
        spring: Spring::Harmonic { omega: 2. },
        ..Instrument::default()
    };
    m.validate(h).unwrap();
    let mut x = Pair { q: 0.25, p: -0.5 };
    let initial = x;
    for u in [0., m.yield_speed, -m.yield_speed] {
        let before = x;
        let e = m.meet(&mut x, u, h).unwrap();
        assert_eq!([e.gain, e.drive, e.j, e.work], [0.; 4]);
        assert_ne!(x, before);
        close(m.density(x), m.density(initial), 1e-15);
    }
}

#[test]
fn the_gain_uses_incident_speed_and_allows_a_return() {
    let m = Instrument {
        spring: Spring::Free,
        gear: 2.,
        ..Instrument::default()
    };
    let h = 0.125;
    m.validate(h).unwrap();
    for sign in [-1., 1.] {
        let u = sign * 0.25;
        let mut x = Pair {
            q: 0.,
            p: -sign * 0.5,
        };
        let e = m.meet(&mut x, u, h).unwrap();
        assert_eq!(e.gain, 1.);
        assert!(e.drive * u > 0. && e.work < 0.);
        let skin_gain = ((u - 2. * e.j).powi(2) - u * u) / 4.;
        close(skin_gain, -e.actual, 1e-15);
        close(e.work, e.actual, 1e-15);
    }
}

#[test]
fn a_free_pair_can_give_back_all_the_energy_and_keep_displacement() {
    // This deliberately coarse Cayley angle is exactly a quarter turn.
    let m = Instrument {
        spring: Spring::Free,
        mu: 0.5,
        gear: 32.,
        yield_speed: 0.,
    };
    let h = 1. / 32.;
    m.validate(h).unwrap();
    let mut x = m.initial();
    let mut u = 1.;
    for (q, p, speed, work) in [
        (h / 2., 0.5, 0., 0.25),
        (h, 0., -1., -0.25),
        (h / 2., -0.5, 0., 0.25),
        (0., 0., 1., -0.25),
    ] {
        let e = m.meet(&mut x, u, h).unwrap();
        u -= 2. * e.j;
        assert_eq!(x, Pair { q, p });
        assert_eq!([u, e.work, e.actual], [speed, work, work]);
        assert!(!e.unresolved);
    }
}

#[test]
fn closing_the_local_feedback_changes_the_normal_frequency() {
    // With no transport, u + 2 g q is invariant. Eliminating u leaves
    // a harmonic oscillator around a shifted equilibrium.
    let h = 1. / 64.;
    for g in [-1.5, 1.5] {
        let m = Instrument {
            spring: Spring::Harmonic { omega: 1.25 },
            mu: 0.375,
            gear: g,
            yield_speed: 0.,
        };
        m.validate(h).unwrap();
        let start = Pair { q: -0.25, p: 0.125 };
        let mut x = start;
        let mut u = 0.625;
        let conserved = u + 2. * g * start.q;
        let omega = (m.omega().powi(2) + 2. * g * g / m.mu).sqrt();
        let centre = g * conserved / (m.mu * omega * omega);
        let angle = 2. * (h * omega / 2.).atan();
        let energy = m.density(x) + 0.25 * u * u;
        for k in 1..=512 {
            let e = m.meet(&mut x, u, h).unwrap();
            u -= 2. * e.j;
            let (s, c) = (k as f64 * angle).sin_cos();
            let r = start.q - centre;
            close(x.q, centre + c * r + s * start.p / (m.mu * omega), 2e-13);
            close(x.p, c * start.p - m.mu * omega * s * r, 2e-13);
            close(u + 2. * g * x.q, conserved, 2e-13);
            close(m.density(x) + 0.25 * u * u, energy, 2e-13);
        }
    }
}

#[test]
fn equal_signed_drives_can_reinforce_or_erase() {
    // For Z = p + i mu omega q, a drive D adds D/(1-i h omega/2).
    // Choose the incident speed to supply precisely that drive even
    // when the receiver is already moving.
    let h = 1. / 64.;
    let gap = 32;
    for (phase, ratio) in [(PI, 0.), (2. * PI, 4.)] {
        let theta = phase / gap as f64;
        let b = (theta / 2.).tan();
        let omega = 2. * b / h;
        let m = Instrument {
            spring: Spring::Harmonic { omega },
            mu: 0.75,
            gear: 8.,
            yield_speed: 0.,
        };
        m.validate(h).unwrap();
        let mut x = m.initial();
        let impulse = 0.25;
        let norm = impulse / (1. + b * b).sqrt();
        let mut prev_q = 0.;
        for k in 0..=gap {
            let drive = if k == 0 || k == gap { impulse } else { 0. };
            let (s, c) = ((k as f64 + 0.5) * theta).sin_cos();
            let extra = if k == gap { norm } else { 0. };
            let p = norm * c + extra * (theta / 2.).cos();
            let q = (norm * s + extra * (theta / 2.).sin()) / (m.mu * omega);
            let u = drive / (h * m.gear) + m.gear * (q - prev_q);
            let e = m.meet(&mut x, u, h).unwrap();
            close(e.drive, drive, 2e-14);
            close(x.p, p, 2e-14);
            close(x.q, q, 2e-14);
            prev_q = q;
        }
        close(m.density(x) / (norm * norm / (2. * m.mu)), ratio, 2e-13);
    }
}

#[test]
fn the_saddle_is_in_neither_well_even_for_nondyadic_spacing() {
    for d in [0.21, 0.25, 0.73] {
        let m = Instrument {
            spring: Spring::Wells { d, omega: 1. },
            ..Instrument::default()
        };
        m.validate(0.125).unwrap();
        assert_eq!(m.confined(m.initial()), -1);
        assert_eq!(m.confined(Pair::default()), 0);
        assert_eq!(m.density(Pair::default()), m.barrier().unwrap());
        assert_eq!(m.confined(Pair { q: d, p: 0. }), 1);
    }
}

#[test]
fn a_small_excess_above_the_barrier_changes_the_accessible_side() {
    let m = wells();
    let h = 1. / 64.;
    m.validate(h).unwrap();
    let threshold = m.mu * m.omega() * 0.25 / 2.;
    let top = Pair {
        p: threshold,
        ..m.initial()
    };
    assert_eq!(m.density(top), m.barrier().unwrap());
    assert_eq!(m.confined(top), 0);
    // A barely sub-barrier state is still inside the uncertainty band.
    for (eps, side) in [(8., 0), (32., -1)] {
        let x = Pair {
            p: top.p * (1. - eps * f64::EPSILON),
            ..top
        };
        assert!(m.density(x) < m.density(top));
        assert_eq!(m.confined(x), side);
    }
    for sign in [-1., 1.] {
        let mut x = top;
        x.p *= 1. + sign * 2_f64.powi(-20);
        let energy = m.density(x);
        let mut crossed = false;
        for _ in 0..1536 {
            let e = m.meet(&mut x, 0.5, h).unwrap();
            assert_eq!(e.work, 0.);
            close(m.density(x), energy, 3e-13);
            assert_eq!(m.confined(x), if sign < 0. { -1 } else { 0 });
            crossed |= x.q > 0.;
        }
        assert_eq!(crossed, sign > 0.);
    }
}

#[test]
fn detached_well_converges_to_the_separatrix_at_second_order() {
    // q = sqrt(2) d sech(omega t / sqrt(2)), from its turning point.
    let m = wells();
    let exact = SQRT_2 * 0.25 / (m.omega() / SQRT_2).cosh();
    let error = |n: usize| {
        let h = 1. / n as f64;
        m.validate(h).unwrap();
        let mut x = Pair {
            q: SQRT_2 * 0.25,
            p: 0.,
        };
        for _ in 0..n {
            m.meet(&mut x, 0., h).unwrap();
        }
        (x.q - exact).abs()
    };
    let [a, b, c] = [16, 32, 64].map(error);
    for ratio in [a / b, b / c] {
        assert!((3.9..4.1).contains(&ratio), "{a} {b} {c}");
    }
}

#[test]
fn changing_wells_can_cost_zero_net_work() {
    // Manufacture a half cosine from rest to rest. Its exact discrete
    // momentum follows from the midpoint rule for displacement.
    let m = Instrument {
        gear: 8.,
        ..wells()
    };
    let h = 1. / 64.;
    m.validate(h).unwrap();
    let angle = PI / 16.;
    let frequency = 2. * (angle / 2.).tan() / h;
    let mut x = m.initial();
    for direction in [1., -1.] {
        let (mut paid, mut returned) = (0., 0.);
        for k in 1..=16 {
            let (s, c) = (k as f64 * angle).sin_cos();
            let q = -direction * 0.25 * c;
            let p = direction * 0.25 * m.mu * frequency * s;
            let dq = q - x.q;
            let drive = p - x.p + h * (m.potential(q) - m.potential(x.q)) / dq;
            let u = drive / (h * m.gear) + m.gear * dq;
            let e = m.meet(&mut x, u, h).unwrap();
            close(x.q, q, 2e-14);
            close(x.p, p, 2e-14);
            close(e.actual, e.work, 2e-14);
            paid += e.work.max(0.);
            returned += (-e.work).max(0.);
        }
        assert_eq!(m.confined(x), direction as i32);
        assert!(paid > m.barrier().unwrap());
        close(paid, returned, 2e-13);
    }
}

#[test]
fn unresolved_work_and_invalid_roots_are_distinct() {
    let mut x = Pair { q: 0., p: 1. };
    let m = Instrument {
        spring: Spring::Free,
        gear: 2_f64.powi(-55),
        yield_speed: 0.,
        ..Instrument::default()
    };
    let e = m.meet(&mut x, 1., 0.0625).unwrap();
    assert!(e.work > 0. && e.actual == 0. && e.unresolved);
    let before = x;
    assert!(wells().meet(&mut x, f64::NAN, 0.0625).is_err());
    assert_eq!(x, before);
    assert!(m.validate(0.).is_err());
    assert!(Instrument { mu: 0., ..m }.validate(0.125).is_err());
    assert!(Instrument {
        spring: Spring::Harmonic { omega: 4.01 },
        ..m
    }
    .validate(0.125)
    .is_err());
}
