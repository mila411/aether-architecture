#![cfg(unix)]
use aether_sea::{
    prepare,
    tide::{self, Plan},
    Sea, Turn,
};
use std::{error::Error, path::Path};

const SEA: &str = env!("CARGO_BIN_EXE_sea");
type Check<T = ()> = Result<T, Box<dyn Error>>;

#[test]
fn delayed_processes_match_a_serial_audit_on_uneven_partitions() -> Check {
    let w = prepare::cloud(19, prepare::luminous(), 0.22, 0.85)?;
    let bytes = w.freeze();
    for (strips, flight) in [(2, true), (3, true), (4, false)] {
        let p = Plan {
            flight,
            ..Plan::new(strips, 2.012, 0.13)
        };
        let reference = tide::reference(&w, p)?;
        let d = tide::distributed(&w, Plan { delay: true, ..p }, Path::new(SEA))?;
        assert_eq!(reference.sea.freeze(), d.sea.freeze());
        assert_eq!(reference.logs, d.logs);
        assert_ne!(d.logs[0].bulk, d.logs[1].bulk);
        assert!(d
            .logs
            .iter()
            .all(|l| l.gap > 0 && l.faces > 0 && l.short < l.long));
        assert_ne!(bytes, d.sea.freeze());
        assert_eq!(w.freeze(), bytes);
    }
    Ok(())
}

#[test]
fn passive_readers_do_not_stop_or_modify_a_crossing() -> Check {
    // A core straddles the split. The finite-aperture reader must give
    // up, without preventing either partition from transmitting impulses.
    let w = prepare::cloud(20, prepare::luminous(), 0.2, 0.85)?;
    let plan = Plan::new(2, 3., 0.1);
    let plain = tide::distributed(&w, plan, Path::new(SEA))?;
    let read = tide::distributed(
        &w,
        Plan {
            aperture: tide::Aperture::Single,
            ..plan
        },
        Path::new(SEA),
    )?;
    assert_eq!(plain.sea.freeze(), read.sea.freeze());
    assert!(read.logs.iter().any(|s| s.lost));
    assert_eq!(read.sea.patches().len(), 1);
    Ok(())
}

#[test]
fn an_empty_partition_can_grow_a_dial_and_another_can_stay_empty() -> Check {
    let w = prepare::embryos(40, prepare::clear(), 0.2, 0.2, false)?;
    let plan = Plan {
        aperture: tide::Aperture::Single,
        ..Plan::new(2, 3., 0.1)
    };
    assert!(w.patches().is_empty());
    let read = tide::distributed(&w, plan, Path::new(SEA))?;
    let a = &read.logs[0];
    assert!(a.readings.len() > 1 && a.readings.len() < a.bulk && !a.lost);
    assert!(read.logs[1].readings.is_empty());
    assert_eq!(read.logs, tide::reference(&w, plan)?.logs);
    Ok(())
}

#[test]
fn no_initialization_or_event_can_supply_an_external_signal() -> Check {
    let w = Sea::new([7, 10], 0.4, prepare::luminous(), |_, _| Turn::default())?;
    let plan = Plan::new(3, 1.2, 0.1);
    let d = tide::distributed(&w, plan, Path::new(SEA))?;
    assert_eq!(w, d.sea);
    assert!(d.logs.iter().all(|s| s.heat == 0. && s.readings.is_empty()));
    for p in [
        Plan { strips: 0, ..plan },
        Plan { strips: 4, ..plan },
        Plan {
            span: f64::NAN,
            ..plan
        },
        Plan {
            max_step: 4.,
            ..plan
        },
    ] {
        assert!(tide::distributed(&w, p, Path::new(SEA)).is_err());
    }
    Ok(())
}

#[test]
fn more_accurate_site_motion_suppresses_spurious_stripes() -> Check {
    let w = prepare::mist(16, prepare::luminous(), 0.5, 0., 101)?;
    let plan = Plan::new(3, 3., 0.15);
    let strain = |w: &Sea| {
        let cells = w.samples();
        cells
            .iter()
            .map(|c| (c.hollow() - cells[0].hollow()).abs())
            .fold(0., f64::max)
    };
    let midpoint = tide::reference(
        &w,
        Plan {
            flight: false,
            ..plan
        },
    )?;
    let smooth = tide::reference(&w, plan)?;
    let equal = tide::reference(
        &w,
        Plan {
            variable: false,
            flight: false,
            ..plan
        },
    )?;
    assert_eq!(strain(&equal.sea), 0.);
    assert!(strain(&smooth.sea) < 0.01 * strain(&midpoint.sea));
    Ok(())
}

#[test]
fn two_local_apertures_per_strip_preserve_the_order_and_the_field() -> Check {
    let w = Sea::new([16, 16], 0.5, prepare::clear(), |i, j| {
        if i % 8 == 4 && j % 8 == 4 {
            prepare::Seed {
                field: [1.3, 0.],
                rate: [0., 0.8],
                tilt: if i < 8 { 0.1 } else { -0.1 },
            }
            .turn()
        } else {
            Turn::default()
        }
    })?;
    let p = Plan::new(2, 0.2, 0.04);
    let watch = Plan {
        aperture: tide::Aperture::Pair,
        ..p
    };
    let d = tide::distributed(&w, watch, Path::new(SEA))?;
    assert_eq!(d.sea.freeze(), tide::reference(&w, p)?.sea.freeze());
    assert_eq!(d.logs, tide::reference(&w, watch)?.logs);
    for l in d.logs {
        assert!(!l.lost);
        assert_eq!(l.readings.len(), 2 * l.bulk);
        assert!(l
            .readings
            .chunks_exact(2)
            .all(|v| v[0].tilt > 0. && v[1].tilt < 0.));
    }
    Ok(())
}

