#![forbid(unsafe_code)]
use aether_skein::{
    sight::{matched, prepared, reconstruct, PROBE},
    Result, B,
};
#[test]
fn same_hand_under_different_active_forces() -> Result<()> {
    for length in [-0.375, 0.375] {
        let n = 256;
        let pair = matched(2, n, length, PROBE)?;
        let (mut a, mut b) = (pair.skin, pair.length);
        assert!(pair.prepared_energy > 0.);
        assert!((b.total().energy() - a.total().energy() - pair.prepared_energy).abs() < 1e-11);
        let mut distance = 0.0_f64;
        let mut split = 0.0_f64;
        for i in 1..=n + 128 {
            let _ = a.advance()?;
            let _ = b.advance()?;
            let x = a.heads()[B];
            let y = b.heads()[B];
            if i <= n {
                assert!(
                    (x.y - y.y).abs() < 2e-12 && (x.v - y.v).abs() < 2e-12,
                    "sample {i} {x:?} {y:?}"
                );
                distance = distance.max((x.e - y.e).abs());
            } else {
                split = split.max((x.y - y.y).abs())
            }
        }
        assert!(distance > 0.1 && split > 1e-3, "{distance} {split}");
    }
    Ok(())
}
#[test]
fn reading_the_strain_makes_a_force_visible() -> Result<()> {
    let mut w = prepared(2, true, 0.375, PROBE)?;
    let mut count = 0;
    for _ in 0..400 {
        let b = w.heads()[B];
        let u = w.advance()?;
        let p = u.ports.paid[B];
        let r = reconstruct(&w, b, p.slide != 0.);
        let i = u.ports.incoming;
        assert!((r.drive - 4. * (i[1] - i[2])).abs() < 1e-10);
        if w.heads()[B].e.abs() > 1e-3 {
            assert!((r.rate.unwrap() - p.rate).abs() < 1e-9);
            count += 1;
        }
    }
    assert!(count > 128);
    assert!(matched(2, 385, 0.25, PROBE).is_err());
    Ok(())
}
