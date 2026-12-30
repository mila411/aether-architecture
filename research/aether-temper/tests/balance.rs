#![forbid(unsafe_code)]
use aether_temper::{balance::prepare, bench::run, Chamber, Result, B};

#[test]
fn an_equal_pair_can_spend_energy_without_writing_the_centre() -> Result<()> {
    let (w, l) = run(prepare(1, 1, 0, 7., "near")?, 2, 1536)?;
    assert_eq!(l.sites[B].hand.peak, 0.);
    assert_eq!(l.sites[B].work, 0.);
    assert!(w.total().heat > 0.);
    assert!(w.total().invariant.abs() < 1e-12);
    Ok(())
}
#[test]
fn all_limits_come_from_the_preparation_and_total_flight() -> Result<()> {
    for a in -1..=1 {
        for c in -1..=1 {
            for prior in -1..=1 {
                for name in ["near", "skew", "far", "sealed"] {
                    let s = prepare(a, c, prior, 7., name)?;
                    let w = Chamber::new(s, 2)?;
                    assert_eq!(w.total().invariant, 2. * f64::from(c - a));
                    if name == "sealed" {
                        assert!(w.limit().is_none());
                        continue;
                    }
                    let b = 4. * f64::from(c - a) / if name == "far" { 9. } else { 6. };
                    assert_eq!(w.limit(), Some([-0.5 * b, b, 0.5 * b]));
                }
            }
        }
    }
    assert!(prepare(-2, 0, 0, 7., "near").is_err());
    assert!(prepare(0, 0, 0, 7., "unknown").is_err());
    Ok(())
}
