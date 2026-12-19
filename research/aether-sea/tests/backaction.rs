//! Small live checks of the material. No archived data here.
use aether_sea::{
    continuity::local::{Cell, Coupling, Law, Medium},
    Result,
};

fn law() -> Law {
    Law {
        cells: 48,
        rate: 96,
        speed: 1.,
        lag: 2,
        radius: 24,
        ..Law::default()
    }
}
fn field(x: f64) -> Cell {
    Cell {
        activity: [0.5 + 0.01 * x.sin(), 0.5 + 0.01 * x.cos()],
        light: [0.5 + 0.12 * (x + 0.25).sin(), 0.5 + 0.08 * (2. * x).cos()],
        q: 0.4 + 0.1 * x.sin(),
        p: -0.3,
        ..Cell::default()
    }
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-12, "{a} differs from {b}");
}
fn same(a: &Medium, b: &Medium) {
    assert_eq!(a.law(), b.law());
    for (x, y) in a.cells().iter().zip(b.cells()) {
        close(x.p, y.p);
        close(x.q, y.q);
        close(x.stored, y.stored);
        for i in 0..2 {
            close(x.light[i], y.light[i]);
            close(x.activity[i], y.activity[i]);
        }
    }
}

#[test]
fn rays_match_literal_sums_even_after_a_nonuniform_restart() -> Result {
    for (radius, lag, coupling) in [
        (24, 0, Coupling::Both),
        (17, 1, Coupling::Neither),
        (9, 2, Coupling::Drift),
        (24, 3, Coupling::Strain),
        (1, 1, Coupling::Both),
    ] {
        let law = Law {
            radius,
            lag,
            coupling,
            ..law()
        };
        let mut a = Medium::new(law, field)?;
        let mut b = a.clone();
        let mut mask = vec![0.; law.cells];
        mask[0] = 1.;
        mask[4] = 0.37;
        mask[47] = 0.125;
        for k in 0..168 {
            if k == 11 || k == 97 {
                a.absorb(&mask)?;
                b.absorb(&mask)?;
            }
            if k == 66 {
                a.release(&mask)?;
                b.release(&mask)?;
            }
            if k == 19 || k == 106 {
                a = Medium::restore(law, a.state())?;
            }
            let input: &[f64] = if k == 46 { &mask } else { &[] };
            a.step(input)?;
            b.direct_step(input)?;
            same(&a, &b);
        }
    }
    Ok(())
}

#[test]
fn finite_support_includes_the_seam_and_delivered_light_matters() -> Result {
    let law = Law { lag: 1, ..law() };
    let mut a = Medium::new(law, field)?;
    let mut b = a.clone();
    let mut aperture = vec![0.; law.cells];
    aperture[0] = 0.4;
    b.absorb(&aperture)?;
    for age in 0..=12 {
        for (i, (a, b)) in a.cells().iter().zip(b.cells()).enumerate() {
            let distance = i.min(law.cells - i);
            if distance > age {
                assert_eq!(a, b);
            }
            if distance >= age {
                assert_eq!([a.q, a.p], [b.q, b.p]);
            }
        }
        a.step(&[])?;
        b.step(&[])?;
    }
    assert_ne!(a.cells()[12].p, b.cells()[12].p);
    assert_ne!(a.cells()[36].p, b.cells()[36].p);

    // Keep every current degree of freedom but change the samples in flight.
    let mut state = b.state();
    state.history = a.state().history;
    let mut changed = Medium::restore(law, state)?;
    assert_eq!(changed.cells(), b.cells());
    changed.step(&[])?;
    b.step(&[])?;
    assert_ne!(changed.cells()[13].p, b.cells()[13].p);
    Ok(())
}

#[test]
fn the_three_ledgers_and_a_dark_instrument() -> Result {
    let law = law();
    let mut sea = Medium::new(law, field)?;
    let initial = sea.budget();
    let mut debit = 0.;
    let mask: Vec<_> = (0..law.cells).map(|i| (i % 5) as f64 / 4.).collect();
    for step in 0..200 {
        if step % 17 == 0 {
            let before = sea.budget();
            let charges = sea.absorb(&mask)?;
            close(
                sea.budget().light + charges.iter().sum::<f64>() / law.cells as f64,
                before.light,
            );
        }
        if step == 27 {
            debit -= sea.stop();
        }
        if step % 19 == 0 {
            sea.release(&mask)?;
        }
        let exchange = sea.step(&[])?;
        assert!(exchange.heat >= 0.);
        debit += exchange.work - exchange.heat;
        let new = sea.budget();
        close(new.activity, initial.activity);
        close(new.light + new.stored, initial.light);
        close(new.mechanical, initial.mechanical + debit);
    }
    sea.absorb(&vec![1.; law.cells])?;
    sea.step(&[])?;
    assert_eq!(sea.budget().light, 0.);
    assert!(sea.absorb(&mask)?.iter().all(|&x| x == 0.));
    sea.release(&vec![1.; law.cells])?;
    close(sea.budget().light, initial.light);
    Ok(())
}

