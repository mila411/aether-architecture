use aether_optics::{
    Dissipation, ElasticSheet, FrozenOptics, LightDrag, LightProbes, Material, Viscoplasticity,
};

fn profiles([x, y]: [usize; 2]) -> [f64; 2] {
    [
        if x == 1 { 1. } else { 0. },
        (x as f64 + 0.7 * y as f64).sin(),
    ]
}

#[test]
fn fixed_and_live_pulses_match_on_cold_heterogeneous_material() -> Result<(), &'static str> {
    for (two, flow) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut live = ElasticSheet::<2>::from_fn(7, 5, 1.2, 0.06, |x, y| {
            Material::new(1. + 0.1 * x as f64, 0.9 + 0.05 * y as f64).unwrap()
        })?
        .with_dissipation_fn(|x, y| Dissipation {
            absorption_rate: 0.1 * y as f64,
            optical_viscosity: 0.13,
            optical_relaxation_time: if !flow && x >= 3 { 0.75 } else { 0. },
            ..Default::default()
        })?
        .with_viscoplasticity(Viscoplasticity::maxwell(2.))?;
        if flow {
            live = live.with_transverse_flow(0.7)?;
        }
        if two {
            live = live.with_two_stage_integrator()?;
        }
        let mut p = LightProbes::launch_profiles(&live, [LightDrag::FULL; 2], 0.5, profiles)?;
        let mut frozen = FrozenOptics::launch(
            &live,
            |_, p| p,
            |_, m, j| m.density() / j,
            0.5,
            |q, _| profiles(q),
        )?;
        for _ in 0..80 {
            p.advance(&mut live)?;
            frozen.advance()?;
            assert_eq!(live.tick(), frozen.tick());
            for point in [[1.2, 0.6], [3., 2.], [5.9, 3.7]] {
                assert_eq!(frozen.at(point), p.at(&live, point));
            }
            assert_eq!(
                frozen.absorption_power(3, 2),
                p.absorption_power(&live, 3, 2)
            );
        }
        assert_eq!(live.balance().energy(), 0.);
    }
    Ok(())
}

#[test]
fn geometry_control_lumps_density_per_new_area_and_preserves_the_source() -> Result<(), &'static str>
{
    let mut s = ElasticSheet::<1>::uniform(5, 4, Material::REFERENCE, 0.08)?
        .with_dissipation(Dissipation::viscous(0.16))?
        .with_viscoplasticity(Viscoplasticity::maxwell(1.2))?;
    s.pluck([2., 2.], [0.2])?;
    for _ in 0..8 {
        s.advance()?;
    }
    let before = s.balance();
    let shape = s.deformation_elements().collect::<Vec<_>>();
    let mut f = FrozenOptics::launch(
        &s,
        |[x, y], _| [2. * x as f64, 3. * y as f64],
        |_, _, _| 1.5,
        0.5,
        |_, _| [1.],
    )?;
    // Area 8×9, mass 108. A constant mode has no viscous or elastic force.
    for _ in 0..20 {
        f.advance()?;
    }
    let q = f.at([7.8, 8.4]).unwrap();
    assert_eq!(q.velocity, [0.; 2]);
    assert!((q.rate[0] - 1. / 108_f64.sqrt()).abs() < 1e-14);
    assert!(f.at([8.1, 7.9]).is_none());
    assert!(f.absorption_power(5, 0).is_none());
    assert_eq!(before, s.balance());
    assert_eq!(s.tick(), 8);
    assert_eq!(shape, s.deformation_elements().collect::<Vec<_>>());
    Ok(())
}

#[test]
fn invalid_or_underresolved_prescriptions_are_rejected() -> Result<(), &'static str> {
    let s = ElasticSheet::<1>::uniform(4, 4, Material::REFERENCE, 0.08)?;
    for (x, rho) in [(-1., 1.), (0., 1.), (0.001, 1.), (1., -0.2), (1., f64::NAN)] {
        assert!(
            FrozenOptics::launch(&s, |_, [a, b]| [a * x, b], |_, _, _| rho, 1., |_, _| [1.])
                .is_err()
        );
    }
    let slow = ElasticSheet::<1>::uniform(4, 4, Material::new(100., 1.)?, 0.4)?;
    let mut cold = FrozenOptics::launch(&slow, |_, p| p, |_, m, _| m.density(), 0.5, |_, _| [1.])?;
    cold.advance()?;
    assert!(cold.absorption_power(1, 1).is_none());
    Ok(())
}

