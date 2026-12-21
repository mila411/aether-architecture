#![forbid(unsafe_code)]
use aether_shoal::{bench::*, *};

// Independent evaluation of the travelling Green function. Sum over
// all ways to pick a positive, negative or stationary averaging step.
fn choose(n: usize, k: usize) -> f64 {
    (1..=k.min(n - k)).fold(1., |p, i| p * ((n - i + 1) as f64) / (i as f64))
}
fn kernel(n: usize, d: f64) -> Vec<f64> {
    let mut k = vec![0.; 2 * n + 1];
    for plus in 0..=n {
        for minus in 0..=n - plus {
            k[n + plus - minus] += choose(n, plus)
                * choose(n - plus, minus)
                * d.powi((plus + minus) as i32)
                * (1. - 2. * d).powi((n - plus - minus) as i32);
        }
    }
    k
}

#[test]
fn superpose_spreading_paths_without_stepping_the_dark_sheet() {
    let n = 64;
    let mut s = Sheet::new(n, Medium::default(), Boundary::Ring);
    let mut source = Patch::standard(32);
    for t in 0..=8 {
        if t == 0 || t == 8 {
            s.tick(|i| source.at(i, n, Boundary::Ring));
            source.beam = source.beam.reverse();
        } else {
            s.dark();
        }
    }
    let initial = s.field.clone();
    let mut active = vec![];
    for t in 9..=72 {
        let mut predicted = vec![Motion::default(); n];
        let steps = t - 9;
        let k = kernel(steps, s.air.spread);
        assert!((k.iter().sum::<f64>() - 1.).abs() < 1e-14);
        for (i, m) in initial.iter().enumerate() {
            for (j, p) in k.iter().enumerate() {
                predicted[(i + j) % n].right += m.right * p;
                predicted[(i + 2 * n - j) % n].left += m.left * p;
            }
        }
        let mut opened = 0;
        for (x, y) in predicted.iter().zip(&s.field) {
            assert!((x.right - y.right).abs() < 1e-14 && (x.left - y.left).abs() < 1e-14);
            opened += usize::from(x.speed().abs() > 0.5);
        }
        assert_eq!(opened, View::inspect(&s).open);
        if opened > 0 {
            active.push(t);
        }
        s.dark();
    }
    assert_eq!(
        active,
        (9..=11)
            .chain(29..=33)
            .chain(39..=43)
            .chain([63])
            .collect::<Vec<_>>()
    );
}

#[test]
fn no_flow_cannot_reopen_a_completely_closed_sheet_in_the_dark() {
    for d in [0., 0.125, 0.25, 0.5] {
        let mut s = Sheet::new(
            21,
            Medium {
                drift: false,
                spread: d,
                ..Medium::default()
            },
            Boundary::Ring,
        );
        for (i, m) in s.field.iter_mut().enumerate() {
            m.right = (i % 7) as f64;
            m.left = (i % 5) as f64 * 0.25 - 0.5 - m.right;
        }
        for _ in 0..50 {
            assert_eq!(View::inspect(&s).open, 0);
            s.dark();
        }
    }
}

#[test]
fn ring_counter_is_independent_of_the_cut() {
    for width in 0..=17 {
        let mut s = Sheet::new(17, Medium::default(), Boundary::Ring);
        for m in &mut s.field[..width] {
            m.right = 1.;
        }
        for _ in 0..17 {
            let v = View::inspect(&s);
            assert_eq!((v.open, v.pieces), (width, usize::from(width > 0)));
            s.field.rotate_left(1);
        }
    }
}

#[test]
fn an_overlapping_return_does_not_qualify_as_a_new_site() {
    let mut s = Sheet::new(31, Medium::default(), Boundary::Ring);
    let mut r = Record::new(31);
    for t in 0..=12 {
        s.field[2].right = if t == 0 || t == 9 || t == 12 { 1. } else { 0. };
        r.observe(&s, View::inspect(&s), t, 7);
        if t < 12 {
            assert!(r.birth.is_none());
        }
    }
    let b = r.birth.unwrap();
    assert_eq!((b.gap, b.distance, b.contact), (2, 0, 12));
}

#[test]
fn leak_is_an_actual_optical_path_and_has_a_cost() {
    for leak in [0., 1e-8, 0.1, 1.] {
        let a = Medium {
            leak,
            ..Medium::default()
        };
        for q in [0., 0.4, 0.8, -3.] {
            let mut m = Motion { right: q, left: 0. };
            let before = m.energy();
            let y = a.expose(&mut m, Beam::new(H * 2., false));
            assert!((before + 4. - m.energy() - y.energy()).abs() < 1e-13);
            if q == 0. {
                assert!((y.through.energy() - 4. * leak).abs() < 1e-14);
            }
            if leak > 0. {
                assert!(y.through.energy() > 0.);
            }
        }
    }
}
