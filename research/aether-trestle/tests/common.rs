#![forbid(unsafe_code)]
use aether_trestle::bench::{preset, sign, MARK};
use aether_trestle::bound::{hull, quiet_margin};

const V: f64 = 5.769742740925417e-4;
#[test]
fn three_fates_of_one_spring_have_identical_gap_histories() {
    for (n, first, blank, band) in [
        ("level_cut", 2788, 2884, 0),
        ("level_only", 2799, 0, -1),
        ("level_omit", 0, 0, 0),
        ("level_split", 0, 0, 0),
    ] {
        let mut t = preset(n, 4, V).unwrap();
        t.duration = match n {
            "level_cut" => 2112,
            "level_omit" => 896,
            _ => 64,
        };
        let (w, r) = t
            .record(|_, w, f| {
                let c = w.sites()[2];
                assert_eq!((c.gap(), c.v[0] - c.v[1], f.incoming[2][0]), (0., 0., 0.))
            })
            .unwrap();
        let c = r.read[2];
        assert_eq!(
            (c.first, c.blank, sign(r.end[2].y[0])),
            (first, blank, band)
        );
        if n == "level_only" {
            assert!(quiet_margin(&w).unwrap() > 0.)
        } else if n != "level_split" {
            assert!(hull(&w).unwrap().holds())
        }
    }
}

#[test]
fn a_five_percent_mass_difference_is_visible_in_displacement() {
    for n in ["level", "tilt"] {
        let t = preset(n, 4, V).unwrap();
        let mut peak = 0_f64;
        let (_, r) = t
            .record(|_, w, _| peak = peak.max(w.sites()[2].gap().abs()))
            .unwrap();
        assert_eq!(n == "level", peak == 0.);
        assert!(r.end[2].y[0] < -MARK);
    }
}
