#![forbid(unsafe_code)]
//! Only this bench sees branch dates. A lamp client sees neither time nor controls.
use aether_harp::{
    lab::{Control, Lab},
    rig::{duet_signal, early_signal, prepare},
    Harp, Intervention, Pair, Spring,
};

#[test]
fn removing_an_engaged_pad_is_not_a_free_change() {
    let mut s = prepare("duet", 32).unwrap();
    let mut l = Lab::new(s);
    let h = 1. / s.n as f64;
    let omega = s.load.omega();
    for (gap, pad) in [(-0.1, 1.), (0., 0.), (0.04, 0.5 / h), (0.03, f64::NAN)] {
        s.load.spring = Spring::Guarded { omega, gap, pad };
        assert!(Harp::new(s).is_err());
    }
    l.through(300);
    assert!(l.try_branch(Intervention::ReverseQ).is_err());
    for op in [Control::Lift, Control::RemoveP, Control::RemoveQ] {
        assert!(l.control(op).is_err());
    }
    let mut bare = Lab::new(prepare("unguarded", 32).unwrap());
    bare.through(300);
    assert!(bare.fit_slack_stop(0.024, 1.5).is_err());
    l.through(343);
    let after = l.control(Control::Lift).unwrap();
    assert_eq!(after.world().pairs(), l.world().pairs());
    assert_eq!(after.world().receiver_energy(), l.world().receiver_energy());
    assert_eq!(after.carried.get(), 0.);
}

#[test]
fn reversing_the_slack_extension_keeps_each_energy_but_changes_the_second_job() {
    use Intervention::{ReverseBoth, ReverseP, ReverseQ, Untouched};
    let mut l = Lab::new(prepare("duet", 64).unwrap());
    l.through(384);
    let first = l.world();
    let load = first.setup().load;
    for (mode, positive, touch) in [
        (Untouched, true, 600),
        (ReverseQ, false, 0),
        (ReverseP, true, 513),
        (ReverseBoth, false, 512),
    ] {
        let mut trial = l.try_branch(mode).unwrap();
        assert_eq!(trial.carried.get(), 0.);
        assert_eq!(trial.world().inventory(), first.inventory());
        for (&x, &y) in first.pairs().iter().zip(trial.world().pairs()) {
            assert_eq!(load.density(x).to_bits(), load.density(y).to_bits());
        }
        let mut hit = 0;
        for i in 385..=640 {
            trial.step();
            if hit == 0
                && trial
                    .world()
                    .pairs()
                    .iter()
                    .any(|x| load.pad_density(x.q) > 0.)
            {
                hit = i;
            }
        }
        assert_eq!(hit, touch);
        assert_eq!(trial.contacts.len(), 2);
        assert_eq!(trial.contacts[1].net() > 0., positive);
        trial.audit();
    }
}

#[test]
fn exact_slack_limit_and_passive_contact() {
    let mut a = prepare("duet", 32).unwrap().load;
    a.gear = 0.;
    let mut b = a;
    b.spring = Spring::Harmonic { omega: a.omega() };
    let mut x = Pair { q: 0., p: 0.03 };
    let initial = x;
    let mut y = x;
    let mut over = false;
    let mut back = false;
    for _ in 0..128 {
        let e = a.meet(&mut x, 0., 1. / 32.).unwrap();
        b.meet(&mut y, 0., 1. / 32.).unwrap();
        assert_eq!(e.work, 0.);
        assert!((a.density(x) - a.density(initial)).abs() < 2e-16);
        if a.pad_density(x.q) > 0. {
            over = true;
        } else if over {
            back = true
        } else {
            assert_eq!(x, y)
        }
    }
    assert!(over && back);
}
#[test]
fn the_first_extension_enables_the_stop_and_the_stop_changes_the_same_light() {
    let n = 64;
    let s = prepare("duet", n).unwrap();
    let mut x = Lab::new(s);
    x.through(6 * n);
    let mut plain = x.control(Control::Lift).unwrap();
    let mut separate = [
        x.branch(Intervention::Disconnect),
        x.branch(Intervention::Replace),
        x.control(Control::RemoveQ).unwrap(),
        x.control(Control::RemoveP).unwrap(),
    ];
    let mut held = [false; 4];
    let mut once = None;
    let mut late = None;
    let mut first = [0; 4];
    let mut early = [0; 4];
    let mut seen = [0; 4];
    let mut diff = [0; 4];
    let mut kick = 0;
    for k in 6 * n + 1..=40 * n {
        if k <= 10 * n {
            for (i, c) in separate.iter_mut().enumerate() {
                c.step();
                held[i] |= c.world().pairs().iter().any(|p| p.q > 0.024);
            }
        }
        let r = x.step();
        let b = plain.step();
        if r.cells[50].drive != 0. && first[0] == 0 {
            kick = k;
        }
        if k == 600 {
            assert!(x.world().pairs()[50].q > 0.024);
            assert_eq!(kick, 563);
        }
        if k == 10 * n {
            assert_eq!(held, [false, false, false, true]);
            for c in &mut separate {
                c.audit();
            }
            assert_eq!(x.contacts.len(), 2);
            assert!(x.contacts.iter().all(|m| m.net() > 0.));
        }
        let lamp = |l: &Lab| l.world().lamp().spin;
        let mut z = [
            (lamp(&x), r.absorbed_power(n)),
            (lamp(&plain), b.absorbed_power(n)),
            (0., 0.),
            (0., 0.),
        ];
        if k == 686 {
            once = Some(x.control(Control::Lift).unwrap())
        }
        if k == 728 {
            late = Some(plain.fit_slack_stop(0.024, 1.5).unwrap())
        }
        for (i, o) in [&mut once, &mut late].into_iter().enumerate() {
            if let Some(c) = o {
                if c.tick < k {
                    let e = c.step();
                    z[i + 2] = (lamp(c), e.absorbed_power(n));
                } else {
                    z[i + 2] = z[i]
                }
            } else {
                z[i + 2] = z[i]
            }
        }
        for (i, (spin, power)) in z.into_iter().enumerate() {
            if diff[i] == 0 && spin != z[1].0 {
                diff[i] = k;
            }
            if early[i] == 0 && early_signal(spin, power) {
                early[i] = k
            }
            if seen[i] == 0 && duet_signal(spin, power) {
                seen[i] = k
            }
        }
        let bodies = [
            &x,
            &plain,
            once.as_ref().unwrap_or(&x),
            late.as_ref().unwrap_or(&plain),
        ];
        for (i, l) in bodies.into_iter().enumerate() {
            let w = l.world();
            if first[i] == 0
                && w.pairs()
                    .iter()
                    .any(|p| w.setup().load.pad_density(p.q) > 0.)
            {
                first[i] = k;
            }
        }
    }
    assert_eq!(first, [600, 0, 600, 1049]);
    assert_eq!(diff, [1458, 0, 1458, 1458]);
    assert_eq!(seen, [2009, 0, 0, 2009]);
    assert_eq!(early, [1494, 0, 1494, 0]);
    for c in [
        &mut x,
        &mut plain,
        once.as_mut().unwrap(),
        late.as_mut().unwrap(),
    ] {
        assert_eq!(c.audit().light(), 0.);
    }
}
