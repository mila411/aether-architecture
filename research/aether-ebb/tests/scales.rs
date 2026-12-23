#![forbid(unsafe_code)]
use aether_ebb::{mill, Cascade};

fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 1e-12 * (a.abs() + b.abs() + 0.001),
        "{a} vs {b}"
    );
}

#[test]
fn more_folds_can_arrive_before_the_first_visible_one() {
    for p in Cascade::ALL {
        for n in [1, 2, 4, 8, 16, 24, 32, 40, 48, 52] {
            let w = 2f64.powi(-n);
            let mut u = p.truncate(n as u32).unwrap();
            near(u.energy() + p.remainder(w), p.remainder(1.));
            let (mut dates, mut t) = (vec![], 0.);
            while let Some(next) = u.flight().unwrap().next().unwrap() {
                t += u.flight().unwrap().duration().unwrap();
                dates.push(t);
                u = next;
            }
            assert_eq!(u.shocks(), n as usize);
            if p != Cascade::Together {
                assert_eq!(dates.len(), n as usize);
                for (i, &date) in dates.iter().enumerate() {
                    let k = if p == Cascade::After {
                        n - i as i32
                    } else {
                        1 + i as i32
                    };
                    let w = 2f64.powi(-k);
                    let expected = match p {
                        Cascade::Slow => 1. / w,
                        Cascade::Before => 1. / (1. + w),
                        Cascade::After => 1. / (1. - w),
                        _ => unreachable!(),
                    };
                    assert!((date - expected).abs() <= 32. * f64::EPSILON * expected);
                }
            }
            match p {
                Cascade::Slow => {
                    near(dates[0], 2.);
                    near(t, 1. / w);
                }
                Cascade::Together => assert_eq!(dates, [1.]),
                Cascade::Before => {
                    near(dates[0], 2. / 3.);
                    near(t, 1. / (1. + w));
                    assert!(t < 1.);
                }
                Cascade::After => {
                    near(dates[0], 1. / (1. - w));
                    assert!(dates[0] > 1.);
                    near(t, 2.);
                }
            }
        }
    }
}

#[test]
fn a_positive_yield_threshold_can_set_its_own_resolution() {
    for p in Cascade::ALL {
        for k in [0, 3, 5, 7, 8, 10, 12] {
            let g = 2f64.powi(-k);
            let predicted = p.response(g).unwrap();
            let observed = mill(p.truncate(16).unwrap(), g, |_| {}).unwrap();
            near(predicted.peak, observed.peak);
            near(predicted.work, observed.work);
            near(predicted.first.unwrap_or(0.), observed.first.unwrap_or(0.));
            near(predicted.last.unwrap_or(0.), observed.last.unwrap_or(0.));
            assert!(predicted.last.is_none_or(|t| t < 1. / g));
            near(predicted.heat + predicted.work, p.remainder(1.));
        }
    }
    let y = Cascade::After.response(1. / 32.).unwrap();
    near(y.first.unwrap(), 8. / 7.);
    near(y.last.unwrap(), 14.);
}

#[test]
fn countably_many_productive_folds_with_no_first_one() {
    use aether_ebb::rough::{exposure, strokes, truncate};
    for n in [1, 4, 12, 24, 32] {
        let w = 2f64.powi(-n);
        let v = mill(truncate(n as u32).unwrap(), 1., |_| {}).unwrap();
        near(v.work, (1. - w) / 12.);
        near(v.first.unwrap(), w / 4.);
        near(v.last.unwrap(), 0.375);
    }
    for t in [0.01, 0.08, 0.125, 0.186] {
        let a = exposure(t).unwrap();
        assert!(a.open == 1 || a.open == 2);
        let b = exposure(t / 2.).unwrap();
        near(b.power, a.power);
        near(b.work, 0.5 * a.work);
    }
    near(exposure(0.375).unwrap().work, 1. / 12.);
    assert_eq!(exposure(0.).unwrap().open, 0);
    assert!(exposure(1e-100).unwrap().power > 0.);
    assert_eq!(strokes(0.01).unwrap().len(), 7);
    assert_eq!(strokes(1. / 24.).unwrap(), [0.375]);
    assert!(strokes(0.05).unwrap().is_empty());
    assert!(strokes(0.).is_err());
}

#[test]
fn common_compression_catches_eight_shocks_at_one_date() {
    let mut u = Cascade::Before.truncate(8).unwrap();
    let mut x = 0.;
    let offset = |y: f64| -0.125 * (y.min(1. - y) - 0.25);
    let tilted = u
        .parts()
        .iter()
        .map(|a| {
            let mut q = *a;
            q.start += offset(x);
            x += q.width;
            q.finish += offset(x);
            q
        })
        .collect();
    u = aether_ebb::Field::new(tilted).unwrap();
    let mut t = 0.;
    let mut high = 0;
    loop {
        let f = u.flight().unwrap();
        let Some(v) = f.next().unwrap() else { break };
        t += f.duration().unwrap();
        high = high.max(v.shocks());
        u = v;
    }
    near(t, 8.);
    assert_eq!((high, u.shocks()), (8, 2));
}
