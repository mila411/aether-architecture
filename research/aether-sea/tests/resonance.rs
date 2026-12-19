//! The only way to run the contact law here is with two anonymous values.
use aether_sea::origin::resonance::{Grain, Imprint, Law};
use aether_sea::prepare::draw;
use aether_sea::Result;

#[test]
fn cold_pairs_produce_an_exact_false_reunion() -> Result {
    // Independent preparations, no copy of an evolved grain.
    let [mut a, mut b, mut c, mut d] = [
        Grain::new(1)?,
        Grain::new(1)?,
        Grain::new(1)?,
        Grain::new(1)?,
    ];
    let law = Law::default();
    for _ in 0..50 {
        law.meet(&mut a, &mut b)?;
        law.meet(&mut c, &mut d)?;
    }
    assert_eq!(a, c);
    assert_eq!(b, d);
    assert_eq!(a.overlap(&b), a.overlap(&d));
    let mut left = a.clone();
    assert_eq!(law.meet(&mut left, &mut d)?, law.meet(&mut a, &mut b)?);
    assert_eq!(left, a);
    assert_eq!(b, d);
    Ok(())
}

#[test]
fn overlap_precedes_writing_and_relaxation_moves_only_vibration_to_heat() -> Result {
    let law = Law::default();
    let mut a = Grain::new(1)?;
    let mut b = a.clone();
    let hit = law.meet(&mut a, &mut b)?;
    assert_eq!(hit.overlap.in_phase, 0.);
    let shared = a.overlap(&b);
    assert!(shared.in_phase > 0.4);
    assert_eq!(shared.quadrature, 0.);
    let mut erased = a.clone();
    let original = a.balance();
    erased.relax();
    let after = erased.balance();
    assert!(original.vibration > 0.);
    assert_eq!(after.vibration, 0.);
    assert_eq!(original.heat + original.vibration, after.heat);
    assert_eq!(a.hand(), erased.hand());
    assert!(erased.same_optics(&a));
    assert_eq!(a.shutter(), erased.shutter());
    assert!((after.total() - original.total()).abs() < 1e-14);
    let mut stranger = b.clone();
    let faint = law.meet(&mut erased, &mut stranger)?;
    let bright = law.meet(&mut a, &mut b)?;
    assert_eq!(bright.overlap, shared);
    assert!(faint.transmission > 0. && bright.transmission > faint.transmission);
    Ok(())
}

#[test]
fn reversing_the_arguments_after_capture_reverses_only_the_signed_lag() -> Result {
    let law = Law {
        selective: false,
        threshold: 0.3,
        ..Law::default()
    };
    let mut a = Grain::new(1)?;
    let mut b = a.clone();
    let mut c = a.clone();
    law.meet(&mut a, &mut b)?;
    law.meet(&mut a, &mut c)?;
    let (mut u, mut v) = (b.clone(), a.clone());
    let mut had_lag = false;
    for _ in 0..240 {
        let m = law.meet(&mut a, &mut b)?;
        let n = law.meet(&mut u, &mut v)?;
        assert_eq!(a, v);
        assert_eq!(b, u);
        assert_eq!(m.overlap.in_phase, n.overlap.in_phase);
        assert_eq!(m.overlap.quadrature, -n.overlap.quadrature);
        had_lag |= m.overlap.quadrature.abs() > 0.01;
        assert_eq!(m.load, n.load);
        assert_eq!(m.transmission, n.transmission);
        assert_eq!(m.flashes, [n.flashes[1], n.flashes[0]]);
        assert_eq!(m.absorbed, [n.absorbed[1], n.absorbed[0]]);
    }
    assert!(had_lag);
    Ok(())
}

