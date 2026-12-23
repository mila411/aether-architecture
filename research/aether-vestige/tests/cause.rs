#![forbid(unsafe_code)]
use aether_vestige::{
    field::*,
    shutter::{Delay, Shutter},
    Light, Rotor,
};

/// Include every possible scatter, even those forbidden by the current
/// motion. The first closed optical walk bounds all actual returns.
fn shortest(map: Bonds) -> usize {
    let mut next = vec![0];
    let mut visited = vec![false; map.width * map.depth];
    for step in 1..=visited.len() {
        let mut batch = vec![];
        for i in next {
            let (a, b) = map.receivers(i);
            for j in [a, b] {
                if j == 0 {
                    return step;
                }
                if !visited[j] {
                    visited[j] = true;
                    batch.push(j);
                }
            }
        }
        next = batch;
    }
    panic!("no return")
}

fn stack(wiring: Wiring) -> World {
    World::uniform(
        Bonds::stack(wiring),
        Material {
            load: 1. / 64.,
            ..Material::default()
        },
        start(),
    )
}

#[test]
fn self_influence_needs_even_hops_and_a_whole_number_of_layers() {
    for (wire, length) in [
        (Wiring::Ring, 2),
        (Wiring::Reciprocal, 2),
        (Wiring::Advance, 98),
    ] {
        assert_eq!(shortest(Bonds::stack(wire)), length);
    }
    for (depth, length) in [(1, 2), (2, 2), (3, 6), (24, 24), (25, 50), (48, 48)] {
        assert_eq!(
            shortest(Bonds {
                depth,
                ..Bonds::stack(Wiring::Advance)
            }),
            length
        );
    }
}

#[test]
fn removing_one_departure_dates_two_different_causes() {
    let mut base = stack(Wiring::Ring);
    let mut a = base.clone();
    let mut b = stack(Wiring::Advance);
    let mut other = b.clone();
    let mut first = [None; 2];
    let mut payments = vec![];
    for t in 0..=98 {
        let rays = base.rays()[0];
        assert_eq!(rays, b.rays()[0]);
        assert_eq!(base.motion()[0], b.motion()[0]);
        for (k, w) in [&a, &other].iter().enumerate() {
            if w.rays()[0] != rays {
                first[k].get_or_insert(t);
            }
        }
        let light = base.port(0);
        assert_eq!(light, b.port(0));
        let denied = a.port(0);
        let accidental = other.port(0);
        if t == 0 {
            assert_eq!(a.collect(0), other.collect(0));
        }
        if t < 98 {
            assert_eq!(light, accidental);
        }
        if (24..48).contains(&t) {
            assert_eq!(denied, None);
            if light.is_some() {
                payments.push(t);
            }
        }
    }
    assert_eq!(first, [Some(24), Some(98)]);
    assert_eq!(payments, [39, 44]);
}

#[test]
fn the_remnant_is_physical_even_when_the_return_is_foreign() {
    let mut a = stack(Wiring::Advance);
    let mut b = a.clone();
    for _ in 0..24 {
        a.drift();
        b.drift();
    }
    let cost = -b.replace(0, Rotor::default());
    assert!((0.61..0.62).contains(&cost));
    let mut n = 0;
    for _ in 24..48 {
        let r = a.rays()[0];
        assert_ne!(r, Light::DARK);
        assert_eq!(r, b.rays()[0]);
        n += usize::from(a.port(0).is_some());
        assert!(b.port(0).is_none());
    }
    assert_eq!(n, 2);
}

#[test]
fn an_absorber_needs_an_asymmetry_to_expose_the_route() {
    for delay in [Delay::Now, Delay::One] {
        for only_one in [true, false] {
            let mut a = stack(Wiring::Ring);
            let mut b = stack(Wiring::Advance);
            let mut gate = Shutter::new(
                (0..a.motion().len())
                    .map(|i| if only_one { i == 0 } else { i % WIDTH == 0 })
                    .collect(),
                delay,
                1. / 64.,
            );
            let mut second = gate.clone();
            let mut different = None;
            let mut budget = a.energy();
            for t in 0..48 {
                let mut first = None;
                let mut other = None;
                let result = gate.step(&mut a, |i, m, _| {
                    if i == 0 {
                        first = m.flash()
                    }
                });
                second.step(&mut b, |i, m, _| {
                    if i == 0 {
                        other = m.flash()
                    }
                });
                budget -= result.spent + result.collected;
                assert!((a.energy() + gate.in_flight() - budget).abs() < 1e-10);
                if first != other {
                    different.get_or_insert(t);
                }
            }
            assert_eq!(different, only_one.then_some(44));
        }
    }
}
