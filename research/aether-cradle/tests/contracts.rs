#![forbid(unsafe_code)]
use aether_cradle::{
    energy,
    lab::{dot, Source},
    sight::Reading,
    Bridge, Cradle, Flow, Setting, State, B, F, L, U, V,
};

fn check(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-11, "{a:.16e} versus {b:.16e}");
}
fn max(a: &State, b: &State) -> f64 {
    a.values()
        .iter()
        .zip(b.values())
        .map(|(i, j)| (i - j).abs())
        .fold(0., f64::max)
}
fn standard() -> Cradle {
    Cradle::new(Setting::default()).unwrap()
}
#[test]
fn size_and_range() {
    let w = standard();
    assert_eq!(w.size(), 468);
    assert_eq!(w.internal().len(), 444);
    assert_eq!(w.receivers().len(), 4);
    assert!(w.state(vec![0.; 470]).is_err());
    assert!(w.state(vec![f64::INFINITY; 468]).is_err());
    for bad in [
        Setting {
            rate: 0,
            ..Setting::default()
        },
        Setting {
            k: [0., 1.],
            ..Setting::default()
        },
        Setting {
            reach: [-1., 0.],
            ..Setting::default()
        },
        Setting {
            bridge: Some(Bridge {
                weight: 1.1,
                stiffness: 1.,
            }),
            ..Setting::default()
        },
    ] {
        assert!(Cradle::new(bad).is_err());
    }
    let mut zero = w.warm(0, 0.);
    w.step(&mut zero);
    assert_eq!(zero, w.blank());
}
#[test]
fn disconnection_recovers_the_original_line() {
    let w = Cradle::new(Setting {
        reach: [0.; 2],
        ..Setting::default()
    })
    .unwrap();
    let m = aether_murmur::Chamber::new(Default::default(), 32, false).unwrap();
    let mut old = m.pair(1, 1);
    let mut new = w.write(&w.blank(), Source::Like, 20., true);
    for _ in 0..512 {
        m.step(&mut old);
        w.step(&mut new);
    }
    assert_eq!(w.received(&new), 0.);
    for (a, b) in old
        .values()
        .iter()
        .zip(new.values()[..20].iter().chain(&new.values()[w.internal()]))
    {
        check(*a, *b);
    }
    let mut almost = w.warm(0, 20.);
    let old = w.received(&almost);
    let mut f = Flow::default();
    for _ in 0..50 {
        w.metered(&mut almost, &mut f);
    }
    check(old, w.received(&almost));
    assert_eq!((f.out, f.back), (0., 0.));
}
#[test]
fn component_adjustment_pays_exactly_one_dose() {
    let w = standard();
    for seed in 0..8 {
        let hot = w.warm(seed, 20.);
        check(hot.energy(), 20.);
        check(w.received(&w.cold_receivers(&hot)), 0.);
        for kind in [Source::Like, Source::Opposite, Source::Left, Source::Right] {
            check(w.write(&hot, kind, 20., true).energy(), 40.);
            assert_eq!(w.write(&hot, kind, 0., true), hot);
            let fixed = w.write(&hot, kind, 2., false);
            check(
                fixed.energy() - hot.energy(),
                2. + 2. * dot(hot.values(), w.launch(kind).values()),
            );
        }
    }
}
#[test]
fn rotations_have_inverse_and_adjoint() {
    for swapped in [false, true] {
        for bridge in [
            None,
            Some(Bridge::default()),
            Some(Bridge {
                weight: 0.03,
                stiffness: 5.,
            }),
        ] {
            let w = Cradle::new(Setting {
                bridge,
                k: [1.4, 4.5],
                swapped,
                ..Setting::default()
            })
            .unwrap();
            let x = w.warm(12, 40.);
            let mut y = x.clone();
            let mut r = w.unit(2 * U);
            for _ in 0..96 {
                w.step(&mut y);
                w.back(&mut r);
            }
            check(dot(x.values(), r.values()), y.spring(U));
            check(y.energy(), 40.);
            let mut z = y.clone();
            z.reverse();
            for _ in 0..96 {
                w.step(&mut z);
                w.back(&mut y);
            }
            z.reverse();
            assert!(max(&x, &z) < 1e-12 && max(&x, &y) < 1e-12);
        }
    }
}
#[test]
fn both_cuts_agree_with_every_ledger() {
    for swapped in [false, true] {
        for bridge in [
            None,
            Some(Bridge::default()),
            Some(Bridge {
                weight: 1.,
                stiffness: 0.37,
            }),
        ] {
            for depth in [0, 11] {
                let w = Cradle::new(Setting {
                    bridge,
                    swapped,
                    depths: [18, depth, 22],
                    k: [3.5, 4.4],
                    reach: [0.8, 1.],
                    ..Setting::default()
                })
                .unwrap();
                let mut x = w.warm(1, 20.);
                let e0 = w.received(&x);
                let start = x.clone();
                let mut direct = x.clone();
                let mut f = Flow::default();
                let mut g = [0.; 2];
                for _ in 0..160 {
                    let local = Reading::at(&x);
                    w.metered(&mut x, &mut f);
                    w.step(&mut direct);
                    assert_eq!(x, direct);
                    let p = w.scale().infer(local, Reading::at(&x));
                    for val in p.legs {
                        g[0] += val.max(0.);
                        g[1] += (-val).max(0.);
                    }
                    check(g[0], f.out);
                    check(g[1], f.back);
                    check(w.received(&x) - e0, f.net());
                    if bridge.is_some() {
                        check(x.pair(F) - start.pair(F), f.forward - f.reverse);
                    } else {
                        for (i, paid) in [U, V].into_iter().zip(f.links) {
                            check(x.pair(i) - start.pair(i), paid);
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn exchange_is_invisible_in_the_middle() {
    let w = standard();
    let mut a = w.warm(0, 20.);
    let mut b = a.exchange();
    let mut fa = Flow::default();
    let mut fb = fa;
    for _ in 0..32 {
        w.metered(&mut a, &mut fa);
        w.metered(&mut b, &mut fb);
        check(Reading::at(&a).gap(Reading::at(&b)), 0.);
    }
    assert!(fa.links[0] > 0.1 && fb.links[0] < -0.05);
    check(fa.net(), fb.net());
    check(fa.links[0], fb.links[1]);
    let mut c = a.clone();
    c.reverse();
    let mut paid = Flow::default();
    for _ in 0..32 {
        w.metered(&mut c, &mut paid);
    }
    check(paid.out, fa.back);
    check(paid.back, fa.out);
}
#[test]
fn opposite_light_is_present_but_invisible() {
    let w = standard();
    let mut x = w.warm(92, 20.);
    let mut y = w.write(&x, Source::Opposite, 20., true);
    for _ in 0..1024 {
        w.step(&mut x);
        w.step(&mut y);
        check(Reading::at(&x).gap(Reading::at(&y)), 0.);
        check(w.received(&x), w.received(&y));
    }
    check(y.energy() - x.energy(), 20.);
}
#[test]
fn a_rocking_pair_cannot_drive_the_midpoint() {
    let w = Cradle::new(Setting {
        bridge: Some(Bridge::default()),
        ..Setting::default()
    })
    .unwrap();
    let mut x = w.add_signal(&w.unit(2 * U + 1), &w.unit(2 * V + 1), -1.);
    w.run(&mut x, 700);
    for id in [B, L, F] {
        check(x.pair(id), 0.);
    }
    check(energy(&x.relative()), 1.);
}

#[test]
fn midpoint_uses_only_local_motion_and_survives_undisclosed_order() {
    for rate in [4, 32, 512, 65536] {
        for k in [[4., 4.], [0.01, 0.3], [64., 64.]] {
            let s = Setting {
                rate,
                k,
                bridge: Some(Bridge::default()),
                ..Setting::default()
            };
            let rigs = [false, true].map(|swapped| Cradle::new(Setting { swapped, ..s }).unwrap());
            let mut x = rigs[0].warm(46, 20.);
            let g = rigs[0].gauge();
            for i in 0..100 {
                let swapped = i % 3 == 1;
                let w = &rigs[usize::from(swapped)];
                let a = Reading::at(&x);
                let start = w.received(&x);
                w.step(&mut x);
                let b = Reading::at(&x);
                let work = w.received(&x) - start;
                check(work, g.estimate(a, b, swapped));
                for q in [0., 1e-6, 0.01] {
                    let p = a.round(q);
                    let r = b.round(q);
                    let known = g.bound(p, r, q, Some(swapped)).unwrap();
                    let any = g.bound(p, r, q, None).unwrap();
                    assert!(known.low <= work + 1e-12 && known.high >= work - 1e-12);
                    assert!(any.low <= known.low && any.high >= known.high);
                    if let Some(sign) = any.sign() {
                        assert!(work * f64::from(sign) >= -1e-12);
                    }
                }
            }
        }
    }
}
#[test]
fn inconsistent_readings_are_not_a_direction() {
    let w = standard();
    let g = w.gauge();
    let p = Reading::at(&w.blank());
    assert_eq!(g.bound(p, p, 0., None).unwrap().sign(), None);
    assert!(g.bound(p, Reading { hand: 3., ..p }, 0., None).is_none());
    assert!(g.bound(p, p, -1., None).is_none());
    assert!(g
        .bound(
            p,
            Reading {
                probe: f64::NAN,
                ..p
            },
            1.,
            None
        )
        .is_none());
}
