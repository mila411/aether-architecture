#![forbid(unsafe_code)]
//! No late return of the original light may be needed for the sequence.
//! The fixture replays only the archived optical boundary, one step at a time.
#[path = "../examples/book/input.rs"]
mod input;
use aether_harp::Reading;
use aether_reprise::{Apparatus, Event, Material, Port};
use std::path::Path;

#[test]
fn no_late_light_needed_for_either_mass() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/witness");
    let mut settings = input::read(&dir);
    settings.extend(input::read(&dir.join("reserve")));
    assert_eq!(settings.len(), 83);
    let mut count = [0; 3];
    for r in settings {
        if r.next == 0 {
            assert_eq!(r.side, [0; 4]);
            continue;
        }
        if r.base() {
            assert_eq!(r.last, 1495)
        }
        let dt = 1. / r.n as f64;
        let mut beam = Reading {
            received: vec![0.],
            ..Reading::default()
        };
        for i in 0..4 {
            let mut payments = [0.; 3];
            for (d, mass) in [0.5, 1., 2.].into_iter().enumerate() {
                let mut a = Apparatus::new(
                    r.start,
                    Material {
                        mass,
                        ..Material::default()
                    },
                    Port::Coupled,
                )
                .unwrap();
                let mut cut = None;
                let mut signs = String::new();
                let mut misses = 0;
                let mut work = Vec::new();
                for (k, plane) in r.planes.iter().enumerate().skip(1) {
                    beam.received[0] = plane[i];
                    a.absorb(&beam, r.n).unwrap();
                    a.advance(dt, false, |_, event| match event {
                        Event::Strike { received, .. } => payments[d] = received,
                        Event::Miss { .. } => misses += 1,
                        Event::Return { speed, delivered } => {
                            assert!(delivered > 0.);
                            work.push(delivered);
                            signs.push(if speed > 0. { 'P' } else { 'N' });
                        }
                        _ => (),
                    })
                    .unwrap();
                    if k == r.last {
                        cut = Some(a)
                    }
                    if k > r.last {
                        let b = cut.as_mut().unwrap();
                        b.advance(dt, false, |_, _| {}).unwrap();
                        assert_eq!(a.guide(), b.guide());
                        assert_eq!(a.pointer(), b.pointer());
                        assert_eq!(a.recipient(), b.recipient());
                    }
                }
                // The missing input mattered to the lamp.
                assert_ne!(a.axial(), cut.unwrap().axial(), "{}", r.key());
                let neg = r.side[i] < 0;
                assert!(payments[d] > 0.);
                match d {
                    0 => {
                        assert_eq!(signs, if neg { "PNP" } else { "NPN" });
                        assert_eq!(misses, 3)
                    }
                    1 => {
                        assert_eq!(signs, if neg { "P" } else { "N" });
                        assert_eq!(misses, 0)
                    }
                    _ => {
                        assert_eq!(signs, "NPN");
                        assert_eq!(misses, usize::from(neg))
                    }
                }
                for pair in work.windows(2) {
                    assert!((pair[1] / pair[0] - 1. / 9.).abs() < 1e-10)
                }
                count[d] += 1;
            }
            assert_eq!(payments[0], payments[2]);
            assert!((payments[0] / payments[1] - 8. / 9.).abs() < 1e-13);
        }
    }
    assert_eq!(count, [320; 3]);
}
