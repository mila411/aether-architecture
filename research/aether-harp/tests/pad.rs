#![forbid(unsafe_code)]
use aether_harp::{Harp, Instrument, Pair, Setup, Spring};
fn pad(gap: f64, omega: f64) -> Instrument {
    Instrument {
        spring: Spring::Pad { gap, omega },
        ..Instrument::default()
    }
}

#[test]
fn unilateral_spring_is_free_until_touch_and_passive_on_release() {
    let h = 1. / 32.;
    let mut ins = pad(0.04, 3.);
    assert!(pad(-0.1, 1.).validate(h).is_err());
    assert!(pad(0.1, 17.).validate(h).is_err());
    ins.validate(h).unwrap();
    let bare = Instrument {
        spring: Spring::Free,
        ..ins
    };
    let mut x = Pair { q: -0.3, p: 0.4 };
    let mut y = x;
    for _ in 0..12 {
        let a = ins.meet(&mut x, 0.3, h).unwrap();
        let b = bare.meet(&mut y, 0.3, h).unwrap();
        assert!(x.q < 0.04);
        assert_eq!(x, y);
        assert_eq!(a.work, b.work);
    }
    let energy = ins.density(x);
    let mut squeezed = false;
    ins.gear = 0.;
    for _ in 0..96 {
        let a = ins.meet(&mut x, 0., h).unwrap();
        assert_eq!(a.work, 0.);
        squeezed |= ins.potential(x.q) > 0.;
        assert!((ins.density(x) - energy).abs() < 2e-14);
    }
    assert!(squeezed && x.q < 0. && x.p < 0.);
    assert_eq!(ins.potential(x.q), 0.);
}

#[test]
fn a_grazing_pad_can_release_and_return_through_the_same_step() {
    let s = pad(0.125, 4.);
    for i in -12..=12 {
        let original = Pair {
            q: 0.125 + f64::from(i) / 512.,
            p: 0.3,
        };
        let mut x = original;
        let a = s.meet(&mut x, 0., 0.125).unwrap();
        assert_eq!(a.work, 0.);
        assert!(x.q > 0.125);
        x.p = -x.p;
        s.meet(&mut x, 0., 0.125).unwrap();
        assert!((original.q - x.q).abs() < 2e-15);
        assert!((original.p + x.p).abs() < 2e-15);
    }
}

#[test]
fn optical_consequence_follows_the_mechanical_event_or_never_leaves() {
    for narrow in [true, false] {
        let mut s = Setup {
            n: 32,
            tap: 0.01,
            load: pad(0.04, 1.),
            ..Setup::default()
        };
        if !narrow {
            s.gap = None;
        }
        let mut live = Harp::new(s).unwrap();
        let mut bare = Harp::new(Setup {
            load: Instrument {
                spring: Spring::Free,
                ..s.load
            },
            ..s
        })
        .unwrap();
        let mut first = [0_usize; 5];
        for k in 1..=36 * s.n {
            let r = live.step().unwrap();
            let b = bare.step().unwrap();
            for (i, changed) in [
                live.pairs().iter().any(|p| s.load.potential(p.q) > 0.),
                live.pairs() != bare.pairs(),
                r.cells.iter().zip(&b.cells).any(|(p, q)| p.j != q.j),
                r.received != b.received,
                live.lamp().axial != bare.lamp().axial,
            ]
            .into_iter()
            .enumerate()
            {
                if changed && first[i] == 0 {
                    first[i] = k
                }
            }
        }
        let [hit, movement, skin, light, source] = first;
        assert!(hit > 0 && hit == movement && skin >= movement);
        if narrow {
            assert_eq!([light, source], [0, 0]);
            assert_eq!(live.inventory().light(), 0.);
        } else {
            assert!(skin + 3 * s.n < light && source >= light);
        }
    }
}
