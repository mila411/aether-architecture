#![forbid(unsafe_code)]
use aether_vestige::{field::*, reader, Light, Rotor};
fn stack() -> World {
    World::uniform(
        Bonds::stack(Wiring::Splice),
        Material {
            load: 1. / 64.,
            ..Material::default()
        },
        start(),
    )
}

#[test]
fn every_contact_agrees_even_when_the_destinations_change() {
    let mut w = stack();
    let mut plain = World::uniform(Bonds::stack(Wiring::Advance), w.material, start());
    let mut reverse = w.clone();
    for _ in 0..112 {
        w.drift();
        plain.drift();
        reverse.inspect(true, |_, _| {});
        assert_eq!(w, reverse);
        assert_eq!(w.motion(), plain.motion());
        assert_eq!(w.rays(), plain.rays());
    }
}

#[test]
fn one_world_has_three_different_kinds_of_recipient() {
    // Each copy of the experiment removes one departure, all departures
    // or a single distant motion. No change of wiring.
    for (target, donor, far, first, all) in [
        (0, 0, 12, Some(24), Some(24)),
        (2, 27, 39, None, Some(26)),
        (48, 24, 36, None, None),
    ] {
        let mut w = stack();
        let (mut catch, mut absorb, mut upstream, mut opposite) =
            (w.clone(), w.clone(), w.clone(), w.clone());
        let i = w.bonds.index(target, 0);
        let j = w.bonds.index(donor, 0);
        let across = w.bonds.index(far, WIDTH / 2);
        let mut changed = [None; 4];
        let mut codes = vec![];
        for t in 0..48 {
            let rays = w.rays()[i];
            for (k, test) in [&catch, &absorb, &upstream, &opposite]
                .into_iter()
                .enumerate()
            {
                if rays != test.rays()[i] {
                    changed[k].get_or_insert(t);
                }
            }
            if t == 24 {
                assert_ne!(rays, Light::DARK);
            }
            if let Some(f) = w.port(i) {
                codes.push((t, reader::units(f)));
            }
            let a = catch.port(i);
            let b = absorb.port(i);
            let c = upstream.port(i);
            let d = opposite.port(i);
            if t == 0 {
                catch.collect(i);
                upstream.collect(j);
            }
            absorb.collect(i);
            if t == 22 {
                opposite.replace(across, Rotor::default());
            }
            if t >= 24 {
                assert!(c.is_none() && d.is_none());
                if [39, 44].contains(&t) {
                    assert_eq!(a.is_none(), i == j);
                    assert_eq!(b.is_none(), i == j);
                }
            }
        }
        assert_eq!(changed, [first, all, Some(24), Some(35)]);
        assert_eq!(codes, [(2, -102), (39, -36), (44, -62)]);
    }
}
