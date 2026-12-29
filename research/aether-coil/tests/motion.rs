#![forbid(unsafe_code)]
use aether_coil::{
    lab::{limit, narrow, source_price, Bench},
    *,
};
use aether_drum::{
    drum::{Bridge, Profile},
    field::{prepare, Grid, Spot},
    lab::trial,
};

fn run(setup: Setup, end: usize) -> Bench {
    let mut b = Bench::new(setup).unwrap();
    b.through(end * setup.n).unwrap();
    b
}

#[test]
fn open_face_matches_drum_down_to_the_two_characteristics() {
    for n in [16, 32] {
        let grid = Grid::new(n).unwrap();
        let field = prepare(grid, 0.5, &[Spot::new(-4., 0., 0.5)]).unwrap();
        let d = trial(field, Profile::Cosine, Bridge::default(), 2.).unwrap();
        let b = run(
            Setup {
                n,
                taps: [1., 0.],
                drag: 0.,
                ..Setup::default()
            },
            2,
        );
        let (r, l) = b.world().skins()[0].waves();
        let (a, _) = d.medium.skins();
        for ((x, y), (p, q)) in r.iter().zip(l).zip(a.right.iter().zip(&a.left)) {
            assert!((x - p).abs() < 1e-14 && (y - q).abs() < 1e-14);
        }
        assert!((b.balance.escape() - d.ports.iter().sum::<f64>()).abs() < 1e-14);
        assert_eq!(source_price(0.25), 0.25 + 1. / 16384.);
        assert_eq!(b.visits(), 1);
    }
}

#[test]
fn books_close_during_every_part_of_the_turn_and_flight() {
    for geometry in [Geometry::Fixed, Geometry::Material, Geometry::Free] {
        let n = 16;
        let cfg = Setup {
            n,
            geometry,
            masses: [2., 5.],
            taps: [0.05, 0.189],
            ..Setup::default()
        };
        let mut b = Bench::new(cfg).unwrap();
        let mut maximum = 0.;
        for _ in 0..n * 30 {
            b.step().unwrap();
            let s = b.audit().unwrap();
            if s.in_bends > 0. && s.in_arms > 0. && s.in_span > 0. {
                maximum = s.in_bends
            }
            if geometry == Geometry::Free {
                assert!(s.width >= 8.)
            } else {
                assert_eq!(s.width, 8.);
            }
        }
        assert!(maximum > 0.);
        assert!(b.balance.de < 2e-14 && b.balance.dp < 2e-14 && b.balance.route_error < 2e-13);
        assert_eq!(
            b.world().inventory().guides() == 0.,
            geometry == Geometry::Fixed
        );
        if let Some(cap) = limit(cfg) {
            assert!(b.balance.crossing() < cap)
        }
    }
}

#[test]
fn changing_one_arm_by_one_cell_moves_the_opposite_visit() {
    for delta in [-1, 0, 1] {
        let n = 32;
        let cfg = Setup {
            n,
            geometry: Geometry::Material,
            arms: [26., 26. + C * delta as f64 / n as f64],
            taps: [0., 1.],
            ..Setup::default()
        };
        let b = run(cfg, 10);
        assert_eq!(b.visits[1][0].start, (8 * n as i32 + delta) as usize);
        let s = b.world().inventory();
        assert_eq!(s.light(), 0.);
        assert_eq!(b.balance.work.get(), 0.);
        let a = b.balance.emitted[0].get();
        let t = b.balance.crossing();
        let back = b.visits[1][0].energy();
        let d = (a * a + 2. * t * t + back * back) / (2. * cfg.masses[0] * C * C);
        assert!((s.guides() - d).abs() < 1e-15);
        assert!((a - back - d).abs() < 1e-15);
        assert!((C * s.axial - s.skin() - 2. * d).abs() < 1e-14);
        assert!(s.skin() >= s.axial.powi(2) / 64.);
        assert_eq!(s.skin() < 1e-7, delta == 0);
    }
}

