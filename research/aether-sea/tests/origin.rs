//! Live invariants. The solver operates on handles. Nothing in a trace
//! carries a handle, a wait, a graph distance or a world timestamp.
use aether_sea::origin::{Cloud, Device, Exposure, Reading, Rule, Watch};
use aether_sea::Result;

const NATURAL: [Device; 2] = [Device::Natural; 2];
const DARK: [Device; 2] = [Device::Dark; 2];

#[test]
fn an_offer_is_not_a_tick() -> Result {
    let mut g = Cloud::new(4, 1, Rule::Bind)?;
    assert!(g.bonds().next().is_none());
    for i in 0..g.count() {
        assert_eq!(g.rotor(i), g.rotor(0));
        assert_eq!(g.intent(i), None);
        assert!(!g.awake(i));
    }
    assert!(g.meet([2, 0], DARK)?.unwrap().captured);
    assert_eq!(g.intent(2), Some(0));
    let before = g.clone();
    let mut rng = 1;
    for _ in 0..512 {
        let [a, b] = g.offer(&mut rng, 0.)?;
        assert!(a != b && a < 4 && b < 4);
        assert!(g.meet([1, 0], NATURAL)?.is_none());
    }
    assert!(g.meet([0, 0], DARK).is_err());
    assert!(g.meet([4, 3], DARK).is_err());
    assert!(g.offer(&mut rng, f64::NAN).is_err());
    assert!(g == before);
    assert!(Cloud::new(1, 5, Rule::Bind).is_err());
    assert!(Cloud::new(32, 0, Rule::Mix).is_err());
    assert!(Cloud::new(2, 257, Rule::Mix).is_err());
    Ok(())
}

#[test]
fn disjoint_contacts_can_trade_places_but_competing_captures_cannot() -> Result {
    let mut p = Cloud::new(4, 1, Rule::Bind)?;
    let mut q = p.clone();
    let mut r = p.clone();
    for _ in 0..128 {
        p.meet([0, 1], NATURAL)?;
        p.meet([2, 3], NATURAL)?;
        q.meet([2, 3], NATURAL)?;
        q.meet([0, 1], NATURAL)?;
    }
    assert!(p == q && p.settled());
    r.meet([0, 2], NATURAL)?;
    assert!(r.meet([0, 1], NATURAL)?.is_none());
    assert!(!r.settled());
    assert_ne!(p.intent(0), r.intent(0));
    Ok(())
}

#[test]
fn a_renamed_tape_and_an_unseen_universe_are_optically_indistinguishable() -> Result {
    let n = 13;
    let rename = |i: usize| (7 * i + 4) % n;
    let mut g = Cloud::new(n, 4, Rule::Bind)?;
    let mut renamed = g.clone();
    let mut enlarged = Cloud::new(n + 2, 4, Rule::Bind)?;
    let mut rng = 3221;
    let (mut visible, mut hidden) = (0, 0);
    for _ in 0..5200 {
        let pair = g.offer(&mut rng, 0.5)?;
        let result = g.meet(pair, NATURAL)?;
        let changed = renamed.meet(pair.map(rename), NATURAL)?;
        let other = enlarged.meet([n, n + 1], NATURAL)?.unwrap();
        hidden += other.flashes.iter().flatten().count();
        assert_eq!(result, changed);
        assert_eq!(result, enlarged.meet(pair, NATURAL)?);
        if let Some(hit) = result {
            visible += hit.flashes.iter().flatten().count();
        }
    }
    assert!(visible > 20 && hidden > 20);
    for i in 0..n {
        assert_eq!(g.intent(i).map(rename), renamed.intent(rename(i)));
        assert_eq!(g.rotor(i), renamed.rotor(rename(i)));
        assert_eq!(g.rotor(i), enlarged.rotor(i));
    }
    for (i, j, w) in g.bonds() {
        let [a, b] = [rename(i), rename(j)];
        assert!(renamed.bonds().any(|p| p == (a.min(b), a.max(b), w)));
    }
    assert_eq!(g.bonds().count() + 1, enlarged.bonds().count());
    Ok(())
}

