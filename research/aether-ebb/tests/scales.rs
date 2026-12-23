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
        for n in [1, 2, 4, 8, 16, 24, 32, 40] {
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