#[test]
fn a_dark_cut_cannot_act_as_a_second_lamp() {
    let n = 16;
    let cfg = Setup {
        n,
        ..Setup::default()
    };
    let mut b = Bench::new(cfg).unwrap();
    assert!(b.intercept().is_err());
    b.through(9 * n / 4).unwrap();
    assert!(b.world().inventory().in_span > 0.);
    let mut gone = b.clone();
    gone.intercept().unwrap();
    assert!(gone.intercept().is_err());
    gone.through(22 * n).unwrap();
    assert_eq!(gone.visits(), 1);
    assert!(gone.ended());
    for (t, count) in [(5, 0), (9, 2), (13, 4)] {
        b.through(t * n).unwrap();
        let mut cut = b.clone();
        cut.intercept().unwrap();
        let s = cut.through(25 * n).unwrap();
        assert_eq!(s.light(), 0.);
        assert_eq!(cut.count(), count);
        assert_eq!(cut.ended(), t == 5);
    }
    b.through(25 * n).unwrap();
    assert_eq!(b.count(), 4);
    assert_eq!(b.marks.closed_middle(b.tick), [4, 4]);
    let signs: Vec<_> = b.marks.whole.iter().map(|m| m.sign()).collect();
    assert_eq!(signs, [1, -1, 1, -1]);
}

#[test]
fn the_beam_leaves_before_a_pair_of_reflected_dark_payments() {
    let n = 32;
    let cfg = Setup {
        n,
        opening: Some(narrow()),
        ..Setup::default()
    };
    let mut loaded = Bench::new(cfg).unwrap();
    let mut empty = Bench::new(Setup { drag: 0., ..cfg }).unwrap();
    let mut first = Vec::new();
    let mut changed = 0;
    for j in 0..24 * n {
        let a = loaded.step().unwrap();
        let b = empty.step().unwrap();
        assert_eq!(a.escaped, b.escaped);
        assert_eq!(a.missed, b.missed);
        if (11 * n..14 * n).contains(&j) {
            first.push(a.band)
        } else if (19 * n..22 * n).contains(&j) {
            let p = &first[j - 19 * n];
            for ((j1, w1), (j2, w2)) in p.iter().zip(a.band.iter().rev()) {
                assert_eq!((j1.to_bits(), w1.to_bits()), (j2.to_bits(), w2.to_bits()));
            }
            changed += p.iter().zip(a.band).filter(|(x, y)| **x != *y).count();
        }
    }
    let s = loaded.audit().unwrap();
    assert_eq!(s.light(), 0.);
    assert_eq!(loaded.visits(), 3);
    assert!(loaded.balance.miss[0].get() > 0.2 && changed > 0);
    assert_eq!((loaded.count(), empty.count()), (2, 0));
    assert!(loaded.last_escape.unwrap() < loaded.marks.whole[0].start);
    assert_eq!(loaded.marks.whole[0].sign(), 1);
    assert_eq!(loaded.marks.whole[1].sign(), 1);
    assert_eq!(loaded.marks.estimate(loaded.tick), None);
}

#[test]
fn unreachable_settings_do_not_turn_into_clamped_flights() {
    let cfg = Setup::default();
    for bad in [
        Setup { n: 22, ..cfg },
        Setup {
            threshold: f64::NAN,
            ..cfg
        },
        Setup {
            arms: [1., 10.],
            ..cfg
        },
        Setup {
            arms: [9.11, 10.],
            ..cfg
        },
        Setup {
            taps: [1.01, 0.],
            ..cfg
        },
        Setup {
            masses: [0., 1.],
            ..cfg
        },
        Setup {
            opening: Some(Opening {
                clearance: 0.1,
                edge: 0.,
            }),
            ..cfg
        },
    ] {
        assert!(Coil::new(bad).is_err());
    }
}
