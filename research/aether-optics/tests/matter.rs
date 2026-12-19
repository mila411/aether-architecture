//! Physical and numerical controls for a homogeneous medium.
use aether_optics::matter::{Clock, Lattice, Law, Reading, Site};
use std::f64::consts::TAU;
type Result<T = ()> = std::result::Result<T, &'static str>;

fn near(a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol * (1. + a.abs().max(b.abs())),
        "{a} != {b}"
    );
}

fn evolve(space: &mut Lattice, steps: usize, dt: f64) -> Result {
    for _ in 0..steps {
        space.step(dt)?;
    }
    Ok(())
}

fn mixed() -> Result<Lattice> {
    let mut l = Lattice::new(
        11,
        0.4,
        Law {
            bond_speed: 0.83,
            light_speed: 1.2,
            coupling: 0.41,
            cohesion: 0.19,
            ..Law::default()
        },
    )?;
    l.kick(|x, y, _| {
        let a = (-(x * x + y * y)).exp();
        [a, a * x, a * y * 0.75, a * (x + y)]
    })?;
    evolve(&mut l, 10, 0.05)?;
    l.kick(|x, y, _| [0., (-((x - 0.25).powi(2) + y * y)).exp(), 0., 0.])?;
    Ok(l)
}

#[test]
fn invalid_inputs_cannot_leave_a_partial_impulse_or_step() -> Result {
    for side in [0, 1, 2, usize::MAX] {
        assert!(Lattice::new(side, 1., Law::default()).is_err());
    }
    for law in [
        Law {
            binding: 1.2,
            ..Law::default()
        },
        Law {
            cohesion: -0.1,
            ..Law::default()
        },
        Law {
            coupling: f64::NAN,
            ..Law::default()
        },
        Law {
            bond_speed: 0.,
            ..Law::default()
        },
        Law {
            light_speed: f64::INFINITY,
            ..Law::default()
        },
    ] {
        assert!(Lattice::new(5, 1., law).is_err());
    }
    let mut space = mixed()?;
    let before = space.sites().to_vec();
    assert!(space
        .kick(|x, y, _| if x > 1. && y > 1. {
            [f64::NAN; 4]
        } else {
            [1.; 4]
        })
        .is_err());
    for dt in [-0.1, 0., 1., f64::NAN, f64::INFINITY] {
        assert!(space.step(dt).is_err());
        assert_eq!(space.sites(), before);
    }
    space.kick(|x, y, _| {
        if x == 0. && y == 0. {
            [0., 1e20, 0., 0.]
        } else {
            [0.; 4]
        }
    })?;
    let huge = space.sites().to_vec();
    assert!(space.step(0.1).is_err());
    assert_eq!(space.sites(), huge);
    Ok(())
}

#[test]
fn an_empty_lattice_transmits_a_wave_but_cannot_self_seed_matter() -> Result {
    // One eigenmode on a periodic grid. For the drift-kick-drift method,
    // p_n = cos(n θ) p_0 with cos θ = 1 − dt² Ω² / 2.
    let (n, h, dt) = (17, 0.5, 0.1);
    let mut l = Lattice::new(
        n,
        h,
        Law {
            light_speed: 1.3,
            ..Law::default()
        },
    )?;
    evolve(&mut l, 4, dt)?;
    assert_eq!(l.balance().energy(), 0.);
    let k = TAU * 3. / n as f64;
    l.kick(|x, _, _| [0., 0., 0., (k * x / h).cos()])?;
    let omega = 2. * l.law().light_speed * (0.5 * k).sin() / h;
    let theta = (1. - 0.5 * (dt * omega).powi(2)).acos();
    for i in 1..=18 {
        l.step(dt)?;
        for (x, _, s) in l.samples() {
            near(s.rate, (i as f64 * theta).cos() * (k * x / h).cos(), 1e-13);
            assert_eq!(s.q, [0.; 3]);
        }
    }
    assert_eq!(l.balance().internal, 0.);
    Ok(())
}

