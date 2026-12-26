#![forbid(unsafe_code)]
use aether_shuttle::{
    clock::{Clock, Dials},
    flight::Span,
    Pair,
};
const N: usize = 128;
fn clock(u: f64, g: f64) -> Clock {
    Clock {
        span: Span::family(1., u),
        through: g,
        ..Clock::default()
    }
}

#[test]
fn a_source_can_move_the_neighbour_only_after_a_flight() {
    let c = clock(0.25, 0.99);
    let mut saw = false;
    let r = c
        .run(N, 16., |t, l, r| {
            if t <= 1.25 {
                assert_eq!(r.dials, Dials::default());
                assert_eq!(r.speed, 0.);
            } else {
                saw |= r.speed > 0.;
            }
            if t <= 2. {
                assert_eq!(l.dials.once, 0.);
            }
            if t <= 3.25 {
                assert_eq!(r.dials.thrice, 0.);
            }
        })
        .unwrap();
    assert!(saw && r.peak < 1e-12);
}

#[test]
fn the_line_ends_lock_to_the_echo_midpoint_while_the_masses_do_not() {
    for masses in [Pair(0.5, 1.25), Pair(1., 0.5), Pair(0.75, 0.75)] {
        for u in [-0.5, -0.25, 0., 0.25, 0.5] {
            let c = Clock {
                masses,
                ..clock(u, 1.)
            };
            let r = c.run(N, 96., |_, _, _| {}).unwrap();
            let v = c.coast_speed().unwrap();
            assert!((r.left.speed - v).abs() < 1e-11 && (r.right.speed - v).abs() < 1e-11);
            assert!((r.left.dials.here - r.right.dials.here - u * v).abs() < 1e-10);
            assert!(
                (r.left.mass_position - r.right.mass_position - (1. + u + 2. * masses.1) * v).abs()
                    < 1e-10
            );
            let i = 24;
            assert!((r.ticks[1][i].age - r.ticks[0][i].age - u).abs() < 1e-8);
            assert_eq!(r.left.metered + r.right.metered, 0.);
            assert!(r.ticks[0][i].dials.compare(1.).is_none());
            assert!((r.road - 0.5 * v * v).abs() < 1e-10);
        }
    }
}

#[test]
fn every_paid_return_is_a_delayed_position_not_a_simultaneous_sample() {
    for u in [-0.25, 0.5] {
        let c = clock(u, 0.99);
        let mut positions = vec![];
        let r = c
            .run(N, 40., |_, l, r| {
                positions.push([l.dials.here, r.dials.here])
            })
            .unwrap();
        let here = |t: f64, i: usize| {
            let s = t * N as f64;
            let j = s.floor() as usize;
            let frac = s - j as f64;
            positions[j][i] * (1. - frac) + positions[j + 1][i] * frac
        };
        for i in 0..2 {
            let delay = if i == 0 { 1. - u } else { 1. + u };
            for mark in r.ticks[i].iter().skip(1) {
                let read = mark.dials.compare(c.through).unwrap();
                let past = here(mark.age - 2., i);
                let other = here(mark.age - delay, 1 - i);
                assert!((past - read.sent).abs() < 1e-11);
                assert!((other - read.remote).abs() < 1e-11);
                assert!((other - here(mark.age, 1 - i)).abs() > 0.05);
            }
        }
        assert!(r.left.metered > 0. && r.right.metered > 0.);
    }
}

#[test]
fn either_clock_can_finish_first_with_identical_records_in_each_hand() {
    let run = |u| clock(u, 0.999).run(N, 64., |_, _, _| {}).unwrap();
    let (a, b, c) = (run(-0.25), run(0.), run(0.25));
    for i in 0..2 {
        for j in 0..20 {
            let (x, y, z) = (a.ticks[i][j], b.ticks[i][j], c.ticks[i][j]);
            assert_eq!(x.dials, y.dials);
            assert_eq!(y.dials, z.dials);
            assert!((z.age - x.age - i as f64 * 0.5).abs() < 1e-13);
        }
        assert!((b.ticks[i][7].dials.compare(0.999).unwrap().fraction - 0.5).abs() < 0.001);
    }
    assert!(a.ticks[0][7].age > a.ticks[1][7].age);
    assert!(c.ticks[0][7].age < c.ticks[1][7].age);
}

