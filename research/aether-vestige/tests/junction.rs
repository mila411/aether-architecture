#![forbid(unsafe_code)]
use aether_vestige::{field::*, junction::*, launch::Launch};
fn stack() -> World {
    let mut w = World::uniform(
        Bonds::stack(Wiring::Advance),
        Material {
            load: 1. / 16.,
            ..Material::default()
        },
        start(),
    );
    Launch::twist().reflected().at(&mut w, 0);
    w
}

#[test]
fn the_junction_uses_all_outputs_once() {
    for a in -2..=2 {
        for b in -3..=3 {
            let input = [f64::from(a), f64::from(b), -1.5, 0.25];
            let out = mix(input);
            let sum = |v: [f64; 4]| v.iter().map(|x| x * x).sum::<f64>();
            assert_eq!(sum(out), sum(input));
            assert_eq!(mix(out), input);
        }
    }
}

#[test]
fn equal_inputs_after_an_unmeasured_gap_do_not_force_the_same_work() {
    let g = material(DRAW);
    let mut w = stack();
    let mut pair = Pair::cold(g);
    let mut swapped = Pair::cold(g);
    let mut cleared = Pair::cold(g);
    let mut early = 0;
    let mut actions = vec![];
    for t in 0..=117 {
        let f = advance(&mut w);
        let [x, y] = pair.step(f.pulses).ends;
        let [l, r] = swapped.step(f.pulses).ends;
        let [u, v] = cleared.step(f.pulses).ends;
        if t == 3 {
            assert!(x.hit.rays.a < 0.);
            assert_eq!(x.hit.rays.a, -y.hit.rays.a);
        } else {
            assert_eq!(x.hit.rays, y.hit.rays);
        }
        if t < 39 {
            assert!(x.flash.is_none() && y.flash.is_none());
            assert_eq!(x.hit.after.q, -y.hit.after.q);
            assert_eq!(x.hit.after.p, -y.hit.after.p);
            assert!(g.material.law.energy(x.hit.after) < 1.);
        }
        if t == 23 {
            let cost = swapped.energy();
            swapped.exchange();
            assert_eq!(cost, swapped.energy());
            assert!(cleared.clear() > 0.);
        } else if t > 23 {
            assert_eq!(x.hit, r.hit);
            assert_eq!(y.hit, l.hit);
            assert_eq!(u.hit, v.hit);
        }
        for (side, event) in [x.flash, y.flash].into_iter().enumerate() {
            let d = stroke(event);
            if d != 0 {
                actions.push((t, side, d));
            }
            if t < 112 && event.is_some() {
                early += 1;
            }
        }
    }
    assert_eq!(early, 5);
    assert_eq!(
        actions,
        [
            (41, 0, -1),
            (47, 1, 1),
            (115, 0, 1),
            (116, 1, 1),
            (117, 0, -1),
            (117, 1, -1)
        ]
    );
}

#[test]
fn no_filter_remembers_having_fired() {
    for p in [-1, 1] {
        let costly = Some(Flash {
            port: p,
            work: 5. * PRICE,
        });
        assert_eq!(stroke(None), 0);
        assert_eq!(
            stroke(Some(Flash {
                port: p,
                work: PRICE / 2.
            })),
            0
        );
        assert_eq!(
            stroke(Some(Flash {
                port: p,
                work: PRICE
            })),
            p
        );
        assert_eq!(stroke(costly), p);
        assert_eq!(stroke(costly), p);
    }
}

#[test]
fn no_counter_is_needed_to_operate_the_rebuilt_load() {
    let mut world = stack();
    world.material.law.subdivisions = 24;
    let mut device = Instrument::new(world, second(24), SECOND_PRICE);
    let mut actions = vec![];
    for t in 0..160 {
        for (i, d) in device.step().into_iter().enumerate() {
            if d != 0 {
                actions.push((t, i, d));
            }
        }
    }
    assert_eq!(
        actions,
        [
            (40, 0, -1),
            (45, 1, 1),
            (127, 1, 1),
            (132, 1, 1),
            (137, 1, 1),
            (138, 0, -1),
            (153, 1, -1)
        ]
    );
}