#[test]
fn physical_time_reversal_recovers_both_fields() -> Result {
    let mut l = mixed()?;
    let old = l.sites().to_vec();
    for _ in 0..2 {
        evolve(&mut l, 60, 0.04)?;
        l.kick(|_, _, s| [-2. * s.p[0], -2. * s.p[1], -2. * s.p[2], -2. * s.rate])?;
    }
    for (s, a) in l.sites().iter().zip(old) {
        for i in 0..3 {
            near(s.q[i], a.q[i], 1e-12);
            near(s.p[i], a.p[i], 1e-12);
        }
        near(s.w, a.w, 1e-12);
        near(s.rate, a.rate, 1e-12);
    }
    Ok(())
}

#[test]
fn energy_error_squares_with_step_and_spin_is_conserved() -> Result {
    let l = mixed()?;
    let initial = l.balance();
    let error = |n| -> Result<f64> {
        let mut run = l.clone();
        let mut high = 0_f64;
        for _ in 0..n {
            run.step(2. / n as f64)?;
            let b = run.balance();
            near(b.spin, initial.spin, 1e-13);
            high = high.max((b.energy() / initial.energy() - 1.).abs());
        }
        Ok(high)
    };
    let coarse = error(32)?;
    let fine = error(64)?;
    assert!(coarse < 0.02);
    assert!((3.6..4.4).contains(&(coarse / fine)), "{coarse} {fine}");
    Ok(())
}

#[test]
fn regional_ledgers_partition_bonds_at_the_cut_and_seam() -> Result {
    let l = mixed()?;
    let b = l.balance();
    let left = l.balance_in(|x, _| x < 0.);
    let right = l.balance_in(|x, _| x >= 0.);
    for (a, c, d) in [
        (b.internal, left.internal, right.internal),
        (b.light, left.light, right.light),
        (b.spin, left.spin, right.spin),
        (b.momentum[0], left.momentum[0], right.momentum[0]),
        (b.momentum[1], left.momentum[1], right.momentum[1]),
    ] {
        near(a, c + d, 1e-13);
    }
    Ok(())
}

#[test]
fn the_marks_follow_the_current_that_accounts_for_local_spin_change() -> Result {
    let mut l = mixed()?;
    let (h, n, dt) = (l.spacing(), l.side(), 0.075);
    let i = n * n / 2;
    let a = l.sites()[i];
    let sample = l.read([0.; 2]).unwrap();
    let neighbours = [i - 1, i + 1, i - n, i + n].map(|j| l.sites()[j]);
    let link = |a: Site, b: Site, t: f64| {
        let x = |s: Site, k: usize| s.q[k] + t * s.p[k];
        l.law().bond_speed.powi(2) * (x(a, 1) * x(b, 0) - x(a, 0) * x(b, 1)) / h
    };
    for axis in 0..2 {
        let j = link(a, neighbours[axis * 2 + 1], 0.) - link(a, neighbours[axis * 2], 0.);
        near(sample.current[axis], 0.5 * j, 1e-13);
    }
    let net = neighbours
        .iter()
        .map(|&b| link(a, b, dt * 0.5))
        .sum::<f64>();
    l.step(dt)?;
    near(l.sites()[i].spin() - a.spin(), -dt * net / h, 1e-13);
    assert!(l.read([f64::NAN, 0.]).is_none());
    assert!(l.read([2.1, 0.]).is_none());
    assert!(Reading::default().transport(0.).is_none());
    assert!(sample.transport(sample.spin).is_none());
    Ok(())
}

#[test]
fn clock_reads_local_phase_across_a_branch_cut_and_stops_on_failure() -> Result {
    let dial = |i: f64| {
        let t = i * TAU / 12. + 2.9;
        [(1. + i) * t.cos(), (1. + i) * t.sin()]
    };
    let mut clock = Clock::start(dial(0.))?;
    for i in 1..=30 {
        near(clock.read(dial(i as f64))?, i as f64 / 12., 1e-13);
    }
    let old = clock;
    for signal in [[0.; 2], [f64::NAN, 0.], dial(29.), dial(34.)] {
        assert!(clock.read(signal).is_err());
        assert_eq!(clock, old);
    }
    Ok(())
}

