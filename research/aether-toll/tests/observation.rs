#![forbid(unsafe_code)]
use aether_toll::{
    contact::{Material, Motion},
    observer::*,
    Result,
};

fn signals(s: &[Light]) -> Result<Vec<&'static str>> {
    let mut eye = Eye::default();
    let mut events = vec![];
    for &l in s {
        if let Some(w) = eye.read(l)? {
            events.push(w);
        }
    }
    Ok(events)
}

#[test]
fn different_blows_equal_cost_and_identical_late_light() -> Result<()> {
    let n = 2048;
    let (a, x) = Scene::new(n, Preparation::Together).expose()?;
    let (b, y) = Scene::new(n, Preparation::Opposed).expose()?;
    assert_eq!(a.source, b.source);
    assert_eq!((a.log.strikes.len(), b.log.strikes.len()), (1, 0));
    for v in [a, b] {
        assert_eq!((v.rest, v.in_flight), (Motion::default(), 0.));
        assert!(v.log.seats[0].time < 2.375 && v.residual().abs() < 1e-11);
    }
    assert_eq!(x.len(), 12 * n);
    assert!(x.iter().zip(&y).all(|(a, b)| a.sent == b.sent));
    let d: Vec<_> = x
        .iter()
        .zip(&y)
        .enumerate()
        .filter(|(_, (a, b))| !a.same(**b))
        .map(|(j, _)| j)
        .collect();
    assert_eq!(d, (5120..7374).collect::<Vec<_>>());
    assert_eq!(signals(&x[4864..])?, ["W", "T"]);
    assert_eq!(signals(&y[4864..])?, ["T"]);
    assert_eq!(signals(&x[7374..])?, ["T"]);
    Ok(())
}

#[test]
fn later_identical_questions_can_create_identical_new_work() -> Result<()> {
    for probe in [-0.5, 0., 0.25, 0.3125, 0.375, 0.5, 1.] {
        let mut rays = vec![];
        for p in [
            Preparation::Together,
            Preparation::Opposed,
            Preparation::Fresh,
        ] {
            let mut s = Scene::new(256, p);
            s.probe = probe;
            let (v, tape) = s.expose()?;
            let late = v.log.strikes.iter().filter(|x| x.time > PING).count();
            assert_eq!(late, usize::from(probe >= 0.375));
            rays.push(tape[1024..].to_vec());
        }
        for a in &rays[1..] {
            assert!(a.iter().zip(&rays[0]).all(|(a, b)| a.same(*b)));
        }
    }
    Ok(())
}

#[test]
fn the_edge_reader_neither_proves_nor_requires_a_blow() -> Result<()> {
    let (_, real) = Scene::new(512, Preparation::Together).expose()?;
    for (p, jobs, saw) in [
        (Preparation::Late, 1, false),
        (Preparation::Edge, 0, true),
        (Preparation::Dummy, 0, true),
        (Preparation::Solo, 0, false),
        (Preparation::Side, 0, false),
    ] {
        let s = Scene::new(512, p);
        let (v, tape) = s.expose()?;
        assert_eq!(s.useful(&v), jobs);
        assert_eq!(signals(&tape)?.contains(&"W"), saw);
        if p == Preparation::Dummy {
            assert!(tape.iter().zip(&real).all(|(x, y)| x.same(*y)));
        }
    }
    Ok(())
}

#[test]
fn aliasing_before_a_witness_loses_the_wave() -> Result<()> {
    let m = Material {
        mass: 1. / 64.,
        throw: 1. / 128.,
        side: 0.,
        ..Material::default()
    };
    let c = m.contact()?;
    for n in [64, 128, 256, 512, 1024] {
        let mut fields = vec![];
        for v in [4., -4.] {
            let mut x = Motion { x: 1. / 256., v };
            let mut die = 0.;
            let mut tape = vec![];
            for _ in 0..n / 64 {
                let s = c.advance(x, [-8., 0.], 1. / n as f64)?;
                x = s.after;
                tape.push(s.out[0]);
                die += s.die.map_or(0., |z| z.energy);
            }
            assert_eq!(x, Motion::default());
            assert_eq!(die > 0., v > 0.);
            fields.push(tape);
        }
        assert_eq!(fields[0] == fields[1], n <= 128);
    }
    Ok(())
}

#[test]
fn invalid_views_never_authorise_work() {
    assert!(Eye::default()
        .read(Light {
            sent: 0.,
            back: f64::NAN
        })
        .is_err());
    assert!(Eye::default()
        .read(Light {
            sent: f64::INFINITY,
            back: 0.
        })
        .is_err());
    assert!(Scene::new(500, Preparation::Together).expose().is_err());
    assert!(Preparation::parse("done").is_err());
}
