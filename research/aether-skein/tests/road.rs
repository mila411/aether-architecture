#![forbid(unsafe_code)]
use aether_skein::{balance, cases, optical, Chamber, Fibre, Result, Setup, A, B, C};

fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 3e-10 * (1. + a.abs() + b.abs()),
        "{a:.14} versus {b:.14}"
    );
}

#[test]
fn insulated_coupon_under_strain_and_under_load() -> Result<()> {
    let h = 1. / 128.;
    let z = 2.;
    let f = Fibre::fixed_rate();
    let x = h * f.rate;
    let mut e = 1.;
    let mut q = 0.;
    for _ in 0..512 {
        let t = f.coupon(e, q, 0., h, z)?;
        assert!(t.heat > 0.);
        close(t.work, 0.);
        close(t.elastic + t.flow, e);
        q += t.heat;
        e = t.elastic;
    }
    close(e, ((1. - x) / (1. + x)).powi(512));
    close(q + z * 0.5 * e.powi(2), z * 0.5);
    // Impose just enough extra travel to restore the same loaded state.
    let mut heat = 0.;
    let hot = Fibre::default();
    for _ in 0..24 {
        let r = h * hot.mobility(heat);
        let travel = 2. * r / (1. - r);
        let t = hot.coupon(1., heat, travel, h, z)?;
        close(t.elastic, 1.);
        close(t.heat, t.work);
        close(t.flow, travel);
        heat += t.heat;
    }
    assert!(hot.mobility(heat) > hot.rate);
    Ok(())
}
#[test]
fn cold_grid_replays_every_port_of_temper() -> Result<()> {
    let kick = optical()?;
    for setup in [
        balance::prepare(-1, 1, 0, kick, "skew")?,
        cases::get("unwind", kick)?.setup,
        cases::get("cross", kick)?.setup,
    ] {
        let mut old = aether_temper::Chamber::new(setup, 2)?;
        let mut here = Chamber::new(setup, 2, [Fibre::ideal(); 2])?;
        for i in 1..=4096 {
            let s = old.advance()?;
            let step = here.advance()?;
            assert_eq!(old.heads(), here.heads());
            assert_eq!(s.incoming, step.ports.incoming);
            assert_eq!(s.outgoing, step.ports.outgoing);
            if i % 128 == 0 {
                close(old.total().mechanical, here.total().mechanical);
                close(old.total().invariant, here.total().charge);
            }
        }
    }
    Ok(())
}
#[test]
fn no_motion_no_local_heat_or_reply() -> Result<()> {
    let mut w = Chamber::new(Setup::default(), 2, [Fibre::default(); 2])?;
    for _ in 0..1024 {
        w.advance()?;
    }
    assert_eq!(w.total().energy(), 0.);
    assert_eq!(w.heads(), Setup::default().heads);
    Ok(())
}
#[test]
fn heat_velocity_and_path_state_are_all_charged() -> Result<()> {
    let setup = balance::prepare(-1, 1, -1, optical()?, "skew")?;
    for f in [
        Fibre::default(),
        Fibre::fixed_rate(),
        Fibre {
            swell: -0.25,
            compliance: 0.125,
            ..Fibre::default()
        },
    ] {
        let mut w = Chamber::new(setup, 2, [f; 2])?;
        let t = w.total();
        let mut loss = 0.;
        let mut change = 0.;
        let mut input = 0.;
        let mut cost = 0.;
        for n in 1..=2048 {
            let s = w.advance()?;
            loss += s.loss();
            change += s.drift();
            for pay in s.ports.paid {
                input += pay.work;
            }
            for p in s.roads {
                cost += p.heat;
            }
            if n % 64 == 0 {
                let now = w.total();
                close(now.charge, t.charge + change);
                close(now.energy() + loss, t.energy());
                close(input + cost + now.travelling.iter().sum::<f64>(), 0.);
                close(now.path_heat.iter().sum::<f64>(), cost);
            }
        }
        assert!(cost > 0.1);
    }
    Ok(())
}
#[test]
fn the_zero_floor_can_protect_a_blank_against_all_later_mechanical_motion() -> Result<()> {
    let setup = balance::prepare(-1, 1, 0, 0., "near")?;
    let mut w = Chamber::new(setup, 2, [Fibre::default(); 2])?;
    let mut lost = [false; 3];
    for _ in 0..4096 {
        w.advance()?;
        for i in [A, C] {
            lost[i] |= w.heads()[i].offset().abs() < 1. && w.heads()[i].y.abs() < 1.;
        }
    }
    assert!(lost[A] && lost[C]);
    assert!(w.radius().iter().all(|x| *x < 1.));
    assert!(w.heads()[B].y.abs() < 0.1);
    Ok(())
}
#[test]
fn reject_unphysical_fibres_before_launch() {
    let f = Fibre::default();
    for m in [
        Fibre { capacity: 0., ..f },
        Fibre {
            compliance: f64::NAN,
            ..f
        },
        Fibre {
            swell: 0.4,
            compliance: 0.01,
            ..f
        },
        Fibre { rate: 128., ..f },
        Fibre { soft: -1., ..f },
    ] {
        assert!(Chamber::new(Setup::default(), 2, [m; 2]).is_err());
    }
    assert!(Chamber::new(Setup::default(), 0, [f; 2]).is_err());
}