fn packet(binding: f64, coupling: f64) -> Result<Lattice> {
    let mut l = Lattice::new(
        41,
        0.75,
        Law {
            binding,
            coupling,
            ..Law::default()
        },
    )?;
    for axis in [0, 1] {
        if axis == 1 {
            evolve(&mut l, 12, 0.125)?;
        }
        l.kick(|x, y, _| {
            let mut p = [0.; 4];
            p[axis] = 0.85 * (-(x * x + y * y) / (2. * 2.6_f64.powi(2))).exp();
            p
        })?;
    }
    Ok(l)
}

#[test]
fn the_bound_constrains_dilution_but_does_not_assume_one_particle() -> Result {
    let mut l = packet(0.5, 0.2)?;
    assert!(packet(0., 0.2)?.participation_limit().is_none());
    assert!(Lattice::new(9, 1., Law::default())?
        .participation_limit()
        .is_none());
    let extent = (l.side() as f64 * l.spacing()).powi(2);
    for _ in 0..6 {
        let bound = l.participation_limit().unwrap();
        let (i, j) = l.sites().iter().fold((0., 0.), |(i, j), s| {
            let size = s.amplitude2();
            (i + size, j + size * size)
        });
        let area = (l.spacing() * i).powi(2) / j;
        assert!(area < bound && bound < extent, "{area} {bound} {extent}");
        evolve(&mut l, 24, 0.125)?;
    }
    Ok(())
}

#[test]
fn light_can_leave_and_enter_the_same_dynamical_medium() -> Result {
    for g in [0., 0.45] {
        let mut dark = packet(0.5, g)?;
        let mut tipped = dark.clone();
        let mut lit = dark.clone();
        tipped.kick(|_, _, s| [0., 0., 0.15 * s.q[0], 0.])?;
        lit.kick(|x, y, _| {
            [
                0.,
                0.,
                0.,
                0.1 * (-((x + 6.).powi(2) + y * y) / 6.).exp() * (x + 6.).cos(),
            ]
        })?;
        let start = lit.balance().light;
        assert_eq!(tipped.balance().light, 0.);
        for space in [&mut dark, &mut tipped, &mut lit] {
            evolve(space, 100, 0.1)?;
        }
        assert_eq!(dark.balance().light, 0.);
        let outside = tipped.balance_in(|x, y| x * x + y * y > 36.).light;
        let taken = (lit.balance().internal - dark.balance().internal) / start;
        if g == 0. {
            assert_eq!(outside, 0.);
            assert_eq!(taken, 0.);
        } else {
            assert!(outside > 1e-4, "{outside}");
            assert!(taken > 0.01, "{taken}");
            near(taken + lit.balance().light / start, 1., 0.005);
        }
    }
    Ok(())
}

#[test]
fn sampling_a_periodic_seam_keeps_the_same_transport_velocity() -> Result {
    let l = mixed()?;
    let width = l.side() as f64 * l.spacing();
    for pos in [[0.1, 0.2], [width * 0.5, 0.1], [-0.2, -2.12]] {
        let a = l.read_periodic(pos).unwrap();
        let b = l.read_periodic([pos[0] - width, pos[1] + width]).unwrap();
        near(a.signal, b.signal, 1e-13);
        near(a.spin, b.spin, 1e-13);
        for i in 0..2 {
            near(a.current[i], b.current[i], 1e-13);
        }
    }
    Ok(())
}

#[test]
fn prescribed_state_is_checked_once_and_uses_the_sampling_coordinates() -> Result {
    for n in [4, 5] {
        let make = |x: f64, y: f64| Site {
            q: [x, y, 0.],
            p: [-y, x, 0.],
            w: 0.1 * x,
            rate: 0.2 * y,
        };
        let mut calls = 0;
        let prepared = Lattice::from_fn(n, 0.3, Law::default(), |x, y| {
            calls += 1;
            make(x, y)
        })?;
        assert_eq!(calls, n * n);
        for (x, y, s) in prepared.samples() {
            assert_eq!(s, make(x, y));
        }
    }
    assert!(Lattice::from_fn(3, 0.5, Law::default(), |x, y| Site {
        rate: if x > 0. && y > 0. { f64::NAN } else { 0. },
        ..Site::default()
    })
    .is_err());
    assert!(Lattice::from_fn(0, 1., Law::default(), |_, _| panic!("invalid grid")).is_err());
    Ok(())
}
