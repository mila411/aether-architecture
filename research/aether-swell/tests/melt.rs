use aether_swell::melt::{Fluid, Transport::*};
#[test]
fn changing_only_the_flux_can_relight_a_dark_ring() {
    for transport in [Linear, Pairs] {
        let mut f = Fluid::prepare("abab", transport, 0.25).unwrap();
        let mut top = 0.0_f64;
        let mut last = f.snapshot();
        f.evolve(0.01, 800, |i, f| {
            let s = f.snapshot();
            if i == 1 {
                assert!((f.light()[0] + if transport == Pairs { 0.04 } else { 0. }).abs() < 0.004)
            }
            assert!(s.entropy_cost <= last.entropy_cost + 1e-13);
            assert!(
                (s.count - 12.).abs() < 1e-11
                    && (s.energy2 - 24.).abs() < 1e-11
                    && s.momentum.abs() < 1e-11
            );
            top = top.max(s.height);
            last = s;
        })
        .unwrap();
        println!("{transport:?} {top} {}", last.height);
        if transport == Linear {
            assert!(top < 1e-12)
        } else {
            assert!(top > 0.2 && last.height < 1e-5)
        }
    }
}
#[test]
fn no_preferred_direction_sign_or_order_of_preparation() {
    let run = |x, n| {
        let mut r = Fluid::prepare(x, Pairs, 0.25).unwrap();
        r.evolve(1. / f64::from(n), n as usize, |_, _| {}).unwrap();
        r.light()
    };
    let a = run("aaabbab", 100);
    let b = run("babbaaa", 100);
    let c = run("bbbaaba", 100);
    let fine = run("aaabbab", 200);
    for j in 0..7 {
        assert!((a[j] - b[6 - j]).abs() < 1e-12);
        assert!((a[j] + c[j]).abs() < 1e-12);
        assert!((a[j] - fine[j]).abs() < 2e-8);
    }
    assert!(Fluid::prepare("a.b", Pairs, 0.25).is_err());
}