#[test]
fn the_owner_of_a_relaxing_seam_stores_its_jump_and_heat_exactly_once() -> Check {
    use aether_sea::{Axes, Law, Shear};
    for axes in [Axes::Light, Axes::Surface, Axes::All, Axes::Split] {
        let s = Shear {
            density: 0.25,
            rigidity: 2.,
            tau: 2.,
            axes,
            thinning: Some(0.002),
        };
        let k = Law::default().conservative().with_shear(s);
        let mut w = Sea::new([9, 13], 0.45, k, |x, y| {
            let mut c = prepare::Seed {
                field: [(x as f64).cos() * 0.3, (y as f64).sin() * 0.2],
                rate: [0.4, -0.1],
                tilt: 0.01,
            }
            .turn();
            c.p[3] = 0.02 * (x as f64 + 3. * y as f64).cos();
            c
        })?;
        // Start the workers after every seam already carries stress.
        w.advance(12, 0.02)?;
        let p = Plan {
            variable: false,
            flight: false,
            ..Plan::new(3, 0.5, 1. / 32.)
        };
        let mut synchronous = w.clone();
        let heat = synchronous.advance(16, 1. / 32.)?;
        let result = tide::distributed(&w, p, Path::new(SEA))?;
        let got = result.logs.iter().map(|l| l.heat).sum::<f64>();
        assert!(heat > 0. && (got - heat).abs() < 1e-11);
        for (a, b) in result.sea.samples().iter().zip(synchronous.samples()) {
            assert!(a
                .n
                .iter()
                .chain(&a.p)
                .zip(b.n.iter().chain(&b.p))
                .all(|(x, y)| (x - y).abs() < 1e-12));
        }
        for (a, b) in result
            .sea
            .relaxed_edges()
            .iter()
            .flatten()
            .flatten()
            .zip(synchronous.relaxed_edges().iter().flatten().flatten())
        {
            assert!((a - b).abs() < 1e-12);
        }
        let p = Plan::new(3, 0.51, 0.04);
        let audited = tide::reference(&w, p)?;
        let peers = tide::distributed(&w, Plan { delay: true, ..p }, Path::new(SEA))?;
        assert_eq!(audited.sea.freeze(), peers.sea.freeze());
        assert_eq!(audited.logs, peers.logs);
    }
    Ok(())
}

#[test]
fn forks_with_the_same_initial_bytes_can_disagree_about_optical_loading() -> Check {
    use aether_sea::{Axes, Law, Shear};
    let material = Shear {
        density: 0.25,
        rigidity: 4.,
        tau: 2.,
        axes: Axes::All,
        thinning: Some(2e-6),
    };
    let law = Law::default().conservative().with_shear(material);
    let w = Sea::new([12, 12], 0.5, law, |i, j| {
        if (i, j) == (3, 5) {
            let mut t = prepare::Seed {
                field: [1.3, 0.],
                rate: [0., 0.8],
                tilt: 0.,
            }
            .turn();
            t.p[3] = 1e-6;
            t
        } else {
            Turn::default()
        }
    })?;
    let split = law.with_shear(Shear {
        axes: Axes::Split,
        ..material
    });
    let other = Sea::thaw(w.shape(), w.spacing(), split, &w.freeze())?;
    assert_eq!(w.freeze(), other.freeze());
    let p = Plan::new(2, 0.12, 0.02);
    let sample = |w| -> Check<f64> {
        let a = tide::distributed(w, p, Path::new(SEA))?;
        Ok(a.sea.at(3, 6).unwrap().n[3].abs())
    };
    let shared = sample(&w)?;
    let separate = sample(&other)?;
    assert!(
        shared > 0. && separate > 100. * shared,
        "{shared} {separate}"
    );
    Ok(())
}

#[test]
fn a_reused_team_does_not_retain_any_optical_trajectory() -> Check {
    use aether_sea::continuum::{Gravity, Model, World};
    let exe = Path::new(SEA);
    assert!(tide::Team::start(1, exe).is_err());
    let mut team = tide::Team::start(2, exe)?;
    let cloud = prepare::cloud(16, prepare::luminous(), 0.18, 0.85)?;
    // Invalid input is rejected before any worker can consume it.
    assert!(team.run(&cloud, Plan::new(3, 1., 0.1)).is_err());
    let mut live = World::new(
        cloud,
        Model {
            gravity: Gravity::Contrast(0.01),
            dilation: 0.07,
            drag: 0.02,
            ..Model::default()
        },
        |_| ([0.; 2], [0.3, 0.]),
    )?;
    let mut audit = live.clone();
    for seed in 211..216 {
        let a = live.step_peers(0.04, seed, &mut team)?;
        let b = audit.step_reference(0.04, seed, 2)?;
        assert_eq!(a.heat, b.heat);
        assert_eq!(live.freeze(), audit.freeze());
    }
    // Reuse the very same workers on a different size and a different law.
    let blank = Sea::new([9, 10], 1., prepare::clear(), |_, _| Turn::default())?;
    let p = Plan::new(2, 1., 0.08);
    assert_eq!(team.run(&blank, p)?.sea, blank);
    team.finish()?;
    Ok(())
}
