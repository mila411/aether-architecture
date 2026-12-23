#![forbid(unsafe_code)]
use aether_ebb::{mill, preparation::reordered, press, rough, Field, PressOutput};
use std::process::Command;
fn run(u: Field, g: f64, price: f64) -> (PressOutput, Vec<f64>) {
    let total = u.energy();
    let y = mill(u.clone(), g, |_| {}).unwrap();
    let mut v = vec![];
    let x = press(u, g, price, |t| {
        v.push(t);
        Ok(())
    })
    .unwrap();
    assert!(v.windows(2).all(|a| a[0] <= a[1]));
    assert_eq!(v.len(), x.strokes);
    assert!((x.work + x.heat - total).abs() < 1e-11);
    assert!((x.work + x.released - y.work).abs() < 1e-11);
    (x, v)
}
#[test]
fn closing_pressure_can_complete_the_last_stroke() {
    let (a, b) = (reordered(false).unwrap(), reordered(true).unwrap());
    let edge = 35f64 / 512.;
    assert!(run(a, 5.75, 1. / 16.).1.is_empty());
    let (p, h) = run(b.clone(), 5.75, 1. / 16.);
    assert_eq!((p.strokes, p.released), (1, 3. / 512.));
    assert!((h[0] - 1.045735723432712).abs() < 1e-13);
    let earlier = run(b.clone(), 5.75, edge.next_down()).1[0];
    let last = run(b.clone(), 5.75, edge).1[0];
    assert!(earlier < last);
    assert!((last - 49. / 46.).abs() < 1e-15);
    assert!(run(b, 5.75, edge.next_up()).1.is_empty());
}
#[test]
fn a_corner_keeps_pressure_but_a_merger_releases_it() {
    let (a, b) = (reordered(false).unwrap(), reordered(true).unwrap());
    assert!(run(a, 0.25, 13.25).1.is_empty());
    let late = run(b, 0.25, 13.25).1;
    assert!(late.len() == 1 && late[0] > 4.);
}
#[test]
fn both_solvers_pay_the_same_seven_strokes() {
    for price in [0.05, 0.04, 0.01, 0.001] {
        let a = rough::strokes(price).unwrap();
        for k in [8, 16, 20] {
            let b = run(rough::truncate(k).unwrap(), 1., price).1;
            assert_eq!(a.len(), b.len());
            assert!(a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-12));
        }
    }
}
#[test]
fn changing_the_drawing_cannot_reset_a_loaded_spring() {
    for flip in [false, true] {
        let src = reordered(flip).unwrap();
        let ref_events = run(src.clone(), 1.75, 0.375).1;
        for parts in [1, 2, 8, 64] {
            let mut v = vec![];
            for p in src.parts() {
                let n = parts * p.width as usize;
                v.extend((0..n).map(|i| p.start + (i as f64 / parts as f64) * p.slope()));
            }
            for cut in [0, 1, 4, 8] {
                v.rotate_left(cut);
                let alt = run(Field::through(10., &v).unwrap(), 1.75, 0.375).1;
                assert_eq!(alt.len(), ref_events.len());
                assert!(alt
                    .iter()
                    .zip(&ref_events)
                    .all(|(x, y)| (x - y).abs() < 1e-11));
            }
        }
    }
}
#[test]
fn only_the_paid_job_leaves_the_process() {
    for (args, out) in [
        ("0 1 2 3 1 0 -1 -3 -2 -1", ""),
        ("0 1 3 2 1 0 -1 -2 -3 -1", "W\n"),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_ebb"))
            .args(["press", "5.75", "0.0625", "10"])
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert!(result.status.success());
        assert_eq!(out.as_bytes(), result.stdout);
        assert!(result.stderr.is_empty());
    }
    let b = reordered(true).unwrap();
    assert_eq!(
        press(b.clone(), 5.75, 1. / 16., |_| Err("closed")).unwrap_err(),
        "closed"
    );
    for n in [f64::NAN, 0., -0.25, f64::INFINITY] {
        assert!(press(b.clone(), 5.75, n, |_| Ok(())).is_err());
        assert!(press(b.clone(), n, 1., |_| Ok(())).is_err());
    }
}

#[test]
fn all_eight_sample_ternary_drawings_balance_on_three_pressures() {
    for g in [0.375, 0.75, 1.5] {
        for mut n in 0..6561 {
            let v: [f64; 8] = std::array::from_fn(|_| {
                let x = n % 3 - 1;
                n /= 3;
                x as f64
            });
            let u = Field::through(6., &v).unwrap();
            let steady = 0.5 * u.momentum().powi(2) / 6.;
            let initial = u.energy();
            let y = mill(u.clone(), g, |_| {}).unwrap();
            let mut previous = 0.;
            let z = press(u, g, 5. / 64., |t| {
                assert!(t >= previous && t <= 6. / g + 1e-12);
                previous = t;
                Ok(())
            })
            .unwrap();
            assert!((z.work + z.released - y.work).abs() < 1e-10);
            assert!((steady + z.work + z.heat - initial).abs() < 1e-10);
        }
    }
}
