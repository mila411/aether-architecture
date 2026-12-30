#![forbid(unsafe_code)]
use aether_temper::{
    bench::{poised, run},
    Chamber, Head, Result, A, B,
};

#[test]
fn line_strain_selects_the_side_of_a_mark() -> Result<()> {
    for (left, right, y) in [
        (3, 3, 4. / 3.),
        (4, 6, 1.),
        (5, 5, 1.),
        (6, 4, 1.),
        (6, 6, 8. / 9.),
    ] {
        let mut s = poised(0., -8.);
        s.lengths = [left * 64, right * 64];
        let w = Chamber::new(s, 2)?;
        let expected = [-y * 0.5, y, y * 0.5];
        assert_eq!(w.limit(), Some(expected));
        assert_eq!(w.arrest_a().limit(), Some([-8., 0., 0.]));
        s.materials[B].rate = 0.;
        assert!(Chamber::new(s, 2)?.limit().is_none())
    }
    Ok(())
}
#[test]
fn budget_encloses_a_future_with_no_drive() -> Result<()> {
    let mut s = poised(7., -8.);
    s.lengths = [64, 128];
    let (mut w, _) = run(s, 2, 128 * 128)?;
    let line = w.budget().unwrap();
    for _ in 0..1024 {
        w.advance()?;
        for (i, a) in w.heads().into_iter().enumerate() {
            assert!((a.y - line.centre[i]).abs() <= line.y_radius[i]);
            assert!((a.offset() - line.offset_centre[i]).abs() <= line.offset_radius[i]);
        }
    }
    s.materials[A].rate = 0.;
    let (mut h, _) = run(s, 2, 128 * 128)?;
    let held = h.held_a().unwrap();
    assert!(held.y_radius[B] < 1.);
    for _ in 0..1024 {
        let p = h.advance()?;
        assert_eq!(p.paid[A].slide, 0.);
    }
    Ok(())
}
#[test]
fn temperature_or_offset_alone_cannot_set_the_line_charge() -> Result<()> {
    let mut s = poised(0., 0.);
    s.heads[A] = Head {
        e: 0.25,
        skin: 1.,
        ..Head::default()
    };
    let w = Chamber::new(s, 2)?;
    assert_eq!(w.total().invariant, 0.);
    assert_eq!(w.limit(), Some([0.; 3]));
    Ok(())
}
