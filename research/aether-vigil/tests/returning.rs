use aether_vigil::{
    circulation::{PACES, ROUTE},
    optics::TOLL,
    returning::*,
    *,
};

fn get(label: &str) -> Trial {
    Trial::cases().into_iter().find(|v| v.0 == label).unwrap().1
}

#[test]
fn replacement_and_death_can_be_identical_even_in_the_signed_guide() {
    for (pace, lag) in [("even", 10), ("stagger", 15)] {
        let a = trial(
            Trial {
                pace,
                lag,
                ..get("dead")
            },
            &mut Local,
        );
        let b = trial(
            Trial {
                pace,
                lag,
                ..get("replacement")
            },
            &mut Local,
        );
        assert_eq!(a.local.len(), 172032);
        assert!(a.local == b.local);
        assert_eq!(a.exits, 1);
        assert_eq!(b.exits, 0);
        assert!(b.b_first > a.log.first);
        assert_eq!(a.from_b, 0.);
        assert_eq!(b.returned, 0.);
        assert!(a.returned > 0. && b.from_b > 0.);
        assert_eq!(b.missed, 14);
        assert_eq!(a.triggers, 2);
        assert_eq!(a.removed, 0.);
        assert_eq!(a.returned, b.removed);
    }
}

#[test]
fn two_lights_and_no_light_can_buy_the_same_effects() {
    let a = trial(
        Trial {
            gap: 25,
            ..get("absent")
        },
        &mut Local,
    );
    let b = trial(
        Trial {
            gap: 25,
            ..get("eclipse")
        },
        &mut Local,
    );
    assert!(a.local == b.local);
    assert_eq!((a.exits, b.exits), (1, 0));
    assert_eq!((a.unsupported, b.unsupported), (6, 0));
    assert_eq!((b.overlaps, b.blackouts), (13, 13));
    assert!(b
        .events
        .iter()
        .filter(|e| e.act() && e.prompt == DARK)
        .all(|e| e.mouth == DARK && e.reference.energy() > TOLL));
}

#[test]
fn the_signed_residual_survives_actual_overlap_and_stalls() {
    for pace in PACES {
        for name in [
            "dead",
            "overlap",
            "other",
            "relic",
            "eclipse",
            "mirror",
            "strong_mirror",
        ] {
            let r = trial(Trial { pace, ..get(name) }, &mut Local);
            assert!(r.null_error < 1e-13);
            assert!(r.meter.error < 1e-9);
            for e in r.events {
                assert_eq!(e.load, e.actual);
                if e.foreign == DARK && e.prompt == DARK {
                    assert_eq!(e.load, DARK);
                }
            }
        }
    }
}

#[test]
fn neither_a_dark_mouth_nor_an_illuminated_load_proves_life() {
    let e = trial(get("eclipse"), &mut Local);
    assert_eq!(
        e.events
            .iter()
            .filter(|u| u.mouth == DARK && u.act())
            .count(),
        12
    );
    let a = trial(get("absent"), &mut Local);
    assert_eq!(a.unsupported, 14);
    assert_eq!(a.from_b, 0.);
    let h = trial(get("relic"), &mut Local);
    assert_eq!(h.after_death, 2);
    assert_eq!(h.peer_acts, 2);
    assert_eq!(h.unsupported, 0);
    assert!(trial(get("short"), &mut Local).null_error > 0.001);
}

#[test]
fn test_a_causal_reflector_separately_from_the_independent_twin() {
    let b = trial(get("replacement"), &mut Local);
    let m = trial(get("strong_mirror"), &mut Local);
    assert_eq!(m.b_source, 0.);
    assert!(m.to_b > 0. && m.peer_acts > 0);
    assert_eq!(b.to_b, 0.);
    assert!(b.b_source > 0.);
}

#[test]
fn the_wire_contains_only_ieee_fields() {
    let v = [-V, DARK, H.turn(0.123)];
    let b = bytes(&v);
    assert_eq!(b.len(), 96);
    assert_eq!(bytes(&decode(&b)), b);
    assert_eq!(A_WIDTH, 14 + ROUTE);
}
