#![forbid(unsafe_code)]
use aether_drum::{
    apparatus::{belt, write, Exposure, Waiting, DOSE},
    drum::{Bridge, Drum, Profile},
    field::{prepare, Grid, Spot},
    lab::{follow, trial, Audit},
    marks::{infer, Recorder},
};

#[test]
fn the_complete_emitted_field_does_not_see_the_late_load() {
    let g = Grid::new(32).unwrap();
    let run = |law| {
        let mut movie = Vec::new();
        let mut recorder = Recorder::default();
        let out = follow(
            Drum::new(g, Profile::Cosine, law).unwrap(),
            Exposure::balanced(1., 0.).light(g, 0.).unwrap(),
            16.,
            Audit::EveryStep,
            |t, s| {
                for r in s.emitted {
                    assert!(g.x(r.i).abs() > 1.);
                    movie.push((t, r.i, r.a.to_bits()));
                }
                recorder.observe(g, t, s.transfer);
            },
        )
        .unwrap();
        assert!(out.de < 1e-14 && out.dp < 1e-14);
        assert!(!recorder.open());
        assert!((out.work - recorder.marks.iter().map(|m| m.work).sum::<f64>()).abs() < 1e-16);
        (out, movie)
    };
    let (r, p) = run(belt());
    let (q, b) = run(Bridge::default());
    assert!(!p.is_empty() && p == b);
    assert!(r.last_light.unwrap() < r.first_work.unwrap());
    assert_eq!(q.work, 0.);
    assert!(r.work > 0. && r.stores.back > 0.);
    assert_ne!(r.medium.skins(), q.medium.skins());
}

#[test]
fn two_positions_can_locate_an_unknown_translation_and_signed_delay() {
    for n in [16, 32] {
        let g = Grid::new(n).unwrap();
        for (gap, shift) in [(0., 0.5), (-1., 0.), (1., 0.), (-0.5, 0.25), (1.25, -0.125)] {
            let (r, f) = write(g, Exposure::balanced(gap, shift), belt(), 16.).unwrap();
            assert_eq!(f.marks.len(), 2);
            assert!(!f.open());
            let (a, b) = infer(f.marks[0].centre, f.marks[1].centre).unwrap();
            assert!((a - gap).abs().max((b - shift).abs()) < 2e-14);
            assert!(r.work > 0.);
        }
    }
    assert!(infer(0., 1.01).is_err());
}

#[test]
fn the_medium_supplies_the_second_position_by_the_long_path() {
    let mut start = 0.;
    for length in [12, 16, 20] {
        let g = Grid::ring(32, length).unwrap();
        let (_, f) = write(g, Exposure::balanced(1., 0.), belt(), length as f64).unwrap();
        assert_eq!(f.marks.len(), 2);
        let [a, b] = [f.marks[0], f.marks[1]];
        if start == 0. {
            start = a.begin as f64 * g.h()
        }
        assert_eq!(a.begin as f64 * g.h(), start);
        assert_eq!(b.begin as f64 * g.h() - start, length as f64 - 4.);
        assert!((a.work - b.work).abs() < 1e-15);
    }
}

#[test]
fn one_spot_can_write_if_it_pays_enough() {
    let g = Grid::new(32).unwrap();
    let run = |dose: f64| {
        trial(
            prepare(g, 0.5, &[Spot::new(-2., 0., dose.sqrt())]).unwrap(),
            Profile::Cosine,
            belt(),
            4.,
        )
        .unwrap()
    };
    assert_eq!(run(DOSE).work, 0.);
    assert!(run(2. * DOSE).work > 0.);
    let mut e = Exposure::balanced(0., 0.);
    e.half = 1.625;
    let (_, f) = write(g, e, belt(), 2.).unwrap();
    assert!(f.open());
    assert!(Waiting::launch(g, e, belt()).is_err());
}

#[test]
fn a_late_reader_can_report_the_opposite_order() {
    let g = Grid::new(64).unwrap();
    let centres = |gap| {
        write(g, Exposure::balanced(gap, 0.), belt(), 20.)
            .unwrap()
            .1
            .marks
            .iter()
            .map(|m| m.centre.to_bits())
            .collect::<Vec<_>>()
    };
    let a = centres(1.);
    let b = centres(-1.);
    assert_eq!(a[1..3], b[..2]);
    assert_ne!(a[..2], b[..2]);
}

#[test]
fn a_paid_retry_changes_the_second_mark_in_the_same_medium() {
    let g = Grid::new(32).unwrap();
    let e = Exposure::balanced(1., 0.);
    let wait = Waiting::launch(g, e, belt()).unwrap();
    assert!(wait.finish("yes", 0.).is_err());
    assert!(wait.finish("copy", 23.).is_err());
    let (quiet, a) = wait.finish("original", 2.).unwrap();
    let (copy, b) = wait.finish("copy", 2.).unwrap();
    let (whole, rec) = write(g, e, belt(), 26.).unwrap();
    assert_eq!(quiet.medium.skins(), whole.medium.skins());
    assert_eq!(rec.marks.len(), a.marks.len());
    for (m, n) in rec.marks.iter().zip(&a.marks) {
        assert_eq!(m.centre, n.centre);
        assert_eq!(m.begin, n.begin + 2 * g.rate());
        assert_eq!(m.work, n.work);
    }
    assert_eq!(a.marks[0], b.marks[0]);
    assert!(a.marks[1].centre < 0. && b.marks[1].centre > 0.);
    assert!(copy.work > quiet.work);
    assert_eq!(quiet.charge.price, 0.);
    assert_eq!(copy.charge.price, wait.run.charge.price);
}

#[test]
fn single_cell_marks_have_exact_position_and_zero_width() {
    let g = Grid::new(64).unwrap();
    let mut f = Recorder::default();
    let mut w = vec![0.; g.len_x()];
    let i = g.len_x() / 2 + g.rate() - 1;
    for (t, q) in [1.8e-9, 8.67e-4, 1e-6, 0., 9.1e-9, 0.]
        .into_iter()
        .enumerate()
    {
        w[i] = q;
        f.observe(g, t, &w);
    }
    assert_eq!(f.marks.len(), 2);
    for mark in f.marks {
        assert_eq!(mark.centre, g.x(i));
        assert_eq!(mark.width, 0.);
    }
}
