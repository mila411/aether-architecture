use aether_wake::{guide::*, lab::*, opposite::*, *};

fn above(signal: &[Pair; WINDOW], port: Inlet) -> usize {
    let (w, gate) = reference();
    let output = listen(signal, w, Law::default(), port);
    let sum: f64 = output.iter().map(|r| r.emitted + r.reflected).sum();
    assert!((sum + output.last().unwrap().motion - w.energy() - power(signal)).abs() < 1e-10);
    output
        .iter()
        .position(|r| r.emitted >= gate)
        .map_or(0, |k| k + 1)
}

#[test]
fn loading_one_point_alone_looks_like_a_signal() {
    let none = [ZERO; WINDOW];
    assert_eq!(above(&none, Inlet::One), 36);
    assert_eq!(above(&none, Inlet::Matched), 0);
}

#[test]
fn matched_dark_apertures_cannot_rule_out_receiver_motion() {
    let (mut w, gate) = reference();
    let before = w.energy();
    w.0[0] = w.0[0].turn(1e-6);
    assert!((w.energy() - before).abs() < 1e-12);
    let r = listen(&[ZERO; WINDOW], w, Law::default(), Inlet::Matched);
    assert!(r.iter().all(|v| v.received == 0.));
    assert!(r[..40].iter().any(|v| v.emitted >= gate));
}

#[test]
fn only_arrived_fields_can_distinguish_the_worlds() {
    let (w, gate) = reference();
    let (_, l, _, _) = observe(signs(95), tapped(), false);
    let (_, r, _, _) = observe(signs(111), tapped(), false);
    let a = listen(&l, w, Law::default(), Inlet::Matched);
    let b = listen(&r, w, Law::default(), Inlet::Matched);
    for j in 0..FLIGHT {
        assert_eq!(a[j].received, 0.);
        assert_eq!(a[j].common, b[j].common);
        assert_eq!(a[j].emitted, b[j].emitted);
    }
    assert!(a.iter().all(|s| s.emitted < gate));
    assert_eq!(above(&r, Inlet::Matched), 38);
    assert_eq!(above(&r, Inlet::Uniform), 0);
    assert!(listen(&r, Line::still(), Law::default(), Inlet::Matched)
        .iter()
        .all(|v| v.emitted < gate));
}

#[test]
fn long_unequal_runs_can_hide_the_lack_of_an_opposite() {
    const S: usize = 1596;
    let mut state = Ring::<S>::still();
    let mut n = 0;
    for (i, len) in [260, 262, 268, 264, 270, 272].into_iter().enumerate() {
        state.0[n..n + len].fill(if i % 2 == 0 { X } else { X * (-1.) });
        n += len;
    }
    assert_eq!(state.common(), 0.);
    let mut p = 0f64;
    for i in 0..512 {
        let f = state.step(tapped());
        p = p.max(collect(&f.leak).power());
        if i < 64 {
            assert!(p < 1e-24);
        }
    }
    let cost = FLOOR * S as f64;
    assert!(p < cost && SHARE * state.energy() < cost);
}
