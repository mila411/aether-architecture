#![forbid(unsafe_code)]
use aether_skein::{
    hold::{release, Reserve},
    lab::fibre,
    Chamber, Fibre, Result, Setup, A, B, C,
};

#[test]
fn the_bound_requires_an_elastic_reference_and_fixed_travel() -> Result<()> {
    let mut s = Setup::default();
    for f in [fibre("lag")?, fibre("swell")?, fibre("shrink")?] {
        let w = Chamber::new(s, 2, [Fibre::ideal(), f])?;
        assert!(Reserve::new(&w).is_err());
    }
    s.materials[A].spring = 0.;
    let free = Chamber::new(s, 2, [Fibre::ideal(); 2])?;
    assert!(Reserve::new(&free).is_err());
    Ok(())
}
#[test]
fn one_slow_leak_has_a_certified_interval_then_an_actual_exit() -> Result<()> {
    let (mut w, _) = release(2, 64, false, false)?;
    let r = Reserve::new(&w)?;
    let time = r.guaranteed(u32::MAX).unwrap();
    assert_eq!(time, 3);
    assert!(!r.through(time + 1).holds());
    let mut exit = None;
    for n in 1u32..=64 * 128 {
        w.advance()?;
        let x = w.heads();
        let t = n.div_ceil(128);
        let a = r.through(t);
        let now = w.total();
        let spent = (now.charge - r.origin).powi(2) / (r.rate * f64::from(t));
        assert!(now.mechanical + spent >= a.floor - 1e-11);
        assert!(now.mechanical + 1e-11 >= now.charge.powi(2) / (2. * r.reach));
        assert!(
            (now.charge - r.origin).powi(2)
                <= r.rate * f64::from(t) * (r.energy - now.mechanical + 1e-9)
        );
        assert!(x[B].y >= a.centre && x[B].offset() >= a.centre);
        for i in [A, C] {
            assert!(x[i].y.abs() <= a.ends && x[i].offset().abs() <= a.ends)
        }
        if x[B].y < 1. {
            exit.get_or_insert(n);
        }
    }
    assert!(exit.unwrap() > time * 128);
    Ok(())
}
#[test]
fn very_long_and_permanent_are_different() -> Result<()> {
    let ideal = Reserve::new(&release(2, 0, false, false)?.0)?;
    assert_eq!(ideal.rate, 0.);
    assert_eq!(ideal.guaranteed(u32::MAX), Some(u32::MAX));
    let slow = Reserve::new(&release(2, 1 << 24, false, false)?.0)?;
    assert!(slow.through(2_600_000).holds());
    assert!(!slow.through(2_700_000).holds());
    let warm = Reserve::new(&release(2, 1 << 24, true, false)?.0)?;
    assert!(!warm.through(200_000).holds());
    Ok(())
}
