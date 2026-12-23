use aether_knock::{
    aperture::ports,
    closed::{observe, Episode, Ring},
    medium::{Law, Light, Rotor},
};
use std::f64::consts::FRAC_PI_2;

fn seed() -> Rotor {
    Rotor {
        q: FRAC_PI_2,
        p: -2.,
    }
}
fn material() -> Law {
    Law {
        exposure: 0.125,
        ..Law::default()
    }
}
#[test]
fn a_sewn_port_agrees_with_a_direct_cyclic_update_at_every_contact() {
    for n in [8, 9, 24, 25] {
        let law = material();
        let mut ring = Ring::new(n, law, seed());
        let mut rotors = vec![Rotor::default(); n];
        let mut rays = vec![Light::DARK; n];
        rotors[0] = seed();
        for _ in 0..130 {
            let events: Vec<_> = rotors
                .iter()
                .zip(&rays)
                .map(|(&m, &z)| law.meet(m, z))
                .collect();
            let mut visited = vec![false; n];
            let (s, e) = ring.step(false, |i, c| {
                assert!(!visited[i]);
                visited[i] = true;
                assert_eq!(c, events[i]);
            });
            assert_eq!(e, 0.);
            assert_eq!(s.sent, events[0].out);
            assert_eq!(s.got, rays[0]);
            assert!(visited.into_iter().all(|x| x));
            for i in 0..n {
                rotors[i] = events[i].after;
                rays[i] = Light::new(events[(i + n - 1) % n].out.a, events[(i + 1) % n].out.b);
            }
            assert_eq!(ring.origin(), rotors[0]);
            assert_eq!(ring.rest(), &rotors[1..]);
            assert!((ring.energy() - 4.5).abs() < 2e-11);
        }
    }
}
#[test]
fn a_second_turn_forms_after_the_original_episode_is_gone() {
    for subdivisions in [1, 4, 16] {
        let l = Law {
            subdivisions,
            ..material()
        };
        let s = observe(24, l, seed(), false, 128, |_, _, _, _| {});
        assert_eq!(
            [
                s.origin.complete,
                s.origin.finish,
                s.witness.entry,
                s.witness.complete,
                s.first_return,
                s.witness.finish,
                s.coded
            ],
            [4, 10, 15, 22, 24, 27, 35].map(Some)
        );
        assert_eq!((s.other, s.ties, s.other_count), (Some(12), 1, 1));
        assert!(s.error < 1e-12 && s.residual < 1e-12);
        let cut = observe(24, l, seed(), true, 128, |_, _, _, _| {});
        assert_eq!(cut.first_paid, None);
        assert_eq!(cut.other, None);
        assert!(cut.dump > 0.);
        assert!((cut.end + cut.dump - 4.5).abs() < 1e-11);
    }
}

#[test]
fn each_erase_preserves_all_light_and_removes_a_later_full_turn() {
    for here in [false, true] {
        for there in [false, true] {
            let l = material();
            let mut r = Ring::new(24, l, seed());
            let mut next = Episode::default();
            let mut lost = 0.;
            for t in 0..128 {
                r.step(false, |i, c| {
                    if i == 0 && t >= 24 {
                        next.see(l, t, c)
                    }
                });
                let before = r.flying();
                if t == 22 && there {
                    lost += r.remove(12);
                }
                if t == 23 && here {
                    lost += r.forget_origin();
                }
                assert_eq!(r.flying(), before);
                assert!((r.energy() + lost - 4.5).abs() < 1e-11);
            }
            assert_eq!(next.complete, if !here && !there { Some(43) } else { None });
        }
    }
}
#[test]
fn the_first_signal_can_precede_the_completion_that_changes_a_later_one() {
    let mut r = Ring::new(24, material(), seed());
    let mut a = None;
    let mut b = None;
    for t in 0..36 {
        let (s, _) = r.step(false, |_, _| {});
        if t == 12 {
            let mut changed = r.clone();
            assert!(changed.take_departure(12) > 0.);
            a = Some(changed);
        } else if let Some(l) = &mut a {
            let (other, _) = l.step(false, |_, _| {});
            if t <= 24 {
                assert_eq!(ports(other.got) == ports(s.got), t < 24);
            }
        }
        if t == 22 {
            let mut changed = r.clone();
            assert!(changed.remove(12) > 1.);
            b = Some(changed);
        } else if let Some(l) = &mut b {
            let (other, _) = l.step(false, |_, _| {});
            assert_eq!(ports(other.got) == ports(s.got), t < 35);
        }
    }
}
