#![forbid(unsafe_code)]
use aether_fathom::ruler::*;

fn pair() -> Record {
    [(-73, 66), (40, 80), (-97, -81), (89, 60), (56, 47)].map(|(x, y)| {
        [x, y].map(|a: i16| {
            Some(Mark {
                positive: a > 0,
                angle: a.abs(),
            })
        })
    })
}

#[test]
fn two_marks_are_unordered_and_local_sign_conventions_cancel_in_pairs() {
    let data = pair();
    let r = Ruler::default();
    let v = r.read(&data);
    let Reading::Distances(bands) = &v else {
        panic!()
    };
    assert_eq!(bands.len(), 1);
    assert!(bands[0].contains(8.2) && bands[0].width() < 0.4);
    assert_eq!(v, r.read(&data.map(|[x, y]| [y, x])));
    let both = data.map(|p| {
        p.map(|o| {
            o.map(|m| Mark {
                positive: !m.positive,
                ..m
            })
        })
    });
    assert_eq!(v, r.read(&both));
    let mut silent = data;
    silent[4][1] = None;
    assert_eq!(Reading::Pending, r.read(&silent));
    let Reading::Distances(candidates) = (Ruler { lanes: 1, ..r }).read(&data) else {
        panic!()
    };
    assert!(candidates.len() > 5);
}

#[test]
fn no_false_precision_from_unread_or_incompatible_signs() {
    let data = pair();
    let Reading::Distances(v) = (Ruler {
        use_angle: false,
        ..Ruler::default()
    })
    .read(&data) else {
        panic!()
    };
    assert_eq!(v, [Interval { lo: 0., hi: 12. }]);
    let mark = Some(Mark {
        positive: true,
        angle: 40,
    });
    let mut mismatch = [[mark, mark]; 5];
    mismatch[0][1] = Some(Mark {
        positive: false,
        angle: 40,
    });
    assert_eq!(Ruler::default().read(&mismatch), Reading::Distances(vec![]));
}

#[test]
fn two_readings_far_apart_cannot_both_fit_the_declared_five_pitches() {
    // The difference of two fits must be near an even multiple of every pitch.
    let mut choices = vec![(0., 24.)];
    for lane in LANES {
        let mut out = vec![];
        for (lo, hi) in choices {
            for m in 0..=16 {
                let x = 2. * f64::from(m) * lane.pitch;
                let a = f64::max(lo, x - 0.4);
                let b = f64::min(hi, x + 0.4);
                if a <= b {
                    out.push((a, b))
                }
            }
        }
        choices = out;
    }
    assert_eq!(choices, [(0., 0.4)]);
}
