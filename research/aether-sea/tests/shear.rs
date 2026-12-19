//! Live, small-mesh tests of stress, its work, and its transport.
use aether_sea::{prepare, Axes, Law, Result, Sea, Shear, Turn, BYTES};

const S: Shear = Shear {
    density: 0.25,
    rigidity: 1.,
    tau: 1.5,
    axes: Axes::All,
    thinning: Some(0.002),
};

fn law(s: Shear) -> Law {
    Law::default().conservative().with_shear(s)
}

fn excited(s: Shear) -> Result<Sea> {
    Sea::new([8, 7], 0.5, law(s), |i, j| {
        let mut c = prepare::Seed {
            field: [0.3 * (i as f64).sin(), 0.1],
            rate: [0., 0.4],
            tilt: 0.04,
        }
        .turn();
        c.p[3] = if i == 0 && j == 0 { 0.2 } else { 0. };
        c
    })
}

#[test]
fn edge_state_is_physical_and_sufficient_for_restart() -> Result {
    for (axes, extra) in [
        (Axes::Light, 16),
        (Axes::Surface, 32),
        (Axes::All, 80),
        (Axes::Split, 80),
    ] {
        let mut a = excited(Shear { axes, ..S })?;
        assert_eq!(a.budget().shear, 0.);
        assert!(a.advance(8, 0.02)? > 0.);
        let before = a.budget();
        assert!(before.shear > 0.);
        let bytes = a.freeze();
        assert_eq!(bytes.len(), 8 * 7 * (BYTES + extra));
        let load = |raw: &[u8]| Sea::thaw(a.shape(), a.spacing(), a.law(), raw);
        let mut b = load(&bytes)?;
        assert_eq!(a, b);
        let mut invalid = bytes.clone();
        invalid[BYTES..BYTES + 8].copy_from_slice(&f64::NAN.to_le_bytes());
        assert!(load(&invalid).is_err());
        assert!(load(&bytes[1..]).is_err());
        let mut released = b.clone();
        assert_eq!(released.release_shear(), before.shear);
        assert_eq!(released.samples(), a.samples());
        assert_eq!(released.budget().shear, 0.);
        assert!((released.budget().energy + before.shear - before.energy).abs() < 1e-13);
        a.advance(6, 0.02)?;
        b.advance(6, 0.02)?;
        released.advance(6, 0.02)?;
        assert_eq!(a.freeze(), b.freeze());
        assert_ne!(a.samples(), released.samples());
    }
    Ok(())
}

#[test]
fn doubling_inertia_and_stiffness_together_scales_work_but_cannot_change_motion() -> Result {
    let mut a = excited(S)?;
    let mut b = excited(Shear {
        density: 2. * S.density,
        rigidity: 2. * S.rigidity,
        ..S
    })?;
    let qa = a.advance(9, 0.02)?;
    let qb = b.advance(9, 0.02)?;
    assert_eq!(a.freeze(), b.freeze());
    assert_eq!(2. * qa, qb);
    let (a, b) = (a.budget(), b.budget());
    assert_eq!(2. * a.shear, b.shear);
    assert_eq!(2. * a.energy, b.energy);
    assert_eq!(2. * a.momentum[0], b.momentum[0]);
    assert_eq!(2. * a.spin, b.spin);
    Ok(())
}

#[test]
fn heat_and_state_energy_converge_without_a_velocity_drag() -> Result {
    for thinning in [None, Some(0.002), Some(2e-6)] {
        let mut old = f64::INFINITY;
        for n in [20, 40, 80] {
            let mut w = excited(Shear { thinning, ..S })?;
            let start = w.budget().energy;
            let q = w.advance(n, 0.5 / n as f64)?;
            assert!(q > 0.);
            let error = (w.budget().energy + q - start).abs() / start;
            assert!(error < 0.36 * old, "nonconvergent heat {error} vs {old}");
            old = error;
        }
        assert!(old < 5e-5);
    }
    Ok(())
}

#[test]
fn zero_strain_never_heats_a_homogeneous_rotation() -> Result {
    let c = prepare::Seed {
        field: [0.42, 0.],
        rate: [0., 0.7],
        tilt: 0.,
    }
    .turn();
    let mut w = Sea::new([6, 5], 0.5, law(S), |_, _| c)?;
    assert_eq!(w.advance(40, 0.04)?, 0.);
    assert_eq!(w.budget().shear, 0.);
    assert_eq!(w.outflow(0, 0), Some([0., 0.]));
    assert_eq!(w.outflow(6, 0), None);
    Ok(())
}

#[test]
fn flux_is_the_rate_of_energy_transfer_across_a_cut() -> Result {
    // A weak plane disturbance with practically frozen relaxation.
    // The external half of the slab is initially empty. Compare the
    // integrated power at both cuts with the actual energy now there.
    let s = Shear {
        thinning: None,
        tau: 1e8,
        ..S
    };
    let mut w = Sea::new([32, 3], 0.5, law(s), |i, _| {
        let mut c = Turn::default();
        c.p[3] = if i == 16 { 1e-6 } else { 0. };
        c
    })?;
    let total = w.budget().energy;
    let (mut transfer, mut prev) = (0., 0.);
    for _ in 0..400 {
        w.step(0.005)?;
        let rate = 3. * (w.outflow(19, 0).unwrap()[0] - w.outflow(12, 0).unwrap()[0]);
        transfer += 0.0025 * (prev + rate);
        prev = rate;
    }
    let mut outside = 0.;
    for i in (0..=12).chain(20..32) {
        let sample = w.at(i, 0).unwrap();
        outside += 0.5 * s.density * 0.5f64.powi(2) * sample.p[3].powi(2);
        for j in [(i + 31) % 32, i] {
            let r = w.at((j + 1) % 32, 0).unwrap().n[3]
                - w.at(j, 0).unwrap().n[3]
                - w.relaxed_edges()[j][0][3];
            outside += 0.25 * s.rigidity * r * r;
        }
    }
    assert!(transfer > 0.3 * total);
    assert!((3. * outside - transfer).abs() < 5e-4 * total);
    Ok(())
}

#[test]
fn invalid_shear_and_unresolved_impulses_are_rejected_before_mutation() -> Result {
    for v in [0., -1., f64::NAN, f64::INFINITY] {
        for s in [
            Shear { tau: v, ..S },
            Shear { rigidity: v, ..S },
            Shear { density: v, ..S },
            Shear {
                thinning: Some(v),
                ..S
            },
        ] {
            assert!(excited(s).is_err());
        }
    }
    let k = Law {
        light: 1.,
        ..law(S)
    };
    assert!(Sea::new([3; 2], 1., k, |_, _| Turn::default()).is_err());
    for s in [
        Shear { tau: 0.01, ..S },
        Shear {
            rigidity: 1000.,
            ..S
        },
    ] {
        let mut w = excited(s)?;
        let before = w.clone();
        assert!(w.step(0.03).is_err());
        assert_eq!(before, w);
    }
    Ok(())
}