#[test]
fn an_uncoupled_absorber_leaves_the_motion_bit_identical() -> Result {
    let law = Law {
        coupling: Coupling::Neither,
        ..law()
    };
    let mut a = Medium::new(law, field)?;
    let mut b = a.clone();
    b.absorb(&vec![0.5; law.cells])?;
    for _ in 0..200 {
        a.step(&[])?;
        b.step(&[])?;
    }
    for (x, y) in a.cells().iter().zip(b.cells()) {
        assert_eq!(x.activity, y.activity);
        assert_eq!([x.q, x.p], [y.q, y.p]);
        assert_ne!(x.light, y.light);
    }
    Ok(())
}

#[test]
fn a_uniform_arc_cannot_drive_itself() -> Result {
    for radius in [1, 8, 24] {
        let uniform = Cell {
            activity: [0.5; 2],
            light: [0.5; 2],
            ..Cell::default()
        };
        let mut sea = Medium::new(Law { radius, ..law() }, |_| uniform)?;
        for _ in 0..64 {
            sea.step(&[])?;
        }
        for c in sea.cells() {
            close(c.density(), 1.);
            close(c.intensity(), 1.);
            close(c.p, 0.);
            close(c.q, 0.);
        }
    }
    Ok(())
}

#[test]
fn malformed_grids_checkpoints_and_payments_are_rejected() -> Result {
    for bad in [
        Law { cells: 0, ..law() },
        Law { rate: 1, ..law() },
        Law {
            lag: usize::MAX,
            ..law()
        },
        Law {
            radius: 25,
            ..law()
        },
        Law {
            speed: f64::NAN,
            ..law()
        },
        Law {
            diffusion: 0.,
            ..law()
        },
    ] {
        assert!(Medium::new(bad, field).is_err());
    }
    let mut sea = Medium::new(law(), field)?;
    let before = sea.state();
    let mut invalid = vec![0.; law().cells];
    invalid[47] = f64::NAN;
    assert!(sea.step(&invalid).is_err());
    assert!(sea.absorb(&invalid).is_err());
    assert!(sea.release(&[0.]).is_err());
    invalid[47] = 1.1;
    assert!(sea.absorb(&invalid).is_err());
    assert_eq!(sea.state(), before);
    let mut bad = before.clone();
    bad.history.pop_front();
    assert!(Medium::restore(law(), bad).is_err());
    let mut bad = before.clone();
    bad.history[1][1] = -0.1;
    assert!(Medium::restore(law(), bad).is_err());
    let mut bad = before;
    bad.cells[0].p = f64::INFINITY;
    assert!(Medium::restore(law(), bad).is_err());
    Ok(())
}

// With no radiant excitation the bias vanishes. The signed direction
// correlation at distance k in time is (1-relax)^k. Before any wrap,
// the measured second moment can be checked without another grid solver.
#[test]
fn neutral_motion_has_the_calibrated_finite_time_variance() -> Result {
    let law = Law {
        cells: 120,
        rate: 240,
        radius: 60,
        ..Law::default()
    };
    let mut sea = Medium::new(law, |x| Cell {
        activity: if x == 0. { [60.; 2] } else { [0.; 2] },
        ..Cell::default()
    })?;
    let h = law.dt();
    let dx = law.dx();
    let lambda = law.speed * h / dx;
    let tau = (law.diffusion - law.speed * dx * 0.5) / (h * law.speed * law.speed);
    let persistence = tau / (1. + tau);
    for t in 1..60 {
        sea.step(&[])?;
        let mut actual = 0.;
        for (i, c) in sea.cells().iter().enumerate() {
            let x = i.min(law.cells - i) as f64 * dx;
            actual += x * x * c.density() / law.cells as f64;
        }
        let pairs = (1..t)
            .map(|k| (t - k) as f64 * persistence.powi(k))
            .sum::<f64>();
        close(
            actual,
            dx * dx * (lambda * t as f64 + 2. * lambda * lambda * pairs),
        );
    }
    Ok(())
}