// The work into any collection of nodes should equal the change in
// their local energy plus their losses, up to time integration error.
fn budget(f: &FrozenOptics<2>, quadrant: usize) -> [[f64; 2]; 2] {
    let mut energy = [0.; 2];
    let mut change = [0.; 2];
    let member = |x, y| {
        let inside = match quadrant {
            0 => true,
            1 => x >= 3,
            2 => y >= 2,
            _ => (x >= 3 && y < 2) || (x == 1 && y == 3),
        };
        if inside {
            1.
        } else {
            0.
        }
    };
    for y in 0..5 {
        for x in 0..7 {
            let k = f.node_kinetic(x, y).unwrap();
            let p = f.absorption_power(x, y).unwrap();
            for m in 0..2 {
                energy[m] += member(x, y) * k[m];
                change[m] -= member(x, y) * p[m];
            }
        }
    }
    for flux in f.flux_elements() {
        let [x, y] = flux.cell;
        let [a, b] = flux.corner;
        let share = (member(a, b) + member(2 * x + 1 - a, b) + member(a, 2 * y + 1 - b)) / 3.;
        for m in 0..2 {
            energy[m] += share * flux.stored[m];
            change[m] -= share * flux.loss[m];
            change[m] += (member(x + 1, b) - member(x, b)) * flux.horizontal[m]
                + (member(a, y + 1) - member(a, y)) * flux.vertical[m];
            assert!(flux.loss[m] >= 0. && flux.stored[m] >= 0.);
        }
    }
    for link in f.bond_fluxes() {
        let a = member(link.from[0], link.from[1]);
        let b = member(link.to[0], link.to[1]);
        for m in 0..2 {
            energy[m] += 0.5 * (a + b) * link.stored[m];
            change[m] += (b - a) * link.power[m];
        }
    }
    [energy, change]
}

#[test]
fn signed_power_accounts_for_each_region_including_viscosity_and_relaxation(
) -> Result<(), &'static str> {
    for (flow, links) in [(false, false), (true, false), (true, true)] {
        let mut last = 1.;
        for n in [120, 240, 480, 960] {
            let dt = 4.8 / n as f64;
            let s = ElasticSheet::<1>::uniform(7, 5, Material::REFERENCE, dt)?
                .with_dissipation_fn(|x, y| Dissipation {
                    optical_viscosity: 0.09 + 0.01 * x as f64,
                    optical_relaxation_time: if !flow && (x + y) % 2 == 0 { 0.37 } else { 0. },
                    absorption_rate: if x >= 4 { 0.27 } else { 0. },
                    ..Default::default()
                })?
                .with_two_stage_integrator()?;
            let s = if flow {
                s.with_transverse_flow(1.3)?
            } else {
                s
            };
            let s = if links {
                s.with_bond_exchange(aether_optics::BondExchange {
                    mechanical: 0.2,
                    optical: 0.8,
                    cohesion: 0.0002,
                    rate: 0.1,
                    activation: 4.,
                })?
            } else {
                s
            };
            let mut f = FrozenOptics::launch_with_bonds(
                &s,
                |_, [x, y]| [1.05 * x + 0.09 * y, 0.97 * y - 0.04 * x],
                |[x, _], _, _| 0.89 + 0.07 * x as f64,
                |b| if b.cell[0] > 2 { [0., 0.7] } else { [0.4, 0.1] },
                0.5,
                |p, _| profiles(p),
            )?;
            let mut initial = [[0.; 2]; 4];
            let mut integral = [[0.; 2]; 4];
            let mut err = 0_f64;
            for k in 0..=n {
                if k > 0 {
                    f.advance()?;
                }
                for part in 0..4 {
                    let [e, p] = budget(&f, part);
                    for m in 0..2 {
                        if k == 0 {
                            initial[part][m] = e[m];
                        }
                        integral[part][m] += dt * p[m] * if k == 0 || k == n { 0.5 } else { 1. };
                        if k == n {
                            err = err.max((e[m] - initial[part][m] - integral[part][m]).abs());
                        }
                    }
                }
            }
            assert!((initial[0][0] - 0.5).abs() < 1e-14 && initial[1][0] == 0.);
            assert!(integral[1][0] > 0.02);
            println!("fixed energy flow={flow} links={links} dt={dt} error={err}");
            assert!(err < 0.31 * last);
            last = err;
        }
        assert!(last < 0.00001);
    }
    Ok(())
}