#[test]
fn each_exchange_balances_free_energy_rotation_storage_light_and_absorption() -> Result {
    for rule in [Rule::Bind, Rule::Open, Rule::Mix, Rule::Still] {
        let mut g = Cloud::new(16, 5, rule)?;
        let mut rng = 901;
        let mut emitted = false;
        for k in 0..5000 {
            let pair = g.offer(&mut rng, 0.48)?;
            if let Some(hit) = g.meet(pair, NATURAL)? {
                emitted |= hit.flashes.iter().any(Option::is_some);
                let b = g.budget();
                assert!((b.total() - 40.).abs() < 1e-10, "{rule:?} {k}");
                assert!(b.spin.abs() < 1e-12);
                assert!(b.field >= 0. && b.fuel >= 0. && b.heat >= 0.);
                if rule == Rule::Still {
                    assert_eq!(b.kinetic, 0.);
                    assert_eq!(b.field, 0.);
                }
            }
        }
        assert_eq!(g.bonds().count() == 0, rule == Rule::Mix);
        assert_eq!(emitted, rule != Rule::Still);
        if rule != Rule::Still {
            assert!(g.budget().heat > 0.);
        }
    }
    Ok(())
}

#[test]
fn the_receiver_needs_a_real_return_contact_after_conversion() -> Result {
    let mut g = Cloud::new(2, 1, Rule::Bind)?;
    for _ in 0..256 {
        g.meet([0, 1], DARK)?;
    }
    assert!(g.awake(0) && g.awake(1));
    let mut bare = g.clone();
    let mut armed = Vec::new();
    let mut dark = Vec::new();
    for _ in 0..160 {
        for (u, m, trace) in [
            (&mut g, Device::Mirror, &mut armed),
            (&mut bare, Device::Dark, &mut dark),
        ] {
            let e = u.meet([0, 1], [Device::Sound, m])?.unwrap().flashes[0];
            if let Some(e) = e {
                trace.push(e);
            }
        }
    }
    assert!(armed.len() > 2 && armed.len() == dark.len());
    assert_eq!(armed[0], dark[0]);
    assert_eq!(armed[0].received, [0.; 3]);
    assert_eq!(Reading::listen(&armed, 1e-8)?.range(), Some([0., 0.5]));
    assert_eq!(Reading::listen(&dark, 1e-8)?.range(), None);
    assert!(dark.iter().any(|e| e.received[1] > 0.));
    assert!(dark.iter().all(|e| e.received[2] == 0.));
    Ok(())
}

fn sample(red: f64) -> Exposure {
    Exposure {
        sent: [1., 0., 0.],
        received: [0., 0., red],
    }
}

#[test]
fn absent_unresolved_and_malformed_are_different_observations() -> Result {
    let launch = Exposure {
        sent: [1., 1., 0.],
        ..sample(1.)
    };
    assert!(Reading::listen(&[], 0.1).is_err());
    assert_eq!(Reading::listen(&[launch], 0.1)?.first, None);
    let trace = [launch, sample(0.), sample(0.1)];
    assert_eq!(Reading::listen(&trace, 0.1)?.range(), Some([0.5, 1.]));
    assert_eq!(Reading::listen(&trace, 0.2)?.first, None);
    assert!(Reading::listen(&[launch, launch], 0.1).is_err());
    assert!(Reading::listen(&[launch, sample(f64::MAX), sample(f64::MAX)], 0.1).is_err());
    for x in [0., -1., f64::INFINITY, f64::NAN] {
        assert!(Reading::listen(&trace, x).is_err());
        assert!(Watch::new(x, 2).is_err());
        if x != 0. {
            assert!(Reading::listen(&[launch, sample(x)], 0.1).is_err());
        }
    }
    Ok(())
}

#[test]
fn unarmed_silence_does_not_promote_and_an_invalid_read_does_not_count() -> Result {
    assert!(Watch::new(0.1, 0).is_err());
    let mut w = Watch::new(0.1, 3)?;
    for _ in 0..12 {
        assert!(!w.see(sample(0.))?);
    }
    assert!(!w.armed() && !w.see(sample(0.1))?);
    assert!(w.armed() && !w.see(sample(0.01))?);
    let before = w.clone();
    assert!(w.see(sample(f64::NAN)).is_err());
    assert_eq!(w, before);
    assert!(!w.see(sample(0.))?);
    assert!(w.see(sample(0.))?);
    assert!(w.promoted());
    assert!(!w.see(sample(0.2))?);
    Ok(())
}