#[test]
fn the_cost_of_reading_can_remove_one_fourth_mark_forever() {
    let c = clock(0.25, 0.78);
    let mut positions = Vec::new();
    let mut remainder = 0.;
    let r = c
        .run(N, 384., |time, left, right| {
            let k = positions.len();
            let Pair(ml, mr) = c.masses;
            let lagged = |steps| {
                k.checked_sub(steps)
                    .map(|i: usize| positions[i])
                    .unwrap_or(Pair::ZERO)
            };
            let x = Pair(left.mass_position, right.mass_position);
            // These two impulse accounts include the part still in flight.
            assert!(
                (x.0 + 2. * ml * left.speed - c.through * lagged(3 * N / 4).1 - 2. * ml * c.kick)
                    .abs()
                    < 1e-10
            );
            assert!((x.1 + 2. * mr * right.speed - c.through * lagged(5 * N / 4).0).abs() < 1e-10);
            if time == 256. {
                remainder = c.travel_limit().unwrap().0 - left.dials.here;
            }
            positions.push(x);
        })
        .unwrap();
    eprintln!("left travel remaining at 256 = {remainder:.4e}");
    assert!(remainder > 0. && remainder < 1e-7);
    let Pair(l, h) = c.travel_limit().unwrap();
    assert!(h < 4. && l > 4.);
    assert_eq!(r.ticks.each_ref().map(Vec::len), [4, 3]);
    assert!((l - r.left.dials.here).abs() < 1e-9 && (h - r.right.dials.here).abs() < 1e-9);
    assert!(
        (1. - r.left.friction - r.right.friction - r.left.metered - r.right.metered).abs() < 1e-10
    );
    assert_eq!(c.coast_speed().unwrap(), 0.);
    let quiet = Clock { kick: 0., ..c }.run(N, 8., |_, _, _| {}).unwrap();
    assert!(quiet.ticks.iter().all(Vec::is_empty));
}

#[test]
fn no_fractional_delay_is_silently_rounded() {
    assert!(Span::family(1., 0.234).mesh(N).is_err());
    assert!(Span::family(1., 1.).times().is_err());
    assert!(Span::family(1., f64::NAN).times().is_err());
    assert!(Span::family(0., 0.).mesh(N).is_err());
    assert!(clock(0., 1.1).run(N, 8., |_, _, _| {}).is_err());
    assert!(clock(0., 0.99).run(N, 1.1, |_, _, _| {}).is_err());
    assert!(Dials::default().compare(0.999).is_none());
}

#[test]
fn the_two_executables_exchange_only_four_local_positions() {
    use std::process::{Command, Stdio};
    let exe = env!("CARGO_BIN_EXE_shuttle");
    let marks = |side: &str, drift: &str| {
        let r = Command::new(exe)
            .env_clear()
            .args(["marks", side, drift, "0.999"])
            .output()
            .unwrap();
        assert!(r.status.success());
        let s = String::from_utf8(r.stdout).unwrap();
        assert_eq!(s.lines().count(), 8);
        assert!(s.lines().all(|l| l.split_whitespace().count() == 4));
        s
    };
    for side in ["left", "right"] {
        assert_eq!(marks(side, "-0.25"), marks(side, "0.25"));
    }
    let mut source = Command::new(exe)
        .env_clear()
        .args(["marks", "right", "0", "0.999"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let r = Command::new(exe)
        .env_clear()
        .args(["read", "0.999"])
        .stdin(source.stdout.take().unwrap())
        .output()
        .unwrap();
    assert!(source.wait().unwrap().success() && r.status.success());
    let s = String::from_utf8(r.stdout).unwrap();
    assert!(s.starts_with("mark=1.0000 unresolved"));
    assert!(s.lines().last().unwrap().contains("fraction=0.50090"));
}

#[test]
fn a_last_pitch_at_infinite_time_is_not_a_tick() {
    let c = Clock {
        masses: Pair(0.125, 1.),
        kick: 8.,
        ..clock(0., 0.)
    };
    assert_eq!(c.travel_limit().unwrap(), Pair(1., 0.));
    let r = c.run(16, 64., |_, _, _| {}).unwrap();
    assert!(r.ticks.iter().all(Vec::is_empty));
    assert!(r.uncertain[0] || r.left.dials.here < 1.);
    let real = Clock {
        masses: Pair(0.126, 1.),
        ..c
    }
    .run(16, 64., |_, _, _| {})
    .unwrap();
    assert_eq!(real.ticks[0].len(), 1);
    assert!(!real.uncertain[0]);
}