#[test]
fn one_world_and_its_relabelled_double_agree_at_every_offer() -> Result {
    const N: usize = 12;
    let mut seed = 19;
    let mut single = vec![Grain::new(4)?; N];
    let mut double = vec![Grain::new(4)?; 2 * N];
    let site = |k: usize| (7 * k + 5) % (2 * N);
    let mut flashes = 0;
    let law = Law::default();
    for _ in 0..6000 {
        let i = ((draw(&mut seed) + 0.5) * N as f64) as usize;
        let j = (i + 1 + ((draw(&mut seed) + 0.5) * (N - 1) as f64) as usize) % N;
        let [a, b] = single.get_disjoint_mut([i, j]).unwrap();
        let expected = law.meet(a, b)?;
        flashes += expected.flashes.iter().flatten().count();
        let flip = usize::from(draw(&mut seed) > 0.);
        // The two appointments commute, including with crossed partners.
        let first = usize::from(draw(&mut seed) > 0.);
        for side in [first, 1 - first] {
            let pair = [site(i + N * side), site(j + N * (side ^ flip))];
            let [u, v] = double.get_disjoint_mut(pair).unwrap();
            assert_eq!(law.meet(u, v)?, expected);
            assert_eq!(a, u);
            assert_eq!(b, v);
        }
    }
    assert!(flashes > 0);
    Ok(())
}

#[test]
fn finite_reserves_cover_light_rotation_and_shutter_even_when_flashes_split() -> Result {
    let mut pool = vec![Grain::new(1)?; 16];
    let mut seed = 63;
    let mut probes = [0; 16];
    let law = Law {
        gain: 1.35,
        threshold: 0.3,
        selective: false,
        ..Law::default()
    };
    for step in 0..6500 {
        let mut p = ((draw(&mut seed) + 0.5) * 16.) as usize;
        let mut q = (p + 1 + ((draw(&mut seed) + 0.5) * 15.) as usize) % 16;
        if step < 8 {
            p = step * 2;
            q = p + 1;
        }
        let [a, b] = pool.get_disjoint_mut([p, q]).unwrap();
        let before = a.balance().total() + b.balance().total();
        let m = law.meet(a, b)?;
        assert!((before - a.balance().total() - b.balance().total()).abs() < 2e-14);
        for (i, e) in [p, q].into_iter().zip(m.flashes) {
            if let Some(e) = e {
                probes[i] += usize::from(e.sent[1] > 0.);
            }
        }
        if step == 2200 {
            a.relax();
        }
    }
    assert!(probes.contains(&2));
    assert!(!probes.iter().any(|&n| n > 2));
    let mut total = 0.;
    let mut spin = 0.;
    for g in &pool {
        let b = g.balance();
        assert!(b.heat > 0. && b.reserve >= 0. && b.fuel >= 0.);
        total += b.total();
        spin += b.spin;
    }
    assert!((total - 8.).abs() < 1e-10);
    assert!(spin.abs() < 1e-12);
    Ok(())
}

#[test]
fn invalid_laws_are_atomic_and_absence_of_a_drive_is_symmetric() -> Result {
    assert!(Grain::new(0).is_err() && Grain::new(257).is_err());
    let mut a = Grain::new(1)?;
    let mut b = a.clone();
    let base = Law {
        imprint: Imprint::None,
        gain: 4.,
        threshold: 1e-10,
        selective: false,
        ..Law::default()
    };
    let mut blue = 0;
    for _ in 0..200 {
        let m = base.meet(&mut a, &mut b)?;
        blue += m
            .flashes
            .into_iter()
            .flatten()
            .filter(|e| e.sent[1] > 0.)
            .count();
        assert_eq!(m.shutter, [0., 0.]);
        assert_eq!(m.overlap.in_phase, 0.);
    }
    assert_eq!(blue, 1);
    let old = (a.clone(), b.clone());
    for bad in [
        Law {
            drive: f64::NAN,
            ..base
        },
        Law {
            retention: -0.1,
            ..base
        },
        Law {
            gain: f64::INFINITY,
            ..base
        },
        Law {
            threshold: 0.,
            ..base
        },
        Law {
            threshold: f64::NAN,
            ..base
        },
    ] {
        assert!(bad.meet(&mut a, &mut b).is_err());
        assert_eq!((&a, &b), (&old.0, &old.1));
    }
    Ok(())
}
