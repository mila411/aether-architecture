#![forbid(unsafe_code)]
use aether_cradle::{
    joint::{Joint, Jointed},
    lab::Source,
    sight::Reading,
    Bridge, Cradle, Flow, Setting, State, F,
};

fn distance(x: &State, y: &State) -> f64 {
    x.values()
        .iter()
        .zip(y.values())
        .map(|(p, q)| (p - q).abs())
        .fold(0., f64::max)
}
#[test]
fn ordinary_joints_recover_both_linear_orders() {
    for swapped in [true, false] {
        let s = Setting {
            swapped,
            bridge: Some(Bridge::default()),
            ..Setting::default()
        };
        let w = Cradle::new(s).unwrap();
        for depth in [2, 5, 71] {
            let m = Jointed::new(s, depth, [Joint::STANDARD; 2]).unwrap();
            let mut a = w.warm(5, 20.);
            let mut b = m.warm(5, 20.);
            assert_eq!(a, b);
            for _ in 0..160 {
                w.step(&mut a);
                m.step(&mut b);
            }
            assert!(distance(&a, &b) < 1e-12);
        }
    }
}
#[test]
fn equilibrium_signs_favour_the_soft_side() {
    let j = Joint::UPRIGHT;
    let s = Setting {
        depths: [4; 3],
        ..Setting::default()
    };
    let w = Jointed::new(s, 2, [j, j.turned()]).unwrap();
    let mut count = [0; 2];
    for seed in 0..4096 {
        let x = w.warm(seed, 20.);
        for (n, v) in count.iter_mut().zip(w.extensions(&x)) {
            *n += usize::from(v > 0.);
        }
    }
    assert!((1200..1500).contains(&count[0]));
    assert!((2600..2900).contains(&count[1]));
}
#[test]
fn stiffness_changes_do_not_spend_energy_or_break_reversal() {
    let j = Joint {
        compression: 1.,
        tension: 16.,
    };
    for swapped in [false, true] {
        let s = Setting {
            rate: 16,
            swapped,
            depths: [7; 3],
            bridge: Some(Bridge::default()),
            ..Setting::default()
        };
        let w = Jointed::new(s, 3, [j, j.turned()]).unwrap();
        let gauge = Cradle::new(s).unwrap().gauge();
        let mut z = w.warm(93, 20.);
        let original = z.clone();
        let mut f = Flow::default();
        let mut local = 0.;
        for _ in 0..1400 {
            let a = Reading::at(&z);
            w.metered(&mut z, &mut f);
            local += gauge.estimate(a, Reading::at(&z), swapped);
        }
        assert!((z.energy() - 20.).abs() < 1e-10);
        assert!((w.received(&z) - w.received(&original) - local).abs() < 1e-10);
        assert!((f.net() - local).abs() < 1e-10);
        z.reverse();
        for _ in 0..1400 {
            w.step(&mut z);
        }
        z.reverse();
        assert!(distance(&z, &original) < 1e-9);
    }
}
#[test]
fn reversing_one_bond_restores_the_cold_dark_motion() {
    let j = Joint::UPRIGHT;
    let s = Cradle::tuned().setting();
    for turned in [true, false] {
        let w = Jointed::new(s, 2, [j, if turned { j.turned() } else { j }]).unwrap();
        let mut x = w.write(&w.blank(), Source::Opposite, 20.);
        let mut peak = 0_f64;
        for _ in 0..1200 {
            w.step(&mut x);
            peak = peak.max(x.pair(F));
        }
        assert_eq!(peak < 1e-17, turned);
    }
}
#[test]
fn reject_unsupported_joints() {
    let s = Setting::default();
    for depth in [0, 1, 72, 80] {
        assert!(Jointed::new(s, depth, [Joint::UPRIGHT; 2]).is_err());
    }
    assert!(Jointed::new(Setting { rate: 8, ..s }, 2, [Joint::UPRIGHT; 2]).is_err());
    assert!(Jointed::new(
        s,
        2,
        [Joint {
            tension: f64::NAN,
            ..Joint::UPRIGHT
        }; 2]
    )
    .is_err());
}
