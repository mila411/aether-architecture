use aether_sea::{chronometer, measure::Reading, prepare, Law, Result, Sea, Turn, BYTES};
use std::f64::consts::TAU;

#[test]
fn state_is_only_the_present_orientation_and_tangent() -> Result {
    let k = prepare::luminous();
    let mut w = prepare::cloud(25, k, 0.25, 0.85)?;
    w.advance(17, 0.125)?;
    let bytes = w.freeze();
    assert_eq!(bytes.len(), 25 * 25 * BYTES);
    let mut raw = bytes.chunks_exact(8);
    for c in w.samples() {
        for v in c.n.into_iter().chain(c.p) {
            assert_eq!(raw.next().unwrap(), v.to_le_bytes());
        }
    }
    assert!(raw.next().is_none());
    let load = |b: &[u8]| Sea::thaw([25, 25], 0.6, k, b);
    let mut restored = load(&bytes)?;
    assert_eq!(w, restored);
    assert!(load(&bytes[1..]).is_err());
    let mut bad = bytes.clone();
    bad[..8].copy_from_slice(&f64::NAN.to_le_bytes());
    assert!(load(&bad).is_err());
    assert!(load(&[bytes.as_slice(), &[0]].concat()).is_err());
    w.advance(15, 0.1)?;
    restored.advance(15, 0.1)?;
    assert_eq!(w.freeze(), restored.freeze());
    Ok(())
}

#[test]
fn impossible_media_and_unresolved_steps_are_rejected() -> Result {
    for param in [0., -1., f64::INFINITY, f64::NAN] {
        assert!(Sea::new([3, 3], param, Law::default(), |_, _| Turn::default()).is_err());
    }
    assert!(Sea::new([usize::MAX, 3], 1., Law::default(), |_, _| Turn::default()).is_err());
    assert!(Sea::new(
        [6, 6],
        1.,
        Law {
            coupling: 1.,
            ..Law::default()
        },
        |_, _| Turn::default()
    )
    .is_err());
    let mut w = prepare::cloud(25, Law::default(), 0., 0.)?;
    let start = w.freeze();
    for dt in [0., -1., f64::NAN, 10.] {
        assert!(w.step(dt).is_err());
    }
    assert_eq!(w.freeze(), start);
    Ok(())
}

#[test]
fn a_cloud_has_neither_a_core_nor_light_until_it_moves() -> Result {
    for n in [25, 50] {
        let law = prepare::luminous();
        let mut w = prepare::cloud(n, law, 0.25, 0.85)?;
        assert!(w.patches().is_empty());
        assert_eq!(w.budget().wave, 0.);
        assert!(w.samples().iter().all(|c| c.n[2] == 0. && c.p[2] == 0.));
        assert!(w.advance(n, 5. / n as f64)? > 0.);
        let p = w.patches();
        assert_eq!(p.len(), 1);
        assert!(p[0].centre[0] > 0.25 && p[0].spin > 0.);
        assert!(w.budget().wave > 1e-6);
    }
    let mut dark = prepare::cloud(25, Law::default(), 0.25, 0.85)?;
    dark.advance(25, 0.2)?;
    assert_eq!(dark.patches().len(), 1);
    assert_eq!(dark.budget().wave, 0.);
    Ok(())
}

#[test]
fn deflection_and_clock_motion_respect_the_mirror_only_when_the_law_does() -> Result {
    for k in [Law::default(), prepare::luminous()] {
        let mut a = prepare::cloud(15, k, 0.1, 0.85)?;
        let mut b = Sea::new(a.shape(), a.spacing(), k, |i, j| {
            let mut c = *a.at(i, j).unwrap();
            c.p[3] = if (i, j) == (7, 7) { 0.2 } else { 0. };
            c
        })?;
        a = Sea::new(b.shape(), b.spacing(), k, |i, j| {
            let mut c = *b.at(i, j).unwrap();
            c.p[3] = -c.p[3];
            c
        })?;
        assert_eq!(a.budget().energy, b.budget().energy);
        a.advance(30, 0.1)?;
        b.advance(30, 0.1)?;
        let ma = a.patches()[0].reading;
        let mb = b.patches()[0].reading;
        assert_ne!(ma.tilt, mb.tilt);
        if k.skew == 0. {
            assert_eq!(ma.tilt, -mb.tilt);
            assert_eq!(ma.light, -mb.light);
            assert_eq!(ma.clock, mb.clock);
            assert_eq!(a.budget().energy, b.budget().energy);
        } else {
            assert!((ma.tilt.powi(2) - mb.tilt.powi(2)).abs() > 1e-9);
            assert_ne!(ma.clock, mb.clock);
        }
    }
    Ok(())
}

#[test]
fn no_site_is_a_privileged_place() -> Result {
    let mut a = prepare::cloud(19, prepare::luminous(), 0.2, 0.85)?;
    let mut b = Sea::new(a.shape(), a.spacing(), a.law(), |x, y| {
        *a.at((x + 9) % 19, (y + 9) % 19).unwrap()
    })?;
    for w in [&mut a, &mut b] {
        w.advance(30, 0.1)?;
    }
    for j in 0..19 {
        for i in 0..19 {
            assert_eq!(a.at((i + 9) % 19, (j + 9) % 19), b.at(i, j));
        }
    }
    assert_eq!(b.patches().len(), 1);
    assert!((a.patches()[0].area - b.patches()[0].area).abs() < 1e-10);
    Ok(())
}

#[test]
fn the_dial_unwraps_local_angles_and_refuses_missing_or_reversed_hands() {
    let mark = |turn: f64| {
        let (s, c) = (turn * TAU).sin_cos();
        Reading {
            clock: [c, s],
            ..Reading::default()
        }
    };
    let v = [0.48, 0.51, 0.64, 0.75, 0.96, 1.08].map(mark);
    let read = chronometer::turns(&v).unwrap();
    assert!((read.last().unwrap() - 1.08).abs() < 1e-12);
    for trace in [
        [v[0], v[0]],
        [v[1], v[0]],
        [v[0], v[3]],
        [v[0], Reading::default()],
    ] {
        assert!(chronometer::turns(&trace).is_err());
    }
    assert!(chronometer::read(&v, &v).unwrap().complete().is_none());
    assert!(chronometer::read_tilt(&v, &[])
        .unwrap()
        .complete()
        .is_none());
}
