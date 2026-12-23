#![forbid(unsafe_code)]
use aether_ebb::{preparation::fork, Account, Field, Join, Meter, Pulse, Stroke};

fn listen(u: Field, meter: Meter) -> (Vec<Pulse>, Account) {
    let initial = u.energy();
    let mut events = Vec::new();
    let a = meter
        .run(u, |pulse| {
            events.push(pulse);
            Ok(())
        })
        .unwrap();
    assert!(events.windows(2).all(|p| p[0].at <= p[1].at));
    let paid = meter.tick * a.ticks as f64 + meter.work * a.work as f64;
    assert!((paid + a.spilled + a.work_left + a.clock_left - initial).abs() < 1e-11);
    (events, a)
}
#[test]
fn same_ticks_then_a_payment_after_the_clock_dies() {
    let (prefix, a) = listen(fork(0.).unwrap(), Meter::default());
    assert_eq!((a.ticks, a.work), (4, 0));
    assert_eq!(a.work_left, 1.125);
    assert_eq!(prefix[0], prefix[1]);
    assert!((prefix[0].at - (3. / 5f64.sqrt() - 0.5)).abs() < 1e-15);
    assert_eq!(prefix[2], prefix[3]);
    assert_eq!(prefix[2].at, 2.5);
    for k in 1..=51 {
        for delta in [-2f64.powi(-k), 2f64.powi(-k)] {
            let (events, a) = listen(fork(delta).unwrap(), Meter::default());
            assert_eq!((a.ticks, a.work), (4, 1));
            assert_eq!(&events[..4], &prefix);
            assert_eq!(
                events[4],
                Pulse {
                    at: 3. / delta.abs() - 0.5,
                    stroke: Stroke::Work
                }
            );
        }
    }
}
#[test]
fn no_special_prefix_length() {
    for n in [1, 2, 3, 7, 16, 128, 1024] {
        let m = Meter {
            tick: 0.5625 / (n as f64 + 0.25),
            ..Meter::default()
        };
        let (a, _) = listen(fork(0.).unwrap(), m);
        let (b, _) = listen(fork(2f64.powi(-20)).unwrap(), m);
        assert_eq!(a.len(), 2 * n);
        assert_eq!(b.len(), a.len() + 1);
        assert_eq!(&b[..a.len()], &a);
    }
}
#[test]
fn the_clock_and_spill_both_spend_the_future() {
    let x = fork(0.25).unwrap();
    let m = Meter::default();
    let (_, base) = listen(x.clone(), m);
    let (_, heat) = listen(
        x.clone(),
        Meter {
            join: Join::Spill,
            ..m
        },
    );
    let (_, watch) = listen(
        x,
        Meter {
            clock_share: 0.75,
            ..m
        },
    );
    assert_eq!((base.work, heat.work, watch.work), (1, 0, 0));
    assert_eq!(heat.spilled, 1.234375);
    assert_eq!(base.dissipated, heat.dissipated);
    assert_eq!(base.dissipated, watch.dissipated);
    assert!(watch.ticks > base.ticks);
}
#[test]
fn finite_equality_is_paid_and_asymptotic_equality_is_unpaid() {
    let m = Meter {
        clock_share: 0.,
        work: 1.,
        ..Meter::default()
    };
    let x = fork(1.).unwrap();
    // Exactly one unit per shock by their finite merger.
    let (p, _) = listen(x, m);
    assert_eq!(p[0].at, 2.5);
    assert_eq!(p[0], p[1]);
    assert_eq!(p.len(), 2);
    for a in [1., 1. + f64::EPSILON, 1.0001, 1.125] {
        let (p, b) = listen(Field::through(6., &[-a, a]).unwrap(), m);
        if a == 1. {
            assert!(p.is_empty());
            assert_eq!(b.work_left, 1.);
        } else {
            let t = 3. / ((a - 1.) * (a + 1.)).sqrt() - 1.5 / a;
            assert_eq!(p.len(), 1);
            assert!((p[0].at / t - 1.).abs() < 1e-11, "{} vs {t}", p[0].at);
        }
    }
}
#[test]
fn empty_output_and_errors_stay_distinct() {
    let mut hits = 0;
    let x = Field::through(6., &[1.; 4]).unwrap();
    let m = Meter::default();
    let a = m
        .run(x.clone(), |_| {
            hits += 1;
            Ok(())
        })
        .unwrap();
    assert_eq!((hits, a.work, a.ticks), (0, 0, 0));
    for share in [-0.1, 1.1, f64::NAN] {
        assert!(Meter {
            clock_share: share,
            ..m
        }
        .run(x.clone(), |_| Ok(()))
        .is_err());
    }
    assert_eq!(
        m.run(fork(0.).unwrap(), |_| Err("broken pipe"))
            .unwrap_err(),
        "broken pipe"
    );
}

#[test]
fn a_change_of_frame_cannot_fund_an_asymptotic_stroke() {
    for boost in [-2., 0., 4.] {
        let v = [1., -2., 0., 1., 3., -1., 0., -2.].map(|x| x + boost);
        let u = Field::through(6., &v).unwrap();
        let m = Meter::default();
        let r = m.run(u.clone(), |_| Ok(())).unwrap();
        assert_eq!((r.ticks, r.work), (8, 2));
        for work in [4.5f64.next_down(), 4.5, 4.5f64.next_up()] {
            let y = Meter {
                clock_share: 0.,
                work,
                ..m
            }
            .run(u.clone(), |_| Ok(()))
            .unwrap();
            assert_eq!(y.work, usize::from(work < 4.5));
        }
    }
}

#[test]
fn meeting_alone_need_not_pay_the_combined_asymptote() {
    let m = Meter {
        clock_share: 0.,
        work: 2.25,
        ..Meter::default()
    };
    for k in 1..=51 {
        let d = 2f64.powi(-k);
        let (p, _) = listen(fork(d).unwrap(), m);
        let expected = 12f64.sqrt() / d - 0.5;
        assert_eq!(p.len(), 1);
        assert!(p[0].at > 3. / d - 0.5);
        assert!((p[0].at / expected - 1.).abs() < 1e-12);
    }
    assert!(listen(fork(0.).unwrap(), m).0.is_empty());
}
